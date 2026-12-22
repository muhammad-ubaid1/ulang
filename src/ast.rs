use crate::span::Span;
pub type Id = usize;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Type {
    Number(crate::numeric::Number),
    Int,
    Bool,
    Text,
    Bytes,
    Range,
    List(Box<Type>),
    Array(Box<Type>, usize),
    Tuple(Vec<Type>),
    Record(usize, Vec<Type>),
    Param(usize),
    Outcome(Box<Type>, Box<Type>),
    Map(Box<Type>, Box<Type>),
    Set(Box<Type>),
    Optional(Box<Type>),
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
    Range,
}
impl Binary {
    pub fn precedence(self) -> u8 {
        match self {
            Self::Mul | Self::Div | Self::Rem => 5,
            Self::Add | Self::Sub => 4,
            Self::And => 2,
            Self::Or => 1,
            Self::Range => 0,
            _ => 3,
        }
    }
}
/// Children precede their parent in the same expression tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr<Name> {
    Int(i64),
    Fixed(i128, crate::numeric::Number),
    Float(u64),
    Bool(bool),
    Read(Name),
    Neg(Id),
    Not(Id),
    Bin(Binary, Id, Id),
    Call(Name, Vec<Id>),
    Text(String),
    Bytes(Vec<u8>),
    List(Vec<Id>),
    Tuple(Vec<Id>),
    Record(Type, Vec<(Field, Id)>),
    Apply(Name, Vec<Type>, Vec<Id>),
    Construct(Tag, Option<Id>),
    Builtin(Builtin, Vec<Id>),
    Empty(Type),
    Try(Id),
    Field(Id, Field),
    Index(Id, Id),
    Method(Method, Id, Vec<Id>),
    Store(Id, Id),
}
#[derive(Debug)]
pub struct Node<Name> {
    pub expr: Expr<Name>,
    pub span: Span,
}

pub type Block<N, T = Node<N>> = Vec<Statement<N, T>>;
#[derive(Debug)]
pub enum Action<N, T> {
    Bind {
        name: N,
        span: Span,
        mutable: bool,
        annotation: Option<Type>,
    },
    Assign(N),
    Print,
    Call,
    Return,
    Break,
    Continue,
    Block(Block<N, T>),
    If(Block<N, T>, Block<N, T>),
    While(Block<N, T>),
    Match(Vec<Arm<N, T>>),
    For(N, Span, Block<N, T>),
}
#[derive(Debug)]
pub struct Statement<N, T = Node<N>> {
    pub action: Action<N, T>,
    pub tree: Vec<T>,
    pub span: Span,
}
#[derive(Debug, Clone)]
pub struct Parameter<N> {
    pub name: N,
    pub ty: Type,
    pub span: Span,
}
#[derive(Debug)]
pub struct Function<N, T = Node<N>> {
    pub arity: usize,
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
    pub records: Vec<Record>,
}

#[derive(Debug)]
pub struct Record {
    pub arity: usize,
    pub is_enum: bool,
    pub name: String,
    pub fields: Vec<Parameter<String>>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub label: String,
    pub span: Span,
    pub slot: usize,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Method {
    Len,
    Empty,
    Get,
    Slice,
    Push,
    Pop,
    Remove,
    Insert,
    Clear,
    ByteLen,
    ScalarCount,
    Scalars,
    Bytes,
    AsBytes,
    IsSome,
    IsNone,
    Contains,
    ContainsKey,
    Words,
    UnwrapOr,
}

impl Method {
    pub fn parse(name: &str) -> Option<Self> {
        use Method::*;
        Some(match name {
            "len" => Len,
            "is_empty" => Empty,
            "get" => Get,
            "slice" => Slice,
            "push" => Push,
            "pop" => Pop,
            "remove" => Remove,
            "insert" => Insert,
            "clear" => Clear,
            "byte_len" => ByteLen,
            "scalar_count" => ScalarCount,
            "scalars" => Scalars,
            "bytes" => Bytes,
            "is_some" => IsSome,
            "is_none" => IsNone,
            "contains" => Contains,
            "contains_key" => ContainsKey,
            "split_whitespace" => Words,
            "unwrap_or" => UnwrapOr,
            _ => return None,
        })
    }
    pub fn mutates(self) -> bool {
        matches!(
            self,
            Self::Push | Self::Pop | Self::Remove | Self::Insert | Self::Clear
        )
    }
}

#[derive(Debug)]
pub struct Arm<N, T> {
    pub label: String,
    pub span: Span,
    pub tag: Option<Tag>,
    pub binding: Option<N>,
    pub body: Block<N, T>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    Some,
    None,
    Ok,
    Err,
    Variant(usize, usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    Numeric(crate::numeric::Op),
    Args,
    ReadText,
    WriteText,
    Join,
    Exists,
    Env,
    Time,
    Random,
    Sorted,
    Search,
    Abs,
    Assert,
    ReadLine,
    ReadInt,
    ReadBool,
    ParseInt,
    ParseBool,
    Decode,
}

impl Builtin {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "args" => Self::Args,
            "read_text" => Self::ReadText,
            "write_text" => Self::WriteText,
            "path_join" => Self::Join,
            "exists" => Self::Exists,
            "env" => Self::Env,
            "unix_time" => Self::Time,
            "random" => Self::Random,
            "sorted" => Self::Sorted,
            "search" => Self::Search,
            "abs" => Self::Abs,
            "assert" => Self::Assert,
            "read_line" => Self::ReadLine,
            "read_int" => Self::ReadInt,
            "read_bool" => Self::ReadBool,
            "parse_int" => Self::ParseInt,
            "parse_bool" => Self::ParseBool,
            "decode_utf8" => Self::Decode,
            _ => Self::Numeric(crate::numeric::Op::parse(name)?),
        })
    }
}
