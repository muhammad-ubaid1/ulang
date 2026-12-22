use crate::{
    ast::{
        Action, Arm, Block, Builtin, Expr, Function, Method, Node, Parameter, Program, Statement,
        Tag, Type,
    },
    diagnostic::{Error, Result},
    span::Span,
};
use std::collections::HashMap;

/// Dense index in the function table for calls, or in the current frame for locals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Symbol(pub usize);

#[derive(Clone, Copy)]
struct Binding {
    id: Symbol,
    span: Span,
    mutable: bool,
}

struct Scope<'a, 's> {
    tags: &'a HashMap<String, Tag>,
    functions: &'a HashMap<&'s str, (Symbol, Span)>,
    locals: HashMap<&'s str, Binding>,
    next: usize,
}

pub fn resolve(program: Program<&str>) -> Result<Program<Symbol>> {
    let mut signatures = HashMap::new();
    for (i, f) in program.functions.iter().enumerate() {
        if let Some((_, original)) = signatures.insert(f.name, (Symbol(i), f.span)) {
            return Err(
                Error::at(f.span, "E109", "duplicate function").related(original, "first declared")
            );
        }
    }
    let mut tags = HashMap::from([
        ("Ok".into(), Tag::Ok),
        ("Err".into(), Tag::Err),
        ("Some".into(), Tag::Some),
        ("None".into(), Tag::None),
    ]);
    for (id, r) in program
        .records
        .iter()
        .enumerate()
        .filter(|(_, r)| r.is_enum)
    {
        for (slot, f) in r.fields.iter().enumerate() {
            if f.name == "_"
                || signatures.contains_key(f.name.as_str())
                || Builtin::parse(&f.name).is_some()
                || tags
                    .insert(f.name.clone(), Tag::Variant(id, slot))
                    .is_some()
            {
                return Err(Error::at(
                    f.span,
                    "E215",
                    "duplicate or conflicting enum variant",
                ));
            }
        }
    }
    let mut functions = vec![];
    for f in program.functions {
        let mut scope = Scope {
            tags: &tags,
            functions: &signatures,
            locals: HashMap::new(),
            next: 0,
        };
        let mut params = vec![];
        for param in f.params {
            let name = scope.declare(param.name, param.span, false)?;
            params.push(Parameter {
                name,
                span: param.span,
                ty: param.ty,
            });
        }
        let body = scope.block(f.body)?;
        functions.push(Function {
            arity: f.arity,
            name: signatures[f.name].0,
            span: f.span,
            params,
            result: f.result,
            body,
        });
    }
    Ok(Program {
        functions,
        main: program.main,
        records: program.records,
    })
}
impl<'s> Scope<'_, 's> {
    fn declare(&mut self, name: &'s str, span: Span, mutable: bool) -> Result<Symbol> {
        let id = Symbol(self.next);
        if let Some(original) = self.locals.insert(name, Binding { id, span, mutable }) {
            return Err(
                Error::at(span, "E203", "duplicate variable: choose a new name")
                    .related(original.span, "first declared"),
            );
        }
        self.next += 1;
        Ok(id)
    }
    fn lookup(&self, name: &str, span: Span) -> Result<Binding> {
        self.locals.get(name).copied().ok_or_else(|| {
            Error::at(
                span,
                "E104",
                "unknown variable: declare it with let before use",
            )
        })
    }
    fn resolve_node(&self, node: Node<&str>) -> Result<Node<Symbol>> {
        let span = node.span;
        let expr = match node.expr {
            Expr::Int(i) => Expr::Int(i),
            Expr::Fixed(v, t) => Expr::Fixed(v, t),
            Expr::Float(v) => Expr::Float(v),
            Expr::Bool(b) => Expr::Bool(b),
            Expr::Neg(x) => Expr::Neg(x),
            Expr::Not(x) => Expr::Not(x),
            Expr::Bin(op, x, y) => Expr::Bin(op, x, y),
            Expr::Read(name) if !self.locals.contains_key(name) && self.tags.contains_key(name) => {
                Expr::Construct(self.tags[name], None)
            }
            Expr::Read(name) => Expr::Read(self.lookup(name, span)?.id),
            Expr::Text(text) => Expr::Text(text),
            Expr::Bytes(bytes) => Expr::Bytes(bytes),
            Expr::List(v) => Expr::List(v),
            Expr::Tuple(v) => Expr::Tuple(v),
            Expr::Index(a, b) => Expr::Index(a, b),
            Expr::Field(a, b) => Expr::Field(a, b),
            Expr::Record(a, b) => Expr::Record(a, b),
            Expr::Store(a, b) => Expr::Store(a, b),
            Expr::Method(m, a, b) => Expr::Method(m, a, b),
            Expr::Try(x) => Expr::Try(x),
            Expr::Apply(name, types, args) if matches!(name, "Map" | "Set") => {
                if !args.is_empty() {
                    return Err(Error::at(
                        span,
                        "E208",
                        "expected empty collection constructor",
                    ));
                }
                Expr::Empty(match (name, types.as_slice()) {
                    ("Map", [k, v]) => Type::Map(Box::new(k.clone()), Box::new(v.clone())),
                    ("Set", [k]) => Type::Set(Box::new(k.clone())),
                    _ => return Err(Error::at(span, "E218", "wrong collection type arguments")),
                })
            }
            Expr::Apply(name, types, args) => {
                let &(id, _) = self
                    .functions
                    .get(name)
                    .ok_or_else(|| Error::at(span, "E207", "unknown generic function"))?;
                Expr::Apply(id, types, args)
            }
            Expr::Call(name, args)
                if !self.functions.contains_key(name) && self.tags.contains_key(name) =>
            {
                if args.len() != 1 {
                    return Err(Error::at(
                        span,
                        "E208",
                        "expected one variant payload, or omit parentheses for a bare variant",
                    ));
                }
                Expr::Construct(self.tags[name], Some(args[0]))
            }
            Expr::Call(name, args)
                if !self.functions.contains_key(name) && Builtin::parse(name).is_some() =>
            {
                Expr::Builtin(Builtin::parse(name).unwrap(), args)
            }
            Expr::Construct(..) | Expr::Empty(..) | Expr::Builtin(..) => {
                unreachable!("resolved constructor")
            }
            Expr::Call(name, args)
                if !self.functions.contains_key(name)
                    && matches!(name, "len" | "Bytes" | "byte_len" | "scalar_count") =>
            {
                if args.len() != 1 {
                    return Err(Error::at(span, "E208", "expected 1 argument"));
                }
                let method = if name == "Bytes" {
                    Method::AsBytes
                } else {
                    Method::parse(name).unwrap()
                };
                Expr::Method(method, args[0], vec![])
            }
            Expr::Call(name, args) => {
                let &(id, _) = self.functions.get(name).ok_or_else(|| {
                    Error::at(
                        span,
                        "E207",
                        "unknown function: check the name and declaration",
                    )
                })?;
                Expr::Call(id, args)
            }
        };
        Ok(Node { expr, span })
    }
    fn block(&mut self, body: Block<&'s str>) -> Result<Block<Symbol>> {
        let mut introduced = Vec::new();
        let mut resolved = Vec::new();
        for Statement { tree, action, span } in body {
            // An initializer is outside its own binding's scope.
            let tree = tree
                .into_iter()
                .map(|node| self.resolve_node(node))
                .collect::<Result<_>>()?;
            let action = match action {
                Action::Bind {
                    name,
                    span,
                    mutable,
                    annotation,
                } => {
                    introduced.push(name);
                    Action::Bind {
                        name: self.declare(name, span, mutable)?,
                        span,
                        mutable,
                        annotation,
                    }
                }
                Action::Assign(name) => {
                    let target = Span::new(span.start, span.start + name.len());
                    let binding = self.lookup(name, target)?;
                    if !binding.mutable {
                        return Err(Error::at(
                            target,
                            "E107",
                            "cannot assign to immutable binding: use var for mutable locals",
                        )
                        .related(binding.span, "declared"));
                    }
                    Action::Assign(binding.id)
                }
                Action::Print => Action::Print,
                Action::Call => Action::Call,
                Action::Return => Action::Return,
                Action::Break => Action::Break,
                Action::Continue => Action::Continue,
                Action::Block(b) => Action::Block(self.block(b)?),
                Action::If(a, b) => Action::If(self.block(a)?, self.block(b)?),
                Action::For(name, span, body) => {
                    let id = self.declare(name, span, false)?;
                    let body = self.block(body)?;
                    self.locals.remove(name);
                    Action::For(id, span, body)
                }
                Action::Match(arms) => {
                    let mut out = vec![];
                    for arm in arms {
                        let tag =
                            if arm.label == "_" {
                                None
                            } else {
                                Some(*self.tags.get(&arm.label).ok_or_else(|| {
                                    Error::at(arm.span, "E215", "unknown pattern")
                                })?)
                            };
                        let binding = arm
                            .binding
                            .map(|name| self.declare(name, arm.span, false))
                            .transpose()?;
                        let body = self.block(arm.body)?;
                        if let Some(name) = arm.binding {
                            self.locals.remove(name);
                        }
                        out.push(Arm {
                            label: arm.label,
                            span: arm.span,
                            tag,
                            binding,
                            body,
                        });
                    }
                    Action::Match(out)
                }
                Action::While(b) => Action::While(self.block(b)?),
            };
            resolved.push(Statement { action, tree, span });
        }
        for name in introduced {
            self.locals.remove(name);
        }
        Ok(resolved)
    }
}
#[test]
fn case_sensitive_ids_and_scope() {
    use crate::{lexer::lex, parser::parse};
    let ast = parse(lex("fn main(){let x=1;let X=x;print(X)}").unwrap()).unwrap();
    let program = resolve(ast).unwrap();
    assert_eq!(
        program.functions[0].body[1].tree[0].expr,
        Expr::Read(Symbol(0))
    );
    assert_eq!(
        program.functions[0].body[2].tree[0].expr,
        Expr::Read(Symbol(1))
    );
    for code in ["let x=x", "print(y);let y=0"] {
        let text = format!("fn main(){{{code}}}");
        assert_eq!(
            resolve(parse(lex(&text).unwrap()).unwrap())
                .unwrap_err()
                .code,
            "E104"
        );
    }
}
