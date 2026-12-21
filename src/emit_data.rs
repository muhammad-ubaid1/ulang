//! Native layouts and expression emission for checked M3 nodes.
use crate::{
    ast::{Expr, Method, Record, Type},
    ir::TypedNode,
};
use std::fmt::Write;

pub fn rust_type(ty: &Type) -> String {
    match ty {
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
        Type::Record(i) => format!("Box<Record{i}>"),
    }
}

pub fn layouts(rust: &mut String, records: &[Record]) {
    for (i, record) in records.iter().enumerate() {
        writeln!(rust, "#[derive(Clone,PartialEq)] struct Record{i} {{").unwrap();
        for (slot, field) in record.fields.iter().enumerate() {
            writeln!(rust, "m{slot}: {},", rust_type(&field.ty)).unwrap();
        }
        writeln!(
            rust,
            "}}\nimpl Depth for Record{i} {{ fn fits(&self,n:usize)->bool {{ n>0"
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
    if matches!(ty, Type::Record(_)) {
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
        Expr::Record(id, fields) => {
            let entries = fields
                .iter()
                .map(|(field, v)| format!("m{}:v{v}.clone()", field.slot))
                .collect::<Vec<_>>()
                .join(",");
            format!("Box::new(Record{id}{{{entries}}})")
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
