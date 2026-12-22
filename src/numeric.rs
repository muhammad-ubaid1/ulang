//! Width-aware scalar types and reference operations. Native lowering uses
//! checked methods on Rust primitives independently of this evaluator.
use crate::{
    ast::{Binary, Tag, Type},
    diagnostic::{Error, Result},
    ir::TypedNode,
    span::Span,
    values::{Trap, Value},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Number {
    I8,
    I16,
    I32,
    I64,
    U8,
    U16,
    U32,
    U64,
    Float,
}

impl Number {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "i8" => Self::I8,
            "i16" => Self::I16,
            "i32" => Self::I32,
            "i64" | "Int" => Self::I64,
            "u8" => Self::U8,
            "u16" => Self::U16,
            "u32" => Self::U32,
            "u64" => Self::U64,
            "Float" => Self::Float,
            _ => return None,
        })
    }
    pub fn rust(self) -> &'static str {
        match self {
            Self::I8 => "i8",
            Self::I16 => "i16",
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::U8 => "u8",
            Self::U16 => "u16",
            Self::U32 => "u32",
            Self::U64 => "u64",
            Self::Float => "f64",
        }
    }
    pub fn ty(self) -> Type {
        if self == Self::I64 {
            Type::Int
        } else {
            Type::Number(self)
        }
    }
    fn bits(self) -> u32 {
        match self {
            Self::I8 | Self::U8 => 8,
            Self::I16 | Self::U16 => 16,
            Self::I32 | Self::U32 => 32,
            _ => 64,
        }
    }
    pub fn signed(self) -> bool {
        !matches!(self, Self::U8 | Self::U16 | Self::U32 | Self::U64)
    }
    pub fn bounds(self) -> (i128, i128) {
        let size = 1i128 << self.bits();
        let low = if self.signed() { -size / 2 } else { 0 };
        (low, low + size - 1)
    }
    fn make(self, n: i128) -> std::result::Result<Value, Trap> {
        let (lo, hi) = self.bounds();
        if !(lo..=hi).contains(&n) {
            return Err(Trap::Overflow);
        }
        Ok(if self == Self::I64 {
            Value::Int(n as i64)
        } else {
            Value::Fixed(n, self)
        })
    }
}
impl Type {
    pub fn number(&self) -> Option<Number> {
        match self {
            Type::Int => Some(Number::I64),
            Type::Number(t) => Some(*t),
            _ => None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Cast(Number, bool),
    WrapAdd,
    WrapSub,
    WrapMul,
    And,
    Or,
    Xor,
    Not,
    Left,
    Right,
    Sqrt,
}
impl Op {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "wrapping_add" => Self::WrapAdd,
            "wrapping_sub" => Self::WrapSub,
            "wrapping_mul" => Self::WrapMul,
            "bit_and" => Self::And,
            "bit_or" => Self::Or,
            "bit_xor" => Self::Xor,
            "bit_not" => Self::Not,
            "shl" => Self::Left,
            "shr" => Self::Right,
            "sqrt" => Self::Sqrt,
            _ => {
                let name = s.strip_prefix("to_").unwrap_or(s);
                let t = match name {
                    "int" => Number::I64,
                    "float" => Number::Float,
                    _ => Number::parse(name)?,
                };
                Self::Cast(t, name != s)
            }
        })
    }
    pub fn check(self, args: &[usize], tree: &[TypedNode], span: Span) -> Result<Type> {
        let arity = if matches!(self, Self::Cast(..) | Self::Not | Self::Sqrt) {
            1
        } else {
            2
        };
        if args.len() != arity {
            return Err(Error::at(
                span,
                "E208",
                format!("expected {arity} arguments"),
            ));
        }
        let first = &tree[args[0]].ty;
        let n = first
            .number()
            .ok_or_else(|| Error::at(span, "E204", "expected numeric argument"))?;
        if let Self::Cast(target, recover) = self {
            return Ok(if recover {
                Type::Outcome(Box::new(target.ty()), Box::new(Type::Text))
            } else {
                target.ty()
            });
        }
        if (n == Number::Float) != (self == Self::Sqrt) {
            return Err(Error::at(
                span,
                "E204",
                "sqrt requires Float, bit and wrapping operations require integers",
            ));
        }
        if arity == 2 {
            let expected = if matches!(self, Self::Left | Self::Right) {
                &Type::Int
            } else {
                first
            };
            crate::typecheck::require(tree[args[1]].span, expected, &tree[args[1]].ty)?;
        }
        Ok(first.clone())
    }
}

type Eval = std::result::Result<Value, Trap>;
pub fn negate(x: &Value) -> Eval {
    match x {
        Value::Int(n) => n.checked_neg().map(Value::Int).ok_or(Trap::Overflow),
        Value::Fixed(n, t) => t.make(-n),
        Value::Float(n) => Ok(Value::Float(-n)),
        _ => unreachable!("checked sign"),
    }
}
pub fn float(op: Binary, x: f64, y: f64) -> Value {
    use Binary::*;
    match op {
        Add => Value::Float(x + y),
        Sub => Value::Float(x - y),
        Mul => Value::Float(x * y),
        Div => Value::Float(x / y),
        Rem => Value::Float(x % y),
        Lt => Value::Bool(x < y),
        Le => Value::Bool(x <= y),
        Gt => Value::Bool(x > y),
        Ge => Value::Bool(x >= y),
        _ => unreachable!("checked float"),
    }
}
pub fn fixed(op: Binary, t: Number, x: i128, y: i128) -> Eval {
    use Binary::*;
    match op {
        Add => t.make(x + y),
        Sub => t.make(x - y),
        Mul => t.make(x.checked_mul(y).ok_or(Trap::Overflow)?),
        Div | Rem if y == 0 => Err(Trap::Zero),
        Div | Rem if x == t.bounds().0 && y == -1 => Err(Trap::Overflow),
        Div => t.make(x / y),
        Rem => t.make(x % y),
        Lt => Ok(Value::Bool(x < y)),
        Le => Ok(Value::Bool(x <= y)),
        Gt => Ok(Value::Bool(x > y)),
        Ge => Ok(Value::Bool(x >= y)),
        _ => unreachable!("checked fixed integer"),
    }
}
fn integer(v: &Value) -> (Number, i128) {
    match v {
        Value::Fixed(x, n) => (*n, *x),
        Value::Int(x) => (Number::I64, i128::from(*x)),
        _ => unreachable!("checked integer"),
    }
}
fn cast(v: &Value, target: Number) -> Eval {
    if target == Number::Float {
        return Ok(match v {
            Value::Float(_) => v.clone(),
            _ => Value::Float(integer(v).1 as f64),
        });
    }
    let n = match v {
        Value::Float(f) if f.is_finite() => f.trunc() as i128,
        Value::Float(_) => return Err(Trap::Conversion),
        _ => integer(v).1,
    };
    target.make(n).map_err(|_| Trap::Conversion)
}
pub fn eval(op: Op, args: &[usize], data: &[Value]) -> Eval {
    let a = &data[args[0]];
    if let Op::Cast(target, recover) = op {
        let result = cast(a, target);
        if !recover {
            return result;
        }
        let (tag, payload) = match result {
            Ok(v) => (Tag::Ok, v),
            Err(_) => (Tag::Err, Value::Text("conversion out of range".into())),
        };
        return Ok(Value::Tagged(tag, Some(Box::new(payload))));
    }
    if let Value::Float(f) = a {
        return Ok(Value::Float(f.sqrt()));
    }
    let (t, x) = integer(a);
    let y = args.get(1).map_or(0, |i| integer(&data[*i]).1);
    let raw = match op {
        Op::Left | Op::Right if y < 0 || y >= i128::from(t.bits()) => return Err(Trap::Shift),
        Op::Left => x << y,
        Op::Right => x >> y,
        Op::WrapAdd => x + y,
        Op::WrapSub => x - y,
        Op::WrapMul => x.wrapping_mul(y),
        Op::And => x & y,
        Op::Or => x | y,
        Op::Xor => x ^ y,
        Op::Not => !x,
        _ => unreachable!("checked numeric operation"),
    };
    let (lo, _) = t.bounds();
    t.make((raw.wrapping_sub(lo)).rem_euclid(1i128 << t.bits()) + lo)
}

#[cfg(test)]
mod tests {
    use super::Number;
    #[test]
    fn primitive_boundaries() {
        for (kind, lo, hi) in [
            (Number::I8, -128, 127),
            (Number::I16, -32768, 32767),
            (Number::I32, -2147483648, 2147483647),
            (Number::I64, i64::MIN as i128, i64::MAX as i128),
            (Number::U8, 0, 255),
            (Number::U16, 0, 65535),
            (Number::U32, 0, 4294967295),
            (Number::U64, 0, u64::MAX as i128),
        ] {
            assert_eq!(kind.bounds(), (lo, hi));
            assert!(kind.make(lo).is_ok() && kind.make(hi).is_ok());
            assert!(kind.make(lo - 1).is_err() && kind.make(hi + 1).is_err());
            assert_eq!(kind.ty().number(), Some(kind));
        }
    }
    #[test]
    fn decimals_ranges_and_suffixes() {
        use crate::{lexer::lex, token::Kind::*};
        let tokens = lex("1.25 1..2 127i8 0u64").unwrap();
        let kinds: Vec<_> = tokens.iter().map(|t| t.kind).collect();
        assert_eq!(kinds, [Float, Integer, Range, Integer, Fixed, Fixed, Eof]);
        assert_eq!((tokens[4].span.start, tokens[4].span.end), (10, 15));
    }
}
