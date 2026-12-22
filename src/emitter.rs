use crate::{
    ast::{Action, Binary, Expr, Method},
    ir::{Program, Statement, Type, TypedNode, CALL_LIMIT},
    source::Source,
    span::Position,
};
use std::fmt::Write;

use crate::emit_data::{self, rust_type};
pub fn emit(program: &Program, source: &Source) -> String {
    let mut rust = String::from(include_str!("runtime.rs"));
    rust.push_str("\nmod input {\n");
    rust.push_str(include_str!("input.rs"));
    rust.push_str("\n}\nmod replace {\n");
    rust.push_str(include_str!("replace.rs"));
    rust.push_str("\n}\n");
    writeln!(rust, "const FILE: &str = {:?};", source.name).unwrap();
    writeln!(rust, "const SOURCES:&[(usize,&str)]=&{:?};", source.units).unwrap();
    writeln!(rust, "const CALL_LIMIT: usize = {CALL_LIMIT};").unwrap();
    writeln!(rust, "fn main() {{ start(|| f{}(1)); }}", program.main).unwrap();
    emit_data::layouts(&mut rust, &program.records);
    for f in &program.functions {
        write!(
            rust,
            "fn f{}{}(depth: usize",
            f.name.0,
            emit_data::parameters(f.arity)
        )
        .unwrap();
        for p in &f.params {
            write!(rust, ", local{}: {}", p.name.0, rust_type(&p.ty)).unwrap();
        }
        writeln!(rust, ") -> {} {{", rust_type(&f.result)).unwrap();
        block(&mut rust, source, &f.body);
        rust.push_str("}\n");
    }
    rust
}
fn block(rust: &mut String, source: &Source, body: &[Statement]) {
    for stmt in body {
        writeln!(rust, "// ULang byte {}", stmt.span.start).unwrap();
        match &stmt.action {
            Action::Bind { name, mutable, .. } => {
                let modifier = if *mutable { "mut " } else { "" };
                write!(rust, "let {modifier}local{} = ", name.0).unwrap();
                expression(rust, source, &stmt.tree);
                rust.push_str(";\n");
            }
            Action::Assign(name) => {
                write!(rust, "local{} = ", name.0).unwrap();
                expression(rust, source, &stmt.tree);
                rust.push_str(";\n");
            }
            Action::Block(inner) => {
                rust.push_str("{\n");
                block(rust, source, inner);
                rust.push_str("}\n");
            }
            Action::If(yes, no) => {
                rust.push_str("if ");
                expression(rust, source, &stmt.tree);
                rust.push_str(" {\n");
                block(rust, source, yes);
                rust.push_str("} else {\n");
                block(rust, source, no);
                rust.push_str("}\n");
            }
            Action::Match(arms) => {
                rust.push_str("match ");
                if matches!(stmt.tree.last().unwrap().ty, Type::Record(..)) {
                    rust.push('*')
                }
                expression(rust, source, &stmt.tree);
                rust.push_str(" {\n");
                for arm in arms {
                    let pattern = arm.tag.map_or_else(|| "_".into(), emit_data::variant);
                    rust.push_str(&pattern);
                    if let Some(id) = arm.binding {
                        write!(rust, "(local{})", id.0).unwrap();
                    }
                    rust.push_str("=>{\n");
                    block(rust, source, &arm.body);
                    rust.push_str("},\n");
                }
                rust.push_str("}\n");
            }
            Action::For(name, _, inner) => {
                write!(rust, "for local{} in ", name.0).unwrap();
                expression(rust, source, &stmt.tree);
                if stmt.tree.last().unwrap().ty == Type::Text {
                    rust.push_str(".chars().map(|c|c.to_string())");
                }
                rust.push_str(" {\n");
                block(rust, source, inner);
                rust.push_str("}\n");
            }
            Action::While(inner) => {
                if matches!(stmt.tree.last().unwrap().expr, Expr::Bool(true)) {
                    rust.push_str("loop");
                } else {
                    rust.push_str("while ");
                    expression(rust, source, &stmt.tree);
                }
                rust.push_str(" {\n");
                block(rust, source, inner);
                rust.push_str("}\n");
            }
            Action::Print => {
                rust.push_str("print_value(");
                expression(rust, source, &stmt.tree);
                rust.push_str(");\n");
            }
            Action::Break => rust.push_str("break;\n"),
            Action::Continue => rust.push_str("continue;\n"),
            Action::Return | Action::Call => {
                if matches!(stmt.action, Action::Return) {
                    rust.push_str("return ");
                }
                if !stmt.tree.is_empty() {
                    expression(rust, source, &stmt.tree);
                }
                rust.push_str(";\n");
            }
        }
    }
}
// Each expression node has one consumer. Only borrow a direct local when
// its consumer cannot observe a later version of the collection. Mutators
// resolve the destination again via place() after evaluating arguments.
fn borrowed_receivers(tree: &[TypedNode]) -> Vec<bool> {
    let mut borrow = vec![false; tree.len()];
    for node in tree {
        let base = match &node.expr {
            Expr::Index(base, index)
                if matches!(tree[*index].expr, Expr::Int(_) | Expr::Read(_)) =>
            {
                *base
            }
            Expr::Method(method, base, _)
                if method.mutates()
                    || matches!(method, Method::Len | Method::ByteLen | Method::Empty) =>
            {
                *base
            }
            _ => continue,
        };
        if matches!(tree[base].expr, Expr::Read(_))
            && matches!(tree[base].ty, Type::List(_) | Type::Array(..) | Type::Bytes)
        {
            borrow[base] = true;
        }
    }
    borrow
}

fn expression(rust: &mut String, source: &Source, tree: &[TypedNode]) {
    rust.push_str("{\n");
    let borrowed = borrowed_receivers(tree);
    for (i, node) in tree.iter().enumerate() {
        if borrowed[i] {
            let Expr::Read(id) = node.expr else {
                unreachable!("only borrow locals")
            };
            writeln!(rust, "let v{i} = &local{};", id.0).unwrap();
            continue;
        }
        let Position { line, column } = source.position(node.span.start);
        // A logical operator closes the conditional RHS started at its left child.
        if let Expr::Bin(Binary::And | Binary::Or, _, b) = node.expr {
            writeln!(rust, "v{b} }};").unwrap();
        } else {
            let expr = match node.expr {
                Expr::Fixed(n, t) => format!("{n}{}", t.rust()),
                Expr::Float(n) => format!("f64::from_bits({n}u64)"),
                Expr::Neg(a) if node.ty == Type::Number(crate::numeric::Number::Float) => {
                    format!("-v{a}")
                }
                Expr::Bin(op, a, b) if node.ty == Type::Number(crate::numeric::Number::Float) => {
                    let symbol = match op {
                        Binary::Add => "+",
                        Binary::Sub => "-",
                        Binary::Mul => "*",
                        Binary::Div => "/",
                        Binary::Rem => "%",
                        _ => unreachable!("float arithmetic"),
                    };
                    format!("v{a}{symbol}v{b}")
                }
                Expr::Int(n) => format!("{n}i64"),
                Expr::Bool(b) => b.to_string(),
                Expr::Read(id) => format!("local{}.clone()", id.0),
                Expr::Neg(a) => format!("checked(v{a}.checked_neg(), {line}, {column})"),
                Expr::Not(a) => format!("!v{a}"),
                Expr::Bin(Binary::Add, a, b) if node.ty == Type::Text => {
                    format!("v{a}.clone() + &v{b}")
                }
                Expr::Bin(op, a, b) => binary(op, a, b, line, column),
                Expr::Call(id, ref args) | Expr::Apply(id, _, ref args) => {
                    // Argument trees have already emitted ordered temporaries.
                    let types = if let Expr::Apply(_, types, _) = &node.expr {
                        format!("::{}", emit_data::type_args(types))
                    } else {
                        String::new()
                    };
                    let mut call = format!("f{}{types}(enter(depth, {line}, {column})", id.0);
                    for arg in args {
                        write!(call, ", v{arg}.clone()").unwrap();
                    }
                    call.push(')');
                    call
                }
                _ => emit_data::emit(tree, i, line, column),
            };
            writeln!(rust, "let v{i}: {} = {expr};", rust_type(&node.ty)).unwrap();
            if matches!(
                node.ty,
                Type::Record(..)
                    | Type::Map(..)
                    | Type::Set(_)
                    | Type::Outcome(..)
                    | Type::List(_)
                    | Type::Tuple(_)
                    | Type::Array(_, _)
                    | Type::Optional(_)
            ) {
                writeln!(rust, "limit(&v{i},{line},{column});").unwrap();
            }
        }
        if let Some(end) = node.shortcut {
            let op = if matches!(tree[end].expr, Expr::Bin(Binary::And, _, _)) {
                "&&"
            } else {
                "||"
            };
            writeln!(rust, "let v{end}: bool = v{i} {op} {{").unwrap();
        }
    }
    write!(rust, "v{} }}", tree.len() - 1).unwrap();
}
fn binary(op: Binary, a: usize, b: usize, line: usize, column: usize) -> String {
    use Binary::*;
    let method = match op {
        And | Or => unreachable!("short-circuit block"),
        Range => return format!("v{a}..v{b}"),
        Add => "add",
        Sub => "sub",
        Mul => "mul",
        Div => "div",
        Rem => "rem",
        Eq => return format!("v{a} == v{b}"),
        Ne => return format!("v{a} != v{b}"),
        Lt => return format!("v{a} < v{b}"),
        Le => return format!("v{a} <= v{b}"),
        Gt => return format!("v{a} > v{b}"),
        Ge => return format!("v{a} >= v{b}"),
    };
    let rhs = if matches!(op, Div | Rem) {
        format!("divisor(v{b}, {line}, {column})")
    } else {
        format!("v{b}")
    };
    format!("checked(v{a}.checked_{method}({rhs}), {line}, {column})")
}

#[test]
fn hygienic_and_escaped() {
    let source = Source::new(
        "a\"b\\c\n.ulg".into(),
        "fn main(){let unsafe=12;print(unsafe+2)}".into(),
    );
    let rust = emit(&crate::front::check(&source.text).unwrap(), &source);
    assert!(rust.contains(r#"const FILE: &str = "a\"b\\c\n.ulg";"#));
    assert!(rust.contains("let local0 ="));
    assert!(!rust.contains("let unsafe"));
    assert!(rust.find("let v0: i64 = local0").unwrap() < rust.find("checked_add").unwrap());
}

#[test]
fn direct_list_access_does_not_copy_the_receiver() {
    let source = Source::new(
        "probe.ulg".into(),
        "fn main(){var xs=[1];xs.push(2);print(xs.len());print(xs[0])}".into(),
    );
    let rust = emit(&crate::front::check(&source.text).unwrap(), &source);
    assert!(
        !rust.contains("local0.clone()"),
        "a direct list access cloned xs"
    );
}

#[test]
fn effectful_index_keeps_the_receiver_snapshot() {
    let source = Source::new(
        "probe.ulg".into(),
        "fn main(){var xs=[10,20,2];print(xs[xs.pop().unwrap_or(0)])}".into(),
    );
    let rust = emit(&crate::front::check(&source.text).unwrap(), &source);
    assert!(rust.find("local0.clone()").unwrap() < rust.find("dst.pop()").unwrap());
}
