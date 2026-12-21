use crate::{
    ast::{self, Action, Binary, Block, Expr, Function, Method, Parameter, Record},
    data,
    diagnostic::{Error, Result},
    ir::{self, Type, TypedNode},
    resolver::Symbol,
    span::Span,
};

struct Signature {
    params: Vec<Parameter<Symbol>>,
    result: Type,
    span: Span,
}
struct Checker<'a> {
    functions: &'a [Signature],
    locals: Vec<Type>,
    mutable: Vec<bool>,
    records: &'a [Record],
    result: Type,
}

/// Reachable edges that can affect the enclosing block or loop.
#[derive(Default)]
struct Flow {
    falls_through: bool,
    breaks: bool,
}

pub fn lower(program: ast::Program<Symbol>) -> Result<ir::Program> {
    data::validate_records(&program.records)?;
    for f in &program.functions {
        f.result.check_size(f.span)?;
        for p in &f.params {
            p.ty.check_size(p.span)?;
        }
    }
    let signatures: Vec<_> = program
        .functions
        .iter()
        .map(|f| Signature {
            params: f.params.clone(),
            result: f.result.clone(),
            span: f.span,
        })
        .collect();
    let mut functions = Vec::new();
    for f in program.functions {
        let mut checker = Checker {
            locals: f.params.iter().map(|p| p.ty.clone()).collect(),
            mutable: vec![false; f.params.len()],
            records: &program.records,
            functions: &signatures,
            result: f.result.clone(),
        };
        let (body, flow) = checker.block(f.body, false)?;
        if flow.falls_through && f.result != Type::Unit {
            return Err(Error::at(
                f.span,
                "E210",
                format!("function may finish without returning {:?}", f.result),
            ));
        }
        functions.push(Function {
            name: f.name,
            span: f.span,
            params: f.params,
            result: f.result.clone(),
            body,
        });
    }
    Ok(ir::Program {
        functions,
        main: program.main,
        records: program.records,
    })
}

pub(crate) fn require(span: Span, expected: &Type, actual: &Type) -> Result<()> {
    if expected == actual {
        Ok(())
    } else {
        Err(Error::at(
            span,
            "E204",
            format!("expected {expected:?}, found {actual:?}"),
        ))
    }
}

type Nodes = [ast::Node<Symbol>];

/// Push context down into literal children only. All other expressions synthesize
/// their types in postorder, including long arithmetic chains.
fn hint(nodes: &Nodes, hints: &mut [Option<Type>], root: usize, ty: &Type) {
    match (&nodes[root].expr, ty) {
        (Expr::List(items), _) => {
            if let Some(elem) = ty.element() {
                hints[root] = Some(ty.clone());
                for &item in items {
                    hint(nodes, hints, item, &elem);
                }
            }
        }
        (Expr::Tuple(items), Type::Tuple(types)) => {
            for (&id, t) in items.iter().zip(types) {
                hint(nodes, hints, id, t);
            }
        }
        _ => (),
    }
}

impl Checker<'_> {
    fn expression(
        &self,
        nodes: Vec<ast::Node<Symbol>>,
        discard: bool,
        expected: Option<&Type>,
    ) -> Result<Vec<TypedNode>> {
        if nodes.is_empty() {
            return Ok(vec![]);
        }
        let mut hints = vec![None; nodes.len()];
        if let Some(ty) = expected {
            hint(&nodes, &mut hints, nodes.len() - 1, ty);
        }
        // A mutation's element type becomes available when its target finishes.
        let mut after = vec![None; nodes.len()];
        for node in &nodes {
            match &node.expr {
                Expr::Call(id, args) => {
                    for (&a, p) in args.iter().zip(&self.functions[id.0].params) {
                        hint(&nodes, &mut hints, a, &p.ty);
                    }
                }
                Expr::Record(id, fields) => {
                    for (field, arg) in fields {
                        if let Some(p) = self.records[*id]
                            .fields
                            .iter()
                            .find(|p| p.name == field.label)
                        {
                            hint(&nodes, &mut hints, *arg, &p.ty);
                        }
                    }
                }
                Expr::Store(target, rhs) => after[*target] = Some((*rhs, None)),
                Expr::Method(
                    m @ (Method::Push | Method::Insert | Method::UnwrapOr),
                    base,
                    args,
                ) => {
                    if let Some(&arg) = args.last() {
                        after[*base] = Some((arg, Some(*m)));
                    }
                }
                Expr::Method(Method::AsBytes, base, _) => {
                    hint(&nodes, &mut hints, *base, &Type::List(Box::new(Type::Int)))
                }
                _ => (),
            }
        }
        let mut tree: Vec<TypedNode> = Vec::new();
        for (i, node) in nodes.iter().enumerate() {
            let span = node.span;
            let mut expr = node.expr.clone();
            let ty = match expr {
                Expr::Int(_) => Type::Int,
                Expr::Bool(_) => Type::Bool,
                Expr::Text(_) => Type::Text,
                Expr::Bytes(_) => Type::Bytes,
                Expr::Read(id) => self.locals[id.0].clone(),
                Expr::List(ref items) => {
                    let seq = if let Some(context) = hints[i].take() {
                        context
                    } else if let Some(&first) = items.first() {
                        Type::List(Box::new(tree[first].ty.clone()))
                    } else {
                        return Err(Error::at(
                            span,
                            "E213",
                            "empty literal needs a collection type, for example List<Int>",
                        ));
                    };
                    if let Type::Array(_, count) = &seq {
                        if *count != items.len() {
                            return Err(Error::at(
                                span,
                                "E213",
                                format!("expected {count} array elements, found {}", items.len()),
                            ));
                        }
                    }
                    let elem = seq.element().unwrap();
                    for &id in items {
                        require(tree[id].span, &elem, &tree[id].ty)?;
                    }
                    seq
                }
                Expr::Tuple(ref items) => {
                    Type::Tuple(items.iter().map(|&id| tree[id].ty.clone()).collect())
                }
                Expr::Record(id, ref mut fields) => {
                    let ty = Type::Record(id);
                    let record = &self.records[id];
                    let mut seen = vec![false; record.fields.len()];
                    for (field, arg) in fields {
                        let expected = data::field_type(self.records, &ty, field)?;
                        if std::mem::replace(&mut seen[field.slot], true) {
                            return Err(Error::at(
                                field.span,
                                "E211",
                                "duplicate field initializer",
                            ));
                        }
                        require(tree[*arg].span, &expected, &tree[*arg].ty)?;
                    }
                    if let Some(missing) = seen.iter().position(|&set| !set) {
                        return Err(Error::at(span, "E211", "missing record field")
                            .related(record.fields[missing].span, "field declared"));
                    }
                    ty
                }
                Expr::Field(base, ref mut field) => {
                    data::field_type(self.records, &tree[base].ty, field)?
                }
                Expr::Index(base, key) => {
                    let container = &tree[base].ty;
                    let element = match tree[key].ty {
                        Type::Int => container.element(),
                        Type::Range => container.slice(),
                        _ => {
                            return Err(Error::at(
                                tree[key].span,
                                "E214",
                                "expected Int index or Range slice",
                            ))
                        }
                    };
                    element.ok_or_else(||Error::at(
                        span,"E214",
                        "indexing requires a list, array or Bytes. Iterate over String scalars instead",
                    ))?
                }
                Expr::Store(lhs, rhs) => {
                    data::check_place(&tree, lhs, &self.mutable)?;
                    require(tree[rhs].span, &tree[lhs].ty, &tree[rhs].ty)?;
                    Type::Unit
                }
                Expr::Method(m, base, ref args) => {
                    if m.mutates() {
                        data::check_place(&tree, base, &self.mutable)?;
                    }
                    data::method_type(m, &tree[base].ty, args, &tree, span)?
                }
                Expr::Call(id, ref args) => {
                    let signature = &self.functions[id.0];
                    if args.len() != signature.params.len() {
                        return Err(Error::at(
                            span,
                            "E208",
                            format!(
                                "expected {} arguments, found {}",
                                signature.params.len(),
                                args.len()
                            ),
                        )
                        .related(signature.span, "function declared"));
                    }
                    for (&arg, param) in args.iter().zip(&signature.params) {
                        require(tree[arg].span, &param.ty, &tree[arg].ty)
                            .map_err(|e| e.related(param.span, "parameter declared"))?;
                    }
                    signature.result.clone()
                }
                Expr::Neg(a) | Expr::Not(a) => {
                    let expected = if matches!(expr, Expr::Neg(_)) {
                        Type::Int
                    } else {
                        Type::Bool
                    };
                    let actual = &tree[a].ty;
                    if *actual != expected {
                        return Err(Error::at(
                            span,
                            "E201",
                            format!("unary operator expected {expected:?}, found {actual:?}"),
                        )
                        .related(tree[a].span, "operand"));
                    }
                    expected
                }
                Expr::Bin(op, a, b) => {
                    let expected = match op {
                        Binary::Eq | Binary::Ne => tree[a].ty.clone(),
                        Binary::And | Binary::Or => {
                            tree[a].shortcut = Some(i);
                            Type::Bool
                        }
                        Binary::Add if tree[a].ty == Type::Text => Type::Text,
                        _ => Type::Int,
                    };
                    for index in [a, b] {
                        let actual = &tree[index].ty;
                        if *actual != expected {
                            return Err(Error::at(
                                span,
                                "E202",
                                format!("operator expected {expected:?}, found {actual:?}"),
                            )
                            .related(tree[index].span, "incompatible operand"));
                        }
                    }
                    match op {
                        Binary::Range => Type::Range,
                        Binary::Add | Binary::Sub | Binary::Mul | Binary::Div | Binary::Rem => {
                            expected
                        }
                        _ => Type::Bool,
                    }
                }
            };
            if ty == Type::Unit && !(discard && i + 1 == nodes.len()) {
                return Err(Error::at(
                    span,
                    "E209",
                    "Unit call must be a standalone statement",
                ));
            }
            ty.check_size(span)?;
            if let Some((rhs, method)) = after[i] {
                match (method, &ty) {
                    (None, _) => hint(&nodes, &mut hints, rhs, &ty),
                    (Some(Method::UnwrapOr), Type::Optional(t)) => hint(&nodes, &mut hints, rhs, t),
                    (Some(_), _) => {
                        if let Some(elem) = ty.element() {
                            hint(&nodes, &mut hints, rhs, &elem);
                        }
                    }
                }
            }
            tree.push(TypedNode {
                expr,
                ty,
                span,
                shortcut: None,
            });
        }
        Ok(tree)
    }
    fn block(&mut self, body: Block<Symbol>, in_loop: bool) -> Result<(Vec<ir::Statement>, Flow)> {
        let mut checked = Vec::new();
        let mut flow = Flow {
            falls_through: true,
            breaks: false,
        };
        for stmt in body {
            let span = stmt.span;
            if !flow.falls_through {
                return Err(Error::at(
                    span,
                    "E206",
                    "unreachable statement after control transfer",
                ));
            }
            let context = match &stmt.action {
                Action::Bind { annotation, .. } => annotation.as_ref(),
                Action::Assign(name) => Some(&self.locals[name.0]),
                Action::Return => Some(&self.result),
                _ => None,
            };
            let tree = self.expression(stmt.tree, matches!(stmt.action, Action::Call), context)?;
            let (location, ty) = tree
                .last()
                .map_or((span, Type::Unit), |n| (n.span, n.ty.clone()));
            let action = match stmt.action {
                Action::Bind {
                    name,
                    span,
                    mutable,
                    annotation,
                } => {
                    debug_assert_eq!(name.0, self.locals.len());
                    if let Some(t) = &annotation {
                        require(location, t, &ty)?;
                    }
                    self.locals.push(ty);
                    self.mutable.push(mutable);
                    Action::Bind {
                        name,
                        span,
                        mutable,
                        annotation,
                    }
                }
                Action::Assign(name) => {
                    require(location, &self.locals[name.0], &ty)?;
                    Action::Assign(name)
                }
                Action::Print => {
                    if !matches!(ty, Type::Int | Type::Bool | Type::Text) {
                        return Err(Error::at(
                            location,
                            "E204",
                            "print expects Int, Bool or String",
                        ));
                    }
                    Action::Print
                }
                Action::For(id, span, body) => {
                    let elem = ty.iteration().ok_or_else(|| {
                        Error::at(
                            location,
                            "E214",
                            "for expects Range, String, Bytes, list or array",
                        )
                    })?;
                    debug_assert_eq!(id.0, self.locals.len());
                    self.locals.push(elem);
                    self.mutable.push(false);
                    let (body, _) = self.block(body, true)?;
                    Action::For(id, span, body)
                }
                Action::Call => Action::Call,
                Action::Return => {
                    require(location, &self.result, &ty)?;
                    flow.falls_through = false;
                    Action::Return
                }
                Action::Break | Action::Continue => {
                    if !in_loop {
                        return Err(Error::at(
                            span,
                            "E205",
                            "break and continue require an enclosing loop",
                        ));
                    }
                    flow.falls_through = false;
                    if matches!(stmt.action, Action::Break) {
                        flow.breaks = true;
                        Action::Break
                    } else {
                        Action::Continue
                    }
                }
                Action::Block(body) => {
                    let (body, inner) = self.block(body, in_loop)?;
                    flow.breaks |= inner.breaks;
                    flow.falls_through = inner.falls_through;
                    Action::Block(body)
                }
                Action::If(yes, no) => {
                    require(location, &Type::Bool, &ty)?;
                    let (yes, a) = self.block(yes, in_loop)?;
                    let (no, b) = self.block(no, in_loop)?;
                    flow.falls_through = a.falls_through || b.falls_through;
                    flow.breaks |= a.breaks || b.breaks;
                    Action::If(yes, no)
                }
                Action::While(body) => {
                    require(location, &Type::Bool, &ty)?;
                    let (body, inner) = self.block(body, true)?;
                    flow.falls_through =
                        inner.breaks || !matches!(tree.last().unwrap().expr, Expr::Bool(true));
                    Action::While(body)
                }
            };
            checked.push(ir::Statement { action, tree, span });
        }
        Ok((checked, flow))
    }
}
