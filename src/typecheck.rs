use crate::{
    ast::{self, Action, Binary, Block, Expr, Function, Parameter},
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
    result: Type,
}

/// Reachable edges that can affect the enclosing block or loop.
#[derive(Default)]
struct Flow {
    falls_through: bool,
    breaks: bool,
}

pub fn lower(program: ast::Program<Symbol>) -> Result<ir::Program> {
    let signatures: Vec<_> = program
        .functions
        .iter()
        .map(|f| Signature {
            params: f.params.clone(),
            result: f.result,
            span: f.span,
        })
        .collect();
    let mut functions = Vec::new();
    for f in program.functions {
        let mut checker = Checker {
            locals: f.params.iter().map(|p| p.ty).collect(),
            functions: &signatures,
            result: f.result,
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
            result: f.result,
            body,
        });
    }
    Ok(ir::Program {
        functions,
        main: program.main,
    })
}

fn require(span: Span, expected: Type, actual: Type) -> Result<()> {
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

impl Checker<'_> {
    fn expression(&self, nodes: Vec<ast::Node<Symbol>>, discard: bool) -> Result<Vec<TypedNode>> {
        let mut tree: Vec<TypedNode> = Vec::new();
        let len = nodes.len();
        for ast::Node { expr, span } in nodes {
            let ty = match expr {
                Expr::Int(_) => Type::Int,
                Expr::Bool(_) => Type::Bool,
                Expr::Read(id) => self.locals[id.0],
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
                        require(tree[arg].span, param.ty, tree[arg].ty)
                            .map_err(|e| e.related(param.span, "parameter declared"))?;
                    }
                    if signature.result == Type::Unit && !(discard && tree.len() + 1 == len) {
                        return Err(Error::at(
                            span,
                            "E209",
                            "Unit call must be a standalone statement",
                        ));
                    }
                    signature.result
                }
                Expr::Neg(a) | Expr::Not(a) => {
                    let expected = if matches!(expr, Expr::Neg(_)) {
                        Type::Int
                    } else {
                        Type::Bool
                    };
                    let actual = tree[a].ty;
                    if actual != expected {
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
                        Binary::Eq | Binary::Ne => tree[a].ty,
                        Binary::And | Binary::Or => {
                            tree[a].shortcut = Some(tree.len());
                            Type::Bool
                        }
                        _ => Type::Int,
                    };
                    for index in [a, b] {
                        let actual = tree[index].ty;
                        if actual != expected {
                            return Err(Error::at(
                                span,
                                "E202",
                                format!("operator expected {expected:?}, found {actual:?}"),
                            )
                            .related(tree[index].span, "incompatible operand"));
                        }
                    }
                    match op {
                        Binary::Add | Binary::Sub | Binary::Mul | Binary::Div | Binary::Rem => {
                            Type::Int
                        }
                        _ => Type::Bool,
                    }
                }
            };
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
            let tree = self.expression(stmt.tree, matches!(stmt.action, Action::Call))?;
            let (location, ty) = tree.last().map_or((span, Type::Unit), |n| (n.span, n.ty));
            let action = match stmt.action {
                Action::Bind {
                    name,
                    span,
                    mutable,
                } => {
                    debug_assert_eq!(name.0, self.locals.len());
                    self.locals.push(ty);
                    Action::Bind {
                        name,
                        span,
                        mutable,
                    }
                }
                Action::Assign(name) => {
                    require(location, self.locals[name.0], ty)?;
                    Action::Assign(name)
                }
                Action::Print => Action::Print,
                Action::Call => Action::Call,
                Action::Return => {
                    require(location, self.result, ty)?;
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
                    require(location, Type::Bool, ty)?;
                    let (yes, a) = self.block(yes, in_loop)?;
                    let (no, b) = self.block(no, in_loop)?;
                    flow.falls_through = a.falls_through || b.falls_through;
                    flow.breaks |= a.breaks || b.breaks;
                    Action::If(yes, no)
                }
                Action::While(body) => {
                    require(location, Type::Bool, ty)?;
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
