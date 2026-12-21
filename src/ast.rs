use crate::span::Span;
pub type Id = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Int,
    Bool,
    Unit,
}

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
    And,
    Or,
}
impl Binary {
    pub fn precedence(self) -> u8 {
        match self {
            Self::Mul | Self::Div | Self::Rem => 5,
            Self::Add | Self::Sub => 4,
            Self::And => 2,
            Self::Or => 1,
            _ => 3,
        }
    }
}
/// Children precede their parent in the same expression tree.
#[derive(Debug, PartialEq, Eq)]
pub enum Expr<Name> {
    Int(i64),
    Bool(bool),
    Read(Name),
    Neg(Id),
    Not(Id),
    Bin(Binary, Id, Id),
    Call(Name, Vec<Id>),
}
#[derive(Debug)]
pub struct Node<Name> {
    pub expr: Expr<Name>,
    pub span: Span,
}

pub type Block<N, T = Node<N>> = Vec<Statement<N, T>>;
#[derive(Debug)]
pub enum Action<N, T> {
    Bind { name: N, span: Span, mutable: bool },
    Assign(N),
    Print,
    Call,
    Return,
    Break,
    Continue,
    Block(Block<N, T>),
    If(Block<N, T>, Block<N, T>),
    While(Block<N, T>),
}
#[derive(Debug)]
pub struct Statement<N, T = Node<N>> {
    pub action: Action<N, T>,
    pub tree: Vec<T>,
    pub span: Span,
}
#[derive(Debug, Clone, Copy)]
pub struct Parameter<N> {
    pub name: N,
    pub ty: Type,
    pub span: Span,
}
#[derive(Debug)]
pub struct Function<N, T = Node<N>> {
    pub name: N,
    pub span: Span,
    pub params: Vec<Parameter<N>>,
    pub result: Type,
    pub body: Block<N, T>,
}
#[derive(Debug)]
pub struct Program<N, T = Node<N>> {
    pub functions: Vec<Function<N, T>>,
    pub main: usize,
}
