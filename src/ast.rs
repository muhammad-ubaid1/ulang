use crate::span::Span;
pub type Id = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Binary {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}
impl Binary {
    pub fn precedence(self) -> u8 {
        match self {
            Self::Mul | Self::Div | Self::Rem => 3,
            Self::Add | Self::Sub => 2,
            _ => 1,
        }
    }
}
/// Children are indices in the same expression tree, always before their parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expr<Name> {
    Int(i64),
    Bool(bool),
    Read(Name),
    Neg(Id),
    Bin(Binary, Id, Id),
}
#[derive(Debug)]
pub struct Node<Name> {
    pub expr: Expr<Name>,
    pub span: Span,
}
#[derive(Debug)]
pub enum Action<Name> {
    Let { name: Name, span: Span },
    Print,
}
#[derive(Debug)]
pub struct Statement<Name> {
    pub action: Action<Name>,
    pub tree: Vec<Node<Name>>,
    pub span: Span,
}
pub type Program<Name> = Vec<Statement<Name>>;
