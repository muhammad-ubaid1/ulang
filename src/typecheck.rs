use crate::{
    ast::{self, Action, Arm, Binary, Block, Expr, Function, Method, Parameter, Record, Tag},
    data,
    diagnostic::{Error, Result},
    ir::{self, Type, TypedNode},
    resolver::Symbol,
    span::Span,
};

struct Signature {
    arity: usize,
    params: Vec<Parameter<Symbol>>,
    result: Type,
    span: Span,
}
struct Checker<'a> {
    functions: &'a [Signature],
    obligations: std::collections::BTreeMap<usize, Span>,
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
        f.result.validate(&program.records, f.span)?;
        for p in &f.params {
            p.ty.validate(&program.records, p.span)?;
        }
    }
    let signatures: Vec<_> = program
        .functions
        .iter()
        .map(|f| Signature {
            arity: f.arity,
            params: f.params.clone(),
            result: f.result.clone(),
            span: f.span,
        })
        .collect();
    let mut functions = Vec::new();
    for f in program.functions {
        let mut checker = Checker {
            obligations: f
                .params
                .iter()
                .filter(|p| matches!(p.ty, Type::Outcome(..)))
                .map(|p| (p.name.0, p.span))
                .collect(),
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
        if !checker.obligations.is_empty() {
            let used = checker.required_uses(&body, Default::default(), None)?;
            for p in &f.params {
                checker.verify_use(p.name, &used)?
            }
        }
        functions.push(Function {
            arity: f.arity,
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

fn unhandled(span: Span) -> Error {
    Error::at(
        span,
        "E217",
        "unused Result: handle it with match, propagate it with ? or pass it on",
    )
}
type Nodes = [ast::Node<Symbol>];

/// Push context down into literal children only. All other expressions synthesize
/// their types in postorder, including long arithmetic chains.
fn hint(nodes: &Nodes, hints: &mut [Option<Type>], root: usize, ty: &Type) {
    match (&nodes[root].expr, ty) {
        (Expr::Construct(tag, payload), _) => {
            hints[root] = Some(ty.clone());
            let inner = match (tag, ty) {
                (Tag::Ok, Type::Outcome(t, _))
                | (Tag::Err, Type::Outcome(_, t))
                | (Tag::Some, Type::Optional(t)) => Some(t),
                _ => None,
            };
            if let (Some(i), Some(t)) = (payload, inner) {
                hint(nodes, hints, *i, t)
            }
        }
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

fn arguments(expr: &Expr<Symbol>) -> &[Type] {
    match expr {
        Expr::Apply(_, types, _) => types,
        _ => &[],
    }
}
type Uses = std::collections::BTreeSet<usize>;
impl Checker<'_> {
    fn verify_use(&self, id: Symbol, used: &Uses) -> Result<()> {
        if let Some(span) = self.obligations.get(&id.0) {
            if !used.contains(&id.0) {
                return Err(unhandled(*span));
            }
        }
        Ok(())
    }
    // Walk backward. Only uses common to every successor are guaranteed.
    fn required_uses(
        &self,
        body: &[ir::Statement],
        mut used: Uses,
        loop_after: Option<&Uses>,
    ) -> Result<Uses> {
        for stmt in body.iter().rev() {
            match &stmt.action {
                Action::Bind { name, .. } => {
                    self.verify_use(*name, &used)?;
                    used.remove(&name.0);
                }
                Action::Return => used.clear(),
                Action::Break | Action::Continue => used = loop_after.cloned().unwrap_or_default(),
                Action::Block(b) => used = self.required_uses(b, used, loop_after)?,
                Action::If(a, b) => {
                    let yes = self.required_uses(a, used.clone(), loop_after)?;
                    let no = self.required_uses(b, used, loop_after)?;
                    used = &yes & &no;
                }
                Action::Match(arms) => {
                    let mut common: Option<Uses> = None;
                    for arm in arms {
                        let mut branch = self.required_uses(&arm.body, used.clone(), loop_after)?;
                        if let Some(id) = arm.binding {
                            self.verify_use(id, &branch)?;
                            branch.remove(&id.0);
                        }
                        common = Some(if let Some(old) = common {
                            &old & &branch
                        } else {
                            branch
                        });
                    }
                    used = common.unwrap_or_default();
                }
                Action::For(id, _, b) => {
                    let branch = self.required_uses(b, used.clone(), Some(&used))?;
                    self.verify_use(*id, &branch)?;
                    used = &branch & &used;
                }
                Action::While(b) => {
                    let branch = self.required_uses(b, used.clone(), Some(&used))?;
                    used = if matches!(stmt.tree.last().unwrap().expr, Expr::Bool(true)) {
                        branch
                    } else {
                        &branch & &used
                    };
                }
                _ => (),
            }
            // A right operand can be skipped. A ? may skip everything
            // that follows it, including statements after this one.
            let mut optional_until = 0;
            let mut reads = vec![];
            for (i, node) in stmt.tree.iter().enumerate() {
                if matches!(node.expr, Expr::Try(_)) {
                    used.clear();
                    break;
                }
                if i >= optional_until {
                    if let Expr::Read(id) = node.expr {
                        if self.obligations.contains_key(&id.0) {
                            reads.push(id.0)
                        }
                    }
                }
                if let Some(end) = node.shortcut {
                    optional_until = optional_until.max(end)
                }
            }
            used.extend(reads);
        }
        Ok(used)
    }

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
                Expr::Call(id, args) | Expr::Apply(id, _, args) => {
                    let types = arguments(&node.expr);
                    let signature = &self.functions[id.0];
                    if types.len() != signature.arity {
                        return Err(Error::at(
                            node.span,
                            "E218",
                            format!(
                                "expected {} type arguments, found {}",
                                signature.arity,
                                types.len()
                            ),
                        ));
                    }
                    for t in types {
                        t.validate(self.records, node.span)?;
                        t.check_argument(node.span)?;
                    }
                    for (&a, p) in args.iter().zip(&signature.params) {
                        let ty = p.ty.substitute(types);
                        ty.check_size(node.span)?;
                        hint(&nodes, &mut hints, a, &ty);
                    }
                }
                Expr::Construct(Tag::Variant(id, slot), Some(value)) => hint(
                    &nodes,
                    &mut hints,
                    *value,
                    &self.records[*id].fields[*slot].ty,
                ),
                Expr::Record(ty @ Type::Record(id, types), fields) => {
                    ty.validate(self.records, node.span)?;
                    if self.records[*id].is_enum {
                        return Err(Error::at(
                            node.span,
                            "E215",
                            "construct an enum with a variant",
                        ));
                    }
                    for (field, arg) in fields {
                        if let Some(p) = self.records[*id]
                            .fields
                            .iter()
                            .find(|p| p.name == field.label)
                        {
                            let ty = p.ty.substitute(types);
                            ty.check_size(node.span)?;
                            hint(&nodes, &mut hints, *arg, &ty);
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
                Expr::Fixed(_,n)=>n.ty(),
                Expr::Float(_)=>Type::Number(crate::numeric::Number::Float),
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
                Expr::Record(ref ty, ref mut fields) => {
                    let Type::Record(id,_) = ty else{unreachable!()};
                    let record = &self.records[*id];
                    let mut seen = vec![false; record.fields.len()];
                    for (field, arg) in fields {
                        let expected = data::field_type(self.records, ty, field)?;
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
                    ty.clone()
                }
                Expr::Construct(tag,value)=>crate::tagged::construct(tag,value,hints[i].as_ref(),&tree,self.records,span)?,
                Expr::Builtin(op,ref args)=>crate::tagged::builtin(op,args,&tree,span)?,
                Expr::Empty(ref ty)=>{ty.validate(self.records,span)?;ty.clone()}
                Expr::Try(base)=>match (&tree[base].ty,&self.result){
                    (Type::Optional(t),Type::Optional(_))=>*t.clone(),
                    (Type::Outcome(t,e),Type::Outcome(_,other)) if e==other=>*t.clone(),
                    _=>return Err(Error::at(span,"E216","? needs a compatible Option or Result return type with the same error type"))
                },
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
                Expr::Call(id, ref args)|Expr::Apply(id,_,ref args) => {
                    let types=arguments(&expr);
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
                        require(tree[arg].span, &param.ty.substitute(types), &tree[arg].ty)
                            .map_err(|e| e.related(param.span, "parameter declared"))?;
                    }
                    signature.result.substitute(types)
                }
                Expr::Neg(a) | Expr::Not(a) => {
                    let expected = if matches!(expr, Expr::Neg(_)) {
                        tree[a].ty.number().filter(|n|n.signed()).map_or(Type::Int,|n|n.ty())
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
                        Binary::Range=>Type::Int,
                        _=>tree[a].ty.number().map_or(Type::Int,|n|n.ty()),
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
                    (Some(Method::Insert), Type::Map(_, t)) => hint(&nodes, &mut hints, rhs, t),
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
            if let Action::Bind {
                annotation: Some(t),
                ..
            } = &stmt.action
            {
                t.validate(self.records, span)?;
            }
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
                    if matches!(ty, Type::Outcome(..)) {
                        if mutable {
                            return Err(Error::at(
                                span,
                                "E217",
                                "use let to bind a Result before handling it",
                            ));
                        }
                        self.obligations.insert(name.0, span);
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
                    if !matches!(ty, Type::Int | Type::Number(_) | Type::Bool | Type::Text) {
                        return Err(Error::at(
                            location,
                            "E204",
                            "print expects a number, Bool or String",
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
                    if matches!(elem, Type::Outcome(..)) {
                        self.obligations.insert(id.0, span);
                    }
                    self.locals.push(elem);
                    self.mutable.push(false);
                    let (body, _) = self.block(body, true)?;
                    Action::For(id, span, body)
                }
                Action::Match(arms) => {
                    let mut remaining = ty.patterns(self.records, location)?;
                    let mut output = vec![];
                    flow.falls_through = false;
                    for arm in arms {
                        if remaining.is_empty() {
                            return Err(Error::at(arm.span, "E215", "unreachable pattern"));
                        }
                        let payload = if let Some(tag) = arm.tag {
                            let pos =
                                remaining
                                    .iter()
                                    .position(|(t, _)| *t == tag)
                                    .ok_or_else(|| {
                                        Error::at(
                                            arm.span,
                                            "E215",
                                            "duplicate or incompatible pattern",
                                        )
                                    })?;
                            remaining.remove(pos).1
                        } else {
                            remaining.clear();
                            None
                        };
                        match (arm.binding, payload) {
                            (Some(id), Some(t)) => {
                                if matches!(t, Type::Outcome(..)) {
                                    self.obligations.insert(id.0, arm.span);
                                }
                                self.locals.push(t);
                                self.mutable.push(false);
                            }
                            (None, None) => (),
                            _ => {
                                return Err(Error::at(
                                    arm.span,
                                    "E215",
                                    "wrong payload binding for pattern",
                                ))
                            }
                        }
                        let (body, branch) = self.block(arm.body, in_loop)?;
                        flow.falls_through |= branch.falls_through;
                        flow.breaks |= branch.breaks;
                        output.push(Arm {
                            body,
                            tag: arm.tag,
                            binding: arm.binding,
                            label: arm.label,
                            span: arm.span,
                        });
                    }
                    if let Some((tag, _)) = remaining.first() {
                        let name = match tag {
                            Tag::Variant(id, slot) => self.records[*id].fields[*slot].name.clone(),
                            _ => format!("{tag:?}"),
                        };
                        return Err(Error::at(
                            location,
                            "E215",
                            format!("missing match case {name}"),
                        ));
                    }
                    Action::Match(output)
                }
                Action::Call => {
                    if matches!(ty, Type::Outcome(..)) {
                        return Err(unhandled(location));
                    }
                    Action::Call
                }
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

// Only literal and pure operator nodes can reach constant evaluation.
pub fn constant(nodes: Vec<ast::Node<&str>>, ty: Option<Type>) -> Result<Expr<&str>> {
    let mut pure = Vec::new();
    for node in nodes {
        let expr = match node.expr {
            Expr::Int(n) => Expr::Int(n),
            Expr::Fixed(v, t) => Expr::Fixed(v, t),
            Expr::Float(v) => Expr::Float(v),
            Expr::Bool(b) => Expr::Bool(b),
            Expr::Text(s) => Expr::Text(s),
            Expr::Neg(i) => Expr::Neg(i),
            Expr::Not(i) => Expr::Not(i),
            Expr::Bin(op, a, b) if op != Binary::Range => Expr::Bin(op, a, b),
            _ => {
                return Err(Error::at(
                    node.span,
                    "E222",
                    "constant requires literals, earlier constants and pure operators",
                ))
            }
        };
        pure.push(ast::Node {
            expr,
            span: node.span,
        })
    }
    let checker = Checker {
        functions: &[],
        obligations: Default::default(),
        locals: vec![],
        mutable: vec![],
        records: &[],
        result: Type::Unit,
    };
    let tree = checker.expression(pure, false, ty.as_ref())?;
    let last = tree.last().unwrap();
    if let Some(t) = ty {
        require(last.span, &t, &last.ty)?;
    }
    crate::interpreter::fold(&tree)
}
