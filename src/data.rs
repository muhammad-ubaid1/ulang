//! Static data layout, field resolution and collection signatures.
use crate::{
    ast::{Expr, Field, Id, Method, Record, Type},
    diagnostic::{Error, Result},
    ir::TypedNode,
    span::Span,
};
use std::collections::HashMap;

impl Type {
    pub fn element(&self) -> Option<Type> {
        match self {
            Type::Bytes => Some(Type::Int),
            Type::List(t) | Type::Array(t, _) => Some(*t.clone()),
            _ => None,
        }
    }
    pub fn iteration(&self) -> Option<Type> {
        match self {
            Type::Range => Some(Type::Int),
            Type::Text => Some(Type::Text),
            _ => self.element(),
        }
    }
    pub fn slice(&self) -> Option<Type> {
        match self {
            Type::Bytes => Some(Type::Bytes),
            Type::List(t) | Type::Array(t, _) => Some(Type::List(t.clone())),
            _ => None,
        }
    }
    pub fn check_size(&self, span: Span) -> Result<()> {
        fn visit(ty: &Type, depth: usize, remaining: &mut usize) -> bool {
            if depth >= 24 || *remaining == 0 {
                return false;
            }
            *remaining -= 1;
            match ty {
                Type::Tuple(types) => types.iter().all(|t| visit(t, depth + 1, remaining)),
                Type::List(t) | Type::Array(t, _) | Type::Optional(t) => {
                    visit(t, depth + 1, remaining)
                }
                _ => true,
            }
        }
        if !visit(self, 0, &mut 512) {
            return Err(Error::at(
                span,
                "E102",
                "type exceeds nesting or size limit",
            ));
        }
        Ok(())
    }
}

pub fn validate_records(records: &[Record]) -> Result<()> {
    // Follow only by-value edges. A list introduces indirection even when empty.
    fn visit(
        ty: &Type,
        records: &[Record],
        active: &mut [bool],
        memo: &mut [usize],
        depth: usize,
        span: Span,
    ) -> Result<usize> {
        if depth >= 32 {
            return Err(Error::at(
                span,
                "E102",
                "record layout nesting limit reached",
            ));
        }
        let height = match ty {
            Type::Record(id) => {
                if active[*id] {
                    return Err(Error::at(
                        span,
                        "E211",
                        "recursive by-value record: use List for indirection",
                    ));
                }
                if memo[*id] > 0 {
                    return Ok(memo[*id]);
                }
                active[*id] = true;
                let mut max = 0;
                for field in &records[*id].fields {
                    max = max.max(visit(
                        &field.ty,
                        records,
                        active,
                        memo,
                        depth + 1,
                        field.span,
                    )?);
                }
                active[*id] = false;
                memo[*id] = max + 1;
                max + 1
            }
            Type::Array(elem, _) => 1 + visit(elem, records, active, memo, depth + 1, span)?,
            Type::Tuple(types) => {
                let mut max = 0;
                for t in types {
                    max = max.max(visit(t, records, active, memo, depth + 1, span)?);
                }
                max + 1
            }
            _ => 1,
        };
        if height > 32 {
            return Err(Error::at(
                span,
                "E102",
                "record layout nesting limit reached",
            ));
        }
        Ok(height)
    }
    let mut names = HashMap::new();
    let mut memo = vec![0; records.len()];
    let mut active = vec![false; records.len()];
    for (id, record) in records.iter().enumerate() {
        if let Some(prev) = names.insert(&record.name, record.span) {
            return Err(Error::at(record.span, "E211", "duplicate record name")
                .related(prev, "first declared"));
        }
        let mut fields = HashMap::new();
        for f in &record.fields {
            if let Some(prev) = fields.insert(&f.name, f.span) {
                return Err(Error::at(f.span, "E211", "duplicate record field")
                    .related(prev, "first declared"));
            }
            f.ty.check_size(f.span)?;
        }
        visit(
            &Type::Record(id),
            records,
            &mut active,
            &mut memo,
            0,
            record.span,
        )?;
    }
    Ok(())
}

pub fn field_type(records: &[Record], ty: &Type, field: &mut Field) -> Result<Type> {
    let invalid = || {
        Error::at(
            field.span,
            "E211",
            "unknown field or invalid tuple position",
        )
    };
    match ty {
        Type::Record(id) => {
            let (index, param) = records[*id]
                .fields
                .iter()
                .enumerate()
                .find(|(_, f)| f.name == field.label)
                .ok_or_else(invalid)?;
            field.slot = index;
            Ok(param.ty.clone())
        }
        Type::Tuple(types) => {
            field.slot = field.label.parse().map_err(|_| invalid())?;
            types.get(field.slot).cloned().ok_or_else(invalid)
        }
        _ => Err(invalid()),
    }
}

pub fn method_type(
    method: Method,
    ty: &Type,
    args: &[Id],
    tree: &[TypedNode],
    span: Span,
) -> Result<Type> {
    use Method::*;
    let invalid = || {
        Error::at(
            span,
            "E212",
            format!("method {method:?} is unavailable for {ty:?}"),
        )
    };
    let elem = || ty.element().ok_or_else(invalid);
    let (params, result) = match method {
        Len if ty.element().is_some() => (vec![], Type::Int),
        Empty if ty.element().is_some() || *ty == Type::Text => (vec![], Type::Bool),
        Get => (vec![Type::Int], Type::Optional(Box::new(elem()?))),
        Slice => (vec![Type::Int, Type::Int], ty.slice().ok_or_else(invalid)?),
        ByteLen if *ty == Type::Text || *ty == Type::Bytes => (vec![], Type::Int),
        ScalarCount if *ty == Type::Text => (vec![], Type::Int),
        Scalars if *ty == Type::Text => (vec![], Type::List(Box::new(Type::Text))),
        Bytes if *ty == Type::Text => (vec![], Type::Bytes),
        AsBytes if ty.element() == Some(Type::Int) => (vec![], Type::Bytes),
        Push | Insert | Clear | Pop | Remove if matches!(ty, Type::List(_) | Type::Bytes) => {
            match method {
                Push => (vec![elem()?], Type::Unit),
                Insert => (vec![Type::Int, elem()?], Type::Unit),
                Pop => (vec![], Type::Optional(Box::new(elem()?))),
                Remove => (vec![Type::Int], elem()?),
                _ => (vec![], Type::Unit),
            }
        }
        IsSome | IsNone if matches!(ty, Type::Optional(_)) => (vec![], Type::Bool),
        UnwrapOr => {
            if let Type::Optional(t) = ty {
                (vec![*t.clone()], *t.clone())
            } else {
                return Err(invalid());
            }
        }
        _ => return Err(invalid()),
    };
    if args.len() != params.len() {
        return Err(Error::at(
            span,
            "E208",
            format!("expected {} arguments, found {}", params.len(), args.len()),
        ));
    }
    for (&arg, param) in args.iter().zip(params) {
        crate::typecheck::require(tree[arg].span, &param, &tree[arg].ty)?;
    }
    Ok(result)
}

/// A checked place consists only of a mutable root and field/index steps.
pub fn check_place(tree: &[TypedNode], mut id: Id, mutable: &[bool]) -> Result<()> {
    let mut steps = 0;
    loop {
        let node = &tree[id];
        match node.expr {
            Expr::Read(name) if mutable[name.0] => return Ok(()),
            Expr::Field(base, _) => id = base,
            Expr::Index(base, idx) if tree[idx].ty == Type::Int => id = base,
            _ => {
                return Err(Error::at(
                    node.span,
                    "E107",
                    "expected a mutable variable, field or indexed element",
                ))
            }
        }
        steps += 1;
        if steps > 32 {
            return Err(Error::at(
                node.span,
                "E102",
                "assignment path nesting limit reached",
            ));
        }
    }
}
