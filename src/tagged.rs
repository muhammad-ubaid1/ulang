//! Type substitution, variant signatures and the typed input surface.
use crate::{
    ast::{Builtin, Record, Tag, Type},
    diagnostic::{Error, Result},
    ir::TypedNode,
    span::Span,
};

impl Type {
    pub fn substitute(&self, args: &[Type]) -> Self {
        use Type::*;
        let sub = |t: &Type| Box::new(t.substitute(args));
        let all = |ts: &[Type]| ts.iter().map(|t| t.substitute(args)).collect();
        match self {
            Param(i) => args[*i].clone(),
            List(t) => List(sub(t)),
            Array(t, n) => Array(sub(t), *n),
            Optional(t) => Optional(sub(t)),
            Outcome(a, b) => Outcome(sub(a), sub(b)),
            Tuple(ts) => Tuple(all(ts)),
            Record(i, ts) => Record(*i, all(ts)),
            Map(k, v) => Map(sub(k), sub(v)),
            Set(k) => Set(sub(k)),
            _ => self.clone(),
        }
    }
    pub fn children(&self) -> Vec<&Type> {
        use Type::*;
        match self {
            List(t) | Set(t) | Array(t, _) | Optional(t) => vec![t],
            Map(a, b) | Outcome(a, b) => vec![a, b],
            Record(_, ts) | Tuple(ts) => ts.iter().collect(),
            _ => vec![],
        }
    }
    fn open(&self) -> bool {
        matches!(self, Type::Param(_)) || self.children().iter().any(|t| t.open())
    }
    pub fn check_argument(&self, span: Span) -> Result<()> {
        if self.open() && !matches!(self, Type::Param(_)) {
            return Err(Error::at(
                span,
                "E218",
                "use a bare type parameter or a concrete type argument",
            ));
        }
        Ok(())
    }
    pub fn validate(&self, records: &[Record], span: Span) -> Result<()> {
        self.check_size(span)?;
        self.validate_inner(records, span)
    }
    fn validate_inner(&self, records: &[Record], span: Span) -> Result<()> {
        match self {
            Type::Record(id, args) => {
                let record = &records[*id];
                if args.len() != record.arity {
                    return Err(Error::at(
                        span,
                        "E218",
                        format!(
                            "{} expects {} type arguments, found {}",
                            record.name,
                            record.arity,
                            args.len()
                        ),
                    ));
                }
                for t in args {
                    t.check_argument(span)?;
                }
            }
            Type::Map(k, _) | Type::Set(k)
                if !matches!(**k, Type::Int | Type::Bool | Type::Text) =>
            {
                return Err(Error::at(span, "E219", "key must be Int, Bool or String"))
            }
            _ => (),
        }
        for t in self.children() {
            t.validate_inner(records, span)?
        }
        Ok(())
    }
    pub fn patterns(&self, records: &[Record], span: Span) -> Result<Vec<(Tag, Option<Type>)>> {
        Ok(match self {
            Type::Optional(a) => vec![(Tag::Some, Some(*a.clone())), (Tag::None, None)],
            Type::Outcome(a, b) => vec![(Tag::Ok, Some(*a.clone())), (Tag::Err, Some(*b.clone()))],
            Type::Record(id, _) if records[*id].is_enum => records[*id]
                .fields
                .iter()
                .enumerate()
                .map(|(slot, f)| {
                    (
                        Tag::Variant(*id, slot),
                        (f.ty != Type::Unit).then(|| f.ty.clone()),
                    )
                })
                .collect(),
            _ => {
                return Err(Error::at(
                    span,
                    "E215",
                    "match expects an enum, Option or Result",
                ))
            }
        })
    }
}

pub fn construct(
    tag: Tag,
    payload: Option<usize>,
    expected: Option<&Type>,
    tree: &[TypedNode],
    records: &[Record],
    span: Span,
) -> Result<Type> {
    let ty = match (tag, expected) {
        (Tag::Variant(id, _), _) => Type::Record(id, vec![]),
        (Tag::Some, _) => Type::Optional(Box::new(
            tree[payload.ok_or_else(|| Error::at(span, "E215", "Some requires a payload"))?]
                .ty
                .clone(),
        )),
        (Tag::None, Some(t @ Type::Optional(_)))
        | (Tag::Ok | Tag::Err, Some(t @ Type::Outcome(..))) => t.clone(),
        _ => {
            return Err(Error::at(
                span,
                "E215",
                "supply the expected Option or Result type with an annotation",
            ))
        }
    };
    let (_, field) = ty
        .patterns(records, span)?
        .into_iter()
        .find(|(t, _)| *t == tag)
        .unwrap();
    match (field, payload) {
        (None, None) => (),
        (Some(t), Some(i)) => crate::typecheck::require(tree[i].span, &t, &tree[i].ty)?,
        _ => return Err(Error::at(span, "E215", "wrong variant payload arity")),
    }
    Ok(ty)
}

pub fn builtin(op: Builtin, args: &[usize], tree: &[TypedNode], span: Span) -> Result<Type> {
    use Builtin::*;
    use Type::*;
    let outcome = |t| Outcome(Box::new(t), Box::new(Text));
    let list = || List(Box::new(Int));
    let (params, ty) = match op {
        Numeric(op) => return op.check(args, tree, span),
        ReadLine => (vec![], outcome(Optional(Box::new(Text)))),
        ReadInt => (vec![], outcome(Optional(Box::new(Int)))),
        ReadBool => (vec![], outcome(Optional(Box::new(Bool)))),
        ParseInt => (vec![Text], outcome(Int)),
        ParseBool => (vec![Text], outcome(Bool)),
        Decode => (vec![Bytes], outcome(Text)),
        Args => (vec![], List(Box::new(Text))),
        ReadText => (vec![Text], outcome(Text)),
        WriteText => (vec![Text, Text], outcome(Bool)),
        Join => (vec![Text, Text], Text),
        Exists => (vec![Text], Bool),
        Env => (vec![Text], Optional(Box::new(Text))),
        Time => (vec![], Int),
        Random | Abs => (vec![Int], Int),
        Sorted => (vec![list()], list()),
        Search => (vec![list(), Int], Int),
        Assert => (vec![Bool], Unit),
    };
    if params.len() != args.len() {
        return Err(Error::at(
            span,
            "E208",
            format!("expected {} arguments, found {}", params.len(), args.len()),
        ));
    }
    for (param, i) in params.iter().zip(args) {
        crate::typecheck::require(tree[*i].span, param, &tree[*i].ty)?;
    }
    Ok(ty)
}
