//! Independent data operations for the reference interpreter.
use crate::{
    ast::{Builtin, Expr, Method, Tag, Type},
    ir::TypedNode,
};

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Unit,
    Int(i64),
    Fixed(i128, crate::numeric::Number),
    Float(f64),
    Bool(bool),
    Text(String),
    Seq(Vec<Value>),
    Range(i64, i64),
    Tagged(Tag, Option<Box<Value>>),
}
#[derive(Debug, PartialEq, Eq)]
pub enum Trap {
    Assertion,
    Conversion,
    Shift,
    Overflow,
    Zero,
    Depth,
    Bounds,
    Byte,
    Nesting,
}

impl Value {
    pub fn int(&self) -> i64 {
        let Self::Int(n) = self else {
            unreachable!("checked Int")
        };
        *n
    }
    fn seq(&self) -> &[Value] {
        let Self::Seq(items) = self else {
            unreachable!("checked collection")
        };
        items
    }
    fn seq_mut(&mut self) -> &mut Vec<Value> {
        let Self::Seq(items) = self else {
            unreachable!("checked collection")
        };
        items
    }
    fn text(&self) -> &str {
        let Self::Text(text) = self else {
            unreachable!("checked String")
        };
        text
    }
    fn optional(&self) -> Option<&Value> {
        self.parts().1
    }
    pub fn parts(&self) -> (Tag, Option<&Value>) {
        let Self::Tagged(tag, v) = self else {
            unreachable!("checked variant")
        };
        (*tag, v.as_deref())
    }
    fn option(v: Option<Box<Value>>) -> Self {
        Self::Tagged(if v.is_some() { Tag::Some } else { Tag::None }, v)
    }
    fn checked_byte(&self) -> Result<(), Trap> {
        if !(0..=255).contains(&self.int()) {
            return Err(Trap::Byte);
        }
        Ok(())
    }
    pub fn depth(&self, remaining: usize) -> Result<(), Trap> {
        if remaining == 0 {
            return Err(Trap::Nesting);
        }
        match self {
            Self::Seq(items) => {
                for item in items {
                    item.depth(remaining - 1)?;
                }
            }
            Self::Tagged(_, Some(v)) => v.depth(remaining - 1)?,
            _ => (),
        }
        Ok(())
    }
    pub fn snapshot(self) -> Box<dyn Iterator<Item = Value>> {
        match self {
            Self::Range(a, b) => Box::new((a..b).map(Value::Int)),
            Self::Seq(items) => Box::new(items.into_iter()),
            Self::Text(s) => Box::new(
                s.chars()
                    .map(|c| Value::Text(c.to_string()))
                    .collect::<Vec<_>>()
                    .into_iter(),
            ),
            _ => unreachable!("checked iterator"),
        }
    }
    fn slice(&self, a: i64, b: i64) -> Result<Value, Trap> {
        let items = self.seq();
        if a < 0 || a > b || b > items.len() as i64 {
            return Err(Trap::Bounds);
        }
        Ok(Self::Seq(items[a as usize..b as usize].to_vec()))
    }
}
fn position(i: i64, len: usize) -> Result<usize, Trap> {
    if i < 0 || i >= len as i64 {
        Err(Trap::Bounds)
    } else {
        Ok(i as usize)
    }
}
fn place<'a>(
    tree: &[TypedNode],
    id: usize,
    values: &[Value],
    locals: &'a mut [Value],
) -> Result<&'a mut Value, Trap> {
    match &tree[id].expr {
        Expr::Read(name) => Ok(&mut locals[name.0]),
        Expr::Field(base, field) => {
            Ok(&mut place(tree, *base, values, locals)?.seq_mut()[field.slot])
        }
        Expr::Index(base, index) => {
            let items = place(tree, *base, values, locals)?.seq_mut();
            let slot = position(values[*index].int(), items.len())?;
            Ok(&mut items[slot])
        }
        _ => unreachable!("checked mutation path"),
    }
}

fn check_root(tree: &[TypedNode], mut id: usize, locals: &[Value]) -> Result<(), Trap> {
    loop {
        match tree[id].expr {
            Expr::Read(name) => return locals[name.0].depth(96),
            Expr::Field(base, _) | Expr::Index(base, _) => id = base,
            _ => unreachable!("checked mutation path"),
        }
    }
}

pub fn evaluate(
    tree: &[TypedNode],
    id: usize,
    values: &[Value],
    locals: &mut [Value],
    arguments: &[std::ffi::OsString],
) -> Result<Value, Trap> {
    let node = &tree[id];
    let copy = |ids: &[usize]| ids.iter().map(|&i| values[i].clone()).collect::<Vec<_>>();
    let result = match &node.expr {
        Expr::Construct(tag, value) => {
            Value::Tagged(*tag, value.map(|i| Box::new(values[i].clone())))
        }
        Expr::Builtin(Builtin::Numeric(op), args) => crate::numeric::eval(*op, args, values)?,
        Expr::Builtin(Builtin::Assert, args) => {
            if values[args[0]] != Value::Bool(true) {
                return Err(Trap::Assertion);
            }
            Value::Unit
        }
        Expr::Builtin(Builtin::Abs, args) => {
            Value::Int(values[args[0]].int().checked_abs().ok_or(Trap::Overflow)?)
        }
        Expr::Builtin(op, args) => input(*op, args, values, arguments),
        Expr::Empty(_) => Value::Seq(vec![]),
        Expr::Text(text) => Value::Text(text.clone()),
        Expr::Bytes(bytes) => Value::Seq(bytes.iter().map(|&b| Value::Int(b.into())).collect()),
        Expr::List(ids) | Expr::Tuple(ids) => {
            if node.ty == Type::Bytes {
                for &i in ids {
                    values[i].checked_byte()?;
                }
            }
            Value::Seq(copy(ids))
        }
        Expr::Record(_, fields) => {
            let mut data = vec![Value::Unit; fields.len()];
            for (f, v) in fields {
                data[f.slot] = values[*v].clone();
            }
            Value::Seq(data)
        }
        Expr::Field(base, f) => values[*base].seq()[f.slot].clone(),
        Expr::Index(base, key) => {
            let source = &values[*base];
            match values[*key] {
                Value::Range(a, b) => source.slice(a, b)?,
                Value::Int(n) => source.seq()[position(n, source.seq().len())?].clone(),
                _ => unreachable!("checked index"),
            }
        }
        Expr::Store(lhs, rhs) => {
            // The RHS can shrink this collection. Validate the destination first.
            let destination = place(tree, *lhs, values, locals)?;
            if let Expr::Index(base, _) = tree[*lhs].expr {
                if tree[base].ty == Type::Bytes {
                    values[*rhs].checked_byte()?;
                }
            }
            *destination = values[*rhs].clone();
            check_root(tree, *lhs, locals)?;
            Value::Unit
        }
        Expr::Method(method, base, args) if method.mutates() => {
            let seq = place(tree, *base, values, locals)?.seq_mut();
            let element = |n: usize| -> Result<Value, Trap> {
                let v = &values[args[n]];
                if tree[*base].ty == Type::Bytes {
                    v.checked_byte()?;
                }
                Ok(v.clone())
            };
            let output = match method {
                Method::Push => {
                    seq.push(element(0)?);
                    Value::Unit
                }
                Method::Insert | Method::Remove
                    if matches!(tree[*base].ty, Type::Set(_) | Type::Map(..)) =>
                {
                    let key = &values[args[0]];
                    let map = matches!(tree[*base].ty, Type::Map(..));
                    let slot = lookup(seq, key, map);
                    if *method == Method::Remove {
                        let removed = slot.map(|i| seq.remove(i));
                        if map {
                            Value::option(removed.map(|row| Box::new(row.seq()[1].clone())))
                        } else {
                            Value::Bool(removed.is_some())
                        }
                    } else if map {
                        let entry = Value::Seq(copy(args));
                        if let Some(i) = slot {
                            seq[i] = entry
                        } else {
                            seq.push(entry)
                        }
                        Value::Unit
                    } else {
                        if slot.is_none() {
                            seq.push(key.clone())
                        }
                        Value::Bool(slot.is_none())
                    }
                }
                Method::Insert => {
                    let index = position(values[args[0]].int(), seq.len() + 1)?;
                    seq.insert(index, element(1)?);
                    Value::Unit
                }
                Method::Pop => Value::option(seq.pop().map(Box::new)),
                Method::Clear => {
                    seq.clear();
                    Value::Unit
                }
                Method::Remove => seq.remove(position(values[args[0]].int(), seq.len())?),
                _ => unreachable!("checked mutation"),
            };
            check_root(tree, *base, locals)?;
            output
        }
        Expr::Method(method, base, args) => {
            let target = &values[*base];
            let arg = |n: usize| &values[args[n]];
            match method {
                Method::ByteLen if matches!(target, Value::Text(_)) => {
                    Value::Int(target.text().len() as i64)
                }
                Method::Len | Method::ByteLen => Value::Int(target.seq().len() as i64),
                Method::Empty => Value::Bool(match target {
                    Value::Text(s) => s.is_empty(),
                    _ => target.seq().is_empty(),
                }),
                Method::ScalarCount => Value::Int(target.text().chars().count() as i64),
                Method::Scalars => Value::Seq(target.clone().snapshot().collect()),
                Method::Bytes => Value::Seq(
                    target
                        .text()
                        .bytes()
                        .map(|b| Value::Int(b.into()))
                        .collect(),
                ),
                Method::AsBytes => {
                    for b in target.seq() {
                        b.checked_byte()?;
                    }
                    target.clone()
                }
                Method::Slice => target.slice(arg(0).int(), arg(1).int())?,
                Method::Words => Value::Seq(
                    target
                        .text()
                        .split_whitespace()
                        .map(|s| Value::Text(s.into()))
                        .collect(),
                ),
                Method::Contains | Method::ContainsKey => Value::Bool(
                    lookup(target.seq(), arg(0), *method == Method::ContainsKey).is_some(),
                ),
                Method::Get if matches!(tree[*base].ty, Type::Map(..)) => {
                    let seq = target.seq();
                    Value::option(
                        lookup(seq, arg(0), true).map(|i| Box::new(seq[i].seq()[1].clone())),
                    )
                }
                Method::Get => {
                    let seq = target.seq();
                    Value::option(
                        position(arg(0).int(), seq.len())
                            .ok()
                            .map(|i| Box::new(seq[i].clone())),
                    )
                }
                Method::IsSome => Value::Bool(target.optional().is_some()),
                Method::IsNone => Value::Bool(target.optional().is_none()),
                Method::UnwrapOr => target.optional().unwrap_or_else(|| arg(0)).clone(),
                _ => unreachable!("checked method"),
            }
        }
        _ => unreachable!("data expression"),
    };
    result.depth(96)?;
    Ok(result)
}

fn lookup(items: &[Value], key: &Value, map: bool) -> Option<usize> {
    items
        .iter()
        .position(|v| if map { &v.seq()[0] == key } else { v == key })
}

fn input(op: Builtin, args: &[usize], values: &[Value], arguments: &[std::ffi::OsString]) -> Value {
    use crate::input;
    use Builtin::*;
    let arg = || &values[args[0]];
    let result = match op {
        Args => {
            return Value::Seq(
                arguments
                    .iter()
                    .map(|s| Value::Text(s.to_string_lossy().into_owned()))
                    .collect(),
            )
        }
        ReadText => input::read_text(arg().text()).map(Value::Text),
        WriteText => input::write_text(arg().text(), values[args[1]].text()).map(Value::Bool),
        Join => return Value::Text(input::join(arg().text(), values[args[1]].text())),
        Exists => return Value::Bool(std::path::Path::new(arg().text()).exists()),
        Env => return Value::option(input::env(arg().text()).map(|s| Box::new(Value::Text(s)))),
        Time => return Value::Int(input::time()),
        Random => return Value::Int(input::random(arg().int())),
        Sorted => {
            let mut items = arg().seq().to_vec();
            items.sort_by_key(Value::int);
            return Value::Seq(items);
        }
        Search => {
            return Value::Int(
                arg()
                    .seq()
                    .iter()
                    .position(|v| v == &values[args[1]])
                    .map_or(-1, |i| i as i64),
            )
        }
        Numeric(_) | Assert | Abs => unreachable!("trapping primitives"),
        ReadLine | ReadInt | ReadBool => input::read_line().and_then(|line| {
            line.map(|s| match op {
                ReadInt => input::parse_int(&s).map(Value::Int),
                ReadBool => input::parse_bool(&s).map(Value::Bool),
                _ => Ok(Value::Text(s)),
            })
            .transpose()
            .map(|v| Value::option(v.map(Box::new)))
        }),
        ParseInt => input::parse_int(arg().text()).map(Value::Int),
        ParseBool => input::parse_bool(arg().text()).map(Value::Bool),
        Decode => {
            input::decode(arg().seq().iter().map(|b| b.int() as u8).collect()).map(Value::Text)
        }
    };
    match result {
        Ok(v) => Value::Tagged(Tag::Ok, Some(Box::new(v))),
        Err(s) => Value::Tagged(Tag::Err, Some(Box::new(Value::Text(s)))),
    }
}
