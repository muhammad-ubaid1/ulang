use crate::{
    ast::{Action, Block, Expr, Function, Node, Parameter, Program, Statement},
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
    let mut functions = vec![];
    for f in program.functions {
        let mut scope = Scope {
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
            Expr::Bool(b) => Expr::Bool(b),
            Expr::Neg(x) => Expr::Neg(x),
            Expr::Not(x) => Expr::Not(x),
            Expr::Bin(op, x, y) => Expr::Bin(op, x, y),
            Expr::Read(name) => Expr::Read(self.lookup(name, span)?.id),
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
                } => {
                    introduced.push(name);
                    Action::Bind {
                        name: self.declare(name, span, mutable)?,
                        span,
                        mutable,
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
