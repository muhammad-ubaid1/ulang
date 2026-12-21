use crate::{
    ast::{Action, Expr},
    resolver::Local,
    span::Span,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Int,
    Bool,
}
#[derive(Debug)]
pub struct TypedNode {
    pub expr: Expr<Local>,
    pub ty: Type,
    pub span: Span,
}
#[derive(Debug)]
pub struct Statement {
    pub action: Action<Local>,
    pub tree: Vec<TypedNode>,
    pub span: Span,
}
pub type Program = Vec<Statement>;
