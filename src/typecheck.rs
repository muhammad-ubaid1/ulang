use crate::{
    ast::{self, Action, Binary, Expr},
    diagnostic::{Error, Result},
    ir::{self, Type, TypedNode},
    resolver::Local,
};

pub fn lower(program: ast::Program<Local>) -> Result<ir::Program> {
    let mut locals = Vec::new();
    let mut checked = Vec::new();
    for stmt in program {
        let mut tree: Vec<TypedNode> = Vec::new();
        for ast::Node { expr, span } in stmt.tree {
            let ty = match expr {
                Expr::Int(_) => Type::Int,
                Expr::Bool(_) => Type::Bool,
                Expr::Read(id) => locals[id.0],
                Expr::Neg(a) => {
                    if tree[a].ty != Type::Int {
                        return Err(Error::at(
                            span,
                            "E201",
                            "unary minus expected Int, found Bool",
                        )
                        .related(tree[a].span, "operand"));
                    }
                    Type::Int
                }
                Expr::Bin(op, a, b) => {
                    let expected = match op {
                        Binary::Eq | Binary::Ne => tree[a].ty,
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
            tree.push(TypedNode { expr, ty, span });
        }
        if let Action::Let { .. } = stmt.action {
            locals.push(tree.last().expect("parsed initializer").ty);
        }
        checked.push(ir::Statement {
            action: stmt.action,
            tree,
            span: stmt.span,
        });
    }
    Ok(checked)
}
