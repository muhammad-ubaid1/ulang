//! Native layouts and expression emission for checked data nodes.
use crate::{
    ast::{Builtin, Expr, Method, Record, Tag, Type},
    ir::TypedNode,
};
use std::fmt::Write;

pub fn rust_type(ty: &Type) -> String {
    match ty {
        Type::Number(t) => t.rust().into(),
        Type::Int => "i64".into(),
        Type::Bool => "bool".into(),
        Type::Unit => "()".into(),
        Type::Text => "String".into(),
        Type::Bytes => "Vec<i64>".into(),
        Type::Range => "std::ops::Range<i64>".into(),
        Type::List(t) | Type::Array(t, _) => format!("Vec<{}>", rust_type(t)),
        Type::Tuple(types) => format!(
            "Box<({})>",
            types.iter().map(rust_type).collect::<Vec<_>>().join(",")
        ),
        Type::Optional(t) => format!("Option<{}>", rust_type(t)),
        Type::Record(i, types) => format!("Box<Record{i}{}>", type_args(types)),
        Type::Outcome(t, e) => format!("Result<{},{}>", rust_type(t), rust_type(e)),
        Type::Param(i) => format!("T{i}"),
        Type::Map(k, v) => format!("Vec<Box<({},{})>>", rust_type(k), rust_type(v)),
        Type::Set(t) => format!("Vec<{}>", rust_type(t)),
    }
}

pub fn type_args(types: &[Type]) -> String {
    if types.is_empty() {
        return String::new();
    }
    format!(
        "<{}>",
        types.iter().map(rust_type).collect::<Vec<_>>().join(",")
    )
}
pub fn parameters(n: usize) -> String {
    if n == 0 {
        return String::new();
    }
    format!(
        "<{}>",
        (0..n)
            .map(|i| format!("T{i}:Clone+PartialEq+Depth"))
            .collect::<Vec<_>>()
            .join(",")
    )
}
pub fn variant(tag: Tag) -> String {
    match tag {
        Tag::Variant(id, slot) => format!("Record{id}::V{slot}"),
        _ => format!("{tag:?}"),
    }
}
pub fn layouts(rust: &mut String, records: &[Record]) {
    for (i, record) in records.iter().enumerate() {
        if record.is_enum {
            writeln!(rust, "#[derive(Clone,PartialEq)] enum Record{i} {{").unwrap();
            for (slot, f) in record.fields.iter().enumerate() {
                let payload = if f.ty == Type::Unit {
                    String::new()
                } else {
                    format!("({})", rust_type(&f.ty))
                };
                writeln!(rust, "V{slot}{payload},").unwrap();
            }
            writeln!(
                rust,
                "}} impl Depth for Record{i} {{fn fits(&self,n:usize)->bool{{n>0 && match self {{"
            )
            .unwrap();
            for (slot, f) in record.fields.iter().enumerate() {
                let arm = if f.ty == Type::Unit {
                    "=>true"
                } else {
                    "(v)=>v.fits(n-1)"
                };
                writeln!(rust, "Self::V{slot}{arm},").unwrap();
            }
            rust.push_str("} } }\n");
            continue;
        }
        let params = parameters(record.arity);
        let types = (0..record.arity).map(Type::Param).collect::<Vec<_>>();
        writeln!(
            rust,
            "#[derive(Clone,PartialEq)] struct Record{i}{params} {{"
        )
        .unwrap();
        if !types.is_empty() {
            let tuple = types.iter().map(rust_type).collect::<Vec<_>>().join(",");
            writeln!(rust, "marker:std::marker::PhantomData<({tuple},)>,").unwrap();
        }
        for (slot, field) in record.fields.iter().enumerate() {
            writeln!(rust, "m{slot}: {},", rust_type(&field.ty)).unwrap();
        }
        writeln!(
            rust,
            "}} impl{params} Depth for Record{i}{} {{ fn fits(&self,n:usize)->bool {{ n>0",
            type_args(&types)
        )
        .unwrap();
        for slot in 0..record.fields.len() {
            writeln!(rust, "&& self.m{slot}.fits(n-1)").unwrap();
        }
        rust.push_str("} }\n");
    }
    for arity in 2..=12 {
        let names = (0..arity).map(|i| format!("T{i}")).collect::<Vec<_>>();
        let params = names
            .iter()
            .map(|t| format!("{t}:Depth"))
            .collect::<Vec<_>>()
            .join(",");
        writeln!(
            rust,
            "impl<{params}> Depth for ({}) {{ fn fits(&self,n:usize)->bool {{ n>0",
            names.join(",")
        )
        .unwrap();
        for field in 0..arity {
            writeln!(rust, "&& self.{field}.fits(n-1)").unwrap();
        }
        rust.push_str("} }\n");
    }
}

fn field(ty: &Type, slot: usize) -> String {
    if matches!(ty, Type::Record(..)) {
        format!("m{slot}")
    } else {
        slot.to_string()
    }
}

/// Reuse the already evaluated indices when borrowing a destination for writing.
fn place(tree: &[TypedNode], id: usize, loc: &str) -> (String, usize) {
    match &tree[id].expr {
        Expr::Read(name) => (format!("&mut local{}", name.0), name.0),
        Expr::Field(base, f) => {
            let (parent, root) = place(tree, *base, loc);
            (
                format!("&mut (*{parent}).{}", field(&tree[*base].ty, f.slot)),
                root,
            )
        }
        Expr::Index(base, index) => {
            let (parent, root) = place(tree, *base, loc);
            (format!("write_at({parent},v{index},{loc})"), root)
        }
        _ => unreachable!("checked place"),
    }
}

fn mutation(
    tree: &[TypedNode],
    target: usize,
    method: Option<Method>,
    args: &[usize],
    loc: &str,
) -> String {
    let (dest, root) = place(tree, target, loc);
    let is_byte = if method.is_some() {
        tree[target].ty == Type::Bytes
    } else {
        matches!(tree[target].expr,Expr::Index(base,_) if tree[base].ty==Type::Bytes)
    };
    let value = |i: usize| {
        let arg = args[i];
        if is_byte {
            format!("byte(v{arg},{loc})")
        } else {
            format!("v{arg}.clone()")
        }
    };
    let action = match method {
        None => format!("*dst = {}", value(0)),
        Some(Method::Push) => format!("dst.push({})", value(0)),
        Some(Method::Insert) if matches!(tree[target].ty, Type::Map(..)) => {
            format!("map_insert(dst,{},{})", value(0), value(1))
        }
        Some(Method::Insert) if matches!(tree[target].ty, Type::Set(_)) => {
            format!("set_insert(dst,{})", value(0))
        }
        Some(Method::Remove) if matches!(tree[target].ty, Type::Map(..)) => {
            format!("map_remove(dst,&v{})", args[0])
        }
        Some(Method::Remove) if matches!(tree[target].ty, Type::Set(_)) => {
            format!("set_remove(dst,&v{})", args[0])
        }
        Some(Method::Insert) => format!(
            "dst.insert(position(v{},dst.len()+1,{loc}),{})",
            args[0],
            value(1)
        ),
        Some(Method::Pop) => "dst.pop()".into(),
        Some(Method::Clear) => "dst.clear()".into(),
        Some(Method::Remove) => format!("dst.remove(position(v{},dst.len(),{loc}))", args[0]),
        _ => unreachable!("checked mutator"),
    };
    format!("{{ let dst = {dest}; let result = {action}; limit(&local{root},{loc}); result }}")
}

pub fn emit(tree: &[TypedNode], i: usize, line: usize, col: usize) -> String {
    let node = &tree[i];
    let loc = format!("{line},{col}");
    let args = |items: &[usize]| {
        items
            .iter()
            .map(|a| format!("v{a}.clone()"))
            .collect::<Vec<_>>()
            .join(",")
    };
    match &node.expr {
        Expr::Text(text) => format!("String::from({text:?})"),
        Expr::Bytes(bytes) => format!("vec!{bytes:?}"),
        Expr::List(items) => {
            let v = format!("vec![{}]", args(items));
            if node.ty == Type::Bytes {
                format!("bytes({v},{loc})")
            } else {
                v
            }
        }
        Expr::Tuple(items) => format!("Box::new(({}))", args(items)),
        Expr::Construct(tag, payload) => {
            let name = variant(*tag);
            let expr = payload.map_or(name.clone(), |v| format!("{name}(v{v}.clone())"));
            if matches!(tag, Tag::Variant(..)) {
                format!("Box::new({expr})")
            } else {
                expr
            }
        }
        Expr::Empty(_) => "Vec::new()".into(),
        Expr::Try(base) => format!("v{base}?"),
        Expr::Builtin(op, args) => match op {
            Builtin::Numeric(op) => numeric(*op, args, tree, &loc),
            Builtin::Args => {
                "std::env::args_os().skip(1).map(|s|s.to_string_lossy().into_owned()).collect()"
                    .into()
            }
            Builtin::ReadText => format!("input::read_text(&v{})", args[0]),
            Builtin::WriteText => format!("input::write_text(&v{},&v{})", args[0], args[1]),
            Builtin::Join => format!("input::join(&v{},&v{})", args[0], args[1]),
            Builtin::Exists => format!("std::path::Path::new(&v{}).exists()", args[0]),
            Builtin::Env => format!("input::env(&v{})", args[0]),
            Builtin::Time => "input::time()".into(),
            Builtin::Random => format!("input::random(v{})", args[0]),
            Builtin::Abs => format!("checked(v{}.checked_abs(),{loc})", args[0]),
            Builtin::Assert => {
                format!("if !v{} {{trap({loc},\"R007 assertion failed\")}}", args[0])
            }
            Builtin::Sorted => format!("{{let mut data=v{};data.sort();data}}", args[0]),
            Builtin::Search => format!(
                "v{}.iter().position(|v|*v==v{}).map_or(-1,|i|i as i64)",
                args[0], args[1]
            ),
            Builtin::ReadLine => "input::read_line()".into(),
            Builtin::ReadInt => {
                "input::read_line().and_then(|s|s.as_deref().map(input::parse_int).transpose())"
                    .into()
            }
            Builtin::ReadBool => {
                "input::read_line().and_then(|s|s.as_deref().map(input::parse_bool).transpose())"
                    .into()
            }
            Builtin::ParseInt => format!("input::parse_int(&v{})", args[0]),
            Builtin::ParseBool => format!("input::parse_bool(&v{})", args[0]),
            Builtin::Decode => format!(
                "input::decode(v{}.iter().map(|b|*b as u8).collect())",
                args[0]
            ),
        },
        Expr::Record(Type::Record(id, types), fields) => {
            let marker = if types.is_empty() {
                ""
            } else {
                "marker:std::marker::PhantomData,"
            };
            let entries = fields
                .iter()
                .map(|(field, v)| format!("m{}:v{v}.clone()", field.slot))
                .collect::<Vec<_>>()
                .join(",");
            format!("Box::new(Record{id}{{{marker}{entries}}})")
        }
        Expr::Field(base, f) => format!("v{base}.{}.clone()", field(&tree[*base].ty, f.slot)),
        Expr::Index(base, index) if tree[*index].ty == Type::Range => {
            format!("slice(&v{base},v{index}.clone(),{loc})")
        }
        Expr::Index(base, index) => format!("read_at(&v{base},v{index},{loc})"),
        Expr::Store(lhs, rhs) => mutation(tree, *lhs, None, &[*rhs], &loc),
        Expr::Method(m, base, params) if m.mutates() => {
            mutation(tree, *base, Some(*m), params, &loc)
        }
        Expr::Method(m, base, params) => match m {
            Method::Len | Method::ByteLen => format!("v{base}.len() as i64"),
            Method::Empty => format!("v{base}.is_empty()"),
            Method::Words => format!("v{base}.split_whitespace().map(String::from).collect()"),
            Method::Contains => format!("v{base}.contains(&v{})", params[0]),
            Method::ContainsKey => format!("v{base}.iter().any(|p|p.0==v{})", params[0]),
            Method::Get if matches!(tree[*base].ty, Type::Map(..)) => format!(
                "v{base}.iter().find(|p|p.0==v{}).map(|p|p.1.clone())",
                params[0]
            ),
            Method::Get => format!("get_at(&v{base},v{})", params[0]),
            Method::Slice => format!("slice(&v{base},v{}..v{},{loc})", params[0], params[1]),
            Method::ScalarCount => format!("v{base}.chars().count() as i64"),
            Method::Scalars => format!("v{base}.chars().map(|c|c.to_string()).collect()"),
            Method::Bytes => format!("v{base}.bytes().map(i64::from).collect()"),
            Method::AsBytes => format!("bytes(v{base}.clone(),{loc})"),
            Method::IsSome => format!("v{base}.is_some()"),
            Method::IsNone => format!("v{base}.is_none()"),
            Method::UnwrapOr => format!("v{base}.clone().unwrap_or(v{}.clone())", params[0]),
            _ => unreachable!("checked method"),
        },
        _ => unreachable!("checked data expression"),
    }
}

fn numeric(op: crate::numeric::Op, args: &[usize], tree: &[TypedNode], loc: &str) -> String {
    use crate::numeric::{Number, Op};
    let a = args[0];
    let b = || args[1];
    match op {
        Op::Cast(target, recover) => {
            let t = target.rust();
            let expr = if target == Number::Float {
                format!("Some(v{a} as f64)")
            } else if tree[a].ty == Type::Number(Number::Float) {
                format!(
                    "if v{a}.is_finite(){{{t}::try_from(v{a}.trunc() as i128).ok()}}else{{None}}"
                )
            } else {
                format!("{t}::try_from(v{a}).ok()")
            };
            if recover {
                format!("({expr}).ok_or_else(||String::from(\"conversion out of range\"))")
            } else {
                format!("converted({expr},{loc})")
            }
        }
        Op::Sqrt => format!("v{a}.sqrt()"),
        Op::Not => format!("!v{a}"),
        Op::And => format!("v{a}&v{}", b()),
        Op::Or => format!("v{a}|v{}", b()),
        Op::Xor => format!("v{a}^v{}", b()),
        Op::WrapAdd => format!("v{a}.wrapping_add(v{})", b()),
        Op::WrapSub => format!("v{a}.wrapping_sub(v{})", b()),
        Op::WrapMul => format!("v{a}.wrapping_mul(v{})", b()),
        Op::Left | Op::Right => {
            let symbol = if op == Op::Left { "<<" } else { ">>" };
            format!(
                "v{a}{symbol}shift(v{},{}::BITS,{loc})",
                b(),
                rust_type(&tree[a].ty)
            )
        }
    }
}
