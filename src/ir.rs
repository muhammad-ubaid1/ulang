use crate::{
    ast::{self, Expr, Id},
    resolver::Symbol,
    span::Span,
};
pub use ast::Type;

pub const CALL_LIMIT: usize = 64;
#[derive(Debug)]
pub struct TypedNode {
    pub expr: Expr<Symbol>,
    pub ty: Type,
    pub span: Span,
    /// On the left child of && or ||, points past the optional right subtree to the operator.
    pub shortcut: Option<Id>,
}
pub type Program = ast::Program<Symbol, TypedNode>;
pub type Statement = ast::Statement<Symbol, TypedNode>;
