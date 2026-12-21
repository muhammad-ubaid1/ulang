use crate::{
    ast::{Action, Expr, Node, Program, Statement},
    diagnostic::{Error, Result},
    span::Span,
};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Local(pub usize);

pub fn resolve(program: Program<&str>) -> Result<Program<Local>> {
    let mut locals: HashMap<&str, (Local, Span)> = HashMap::new();
    let mut resolved = Vec::new();
    for stmt in program {
        let mut tree = Vec::new();
        for Node { expr, span } in stmt.tree {
            let expr = match expr {
                Expr::Int(i) => Expr::Int(i),
                Expr::Bool(b) => Expr::Bool(b),
                Expr::Neg(x) => Expr::Neg(x),
                Expr::Bin(op, x, y) => Expr::Bin(op, x, y),
                Expr::Read(name) => {
                    let &(id, _) = locals.get(name).ok_or_else(|| {
                        Error::at(
                            span,
                            "E104",
                            "unknown variable: declare it with let before use",
                        )
                    })?;
                    Expr::Read(id)
                }
            };
            tree.push(Node { expr, span });
        }
        // An initializer is outside its own binding's scope.
        let action = match stmt.action {
            Action::Print => Action::Print,
            Action::Let { name, span } => {
                let id = Local(locals.len());
                if let Some((_, original)) = locals.insert(name, (id, span)) {
                    return Err(
                        Error::at(span, "E203", "duplicate variable: choose a new name")
                            .related(original, "first declared"),
                    );
                }
                Action::Let { name: id, span }
            }
        };
        resolved.push(Statement {
            action,
            tree,
            span: stmt.span,
        });
    }
    Ok(resolved)
}

#[test]
fn case_sensitive_ids_and_scope() {
    use crate::{lexer::lex, parser::parse};
    let ast = parse(lex("fn main(){let x=1;let X=x;print(X)}").unwrap()).unwrap();
    let program = resolve(ast).unwrap();
    assert_eq!(program[1].tree[0].expr, Expr::Read(Local(0)));
    assert_eq!(program[2].tree[0].expr, Expr::Read(Local(1)));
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
