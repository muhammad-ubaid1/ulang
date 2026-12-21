use crate::{
    ast::{Action, Binary, Expr},
    ir::{Program, Type},
    source::Source,
    span::Position,
};
use std::fmt::Write;

pub fn emit(program: &Program, source: &Source) -> String {
    let mut rust = String::from(include_str!("runtime.rs"));
    // Only the escaped filename and parsed values cross the source boundary.
    writeln!(rust, "const FILE: &str = {:?};\nfn main() {{", source.name).unwrap();
    for statement in program {
        writeln!(rust, "    // ULang byte {}", statement.span.start).unwrap();
        match statement.action {
            Action::Let { name, .. } => writeln!(rust, "    let local{} = {{", name.0),
            Action::Print => writeln!(rust, "    {{"),
        }
        .unwrap();
        for (i, node) in statement.tree.iter().enumerate() {
            let Position { line, column } = source.position(node.span.start);
            let expr = match node.expr {
                Expr::Int(n) => format!("{n}i64"),
                Expr::Bool(b) => b.to_string(),
                Expr::Read(id) => format!("local{}", id.0),
                Expr::Neg(a) => format!("checked(v{a}.checked_neg(), {line}, {column})"),
                Expr::Bin(op, a, b) => binary(op, a, b, line, column),
            };
            let ty = match node.ty {
                Type::Int => "i64",
                Type::Bool => "bool",
            };
            writeln!(rust, "        let v{i}: {ty} = {expr};").unwrap();
        }
        let root = statement.tree.len() - 1;
        match statement.action {
            Action::Let { name, .. } => {
                writeln!(rust, "        v{root}\n    }}; // local{}", name.0)
            }
            Action::Print => writeln!(rust, "        print_value(v{root});\n    }}"),
        }
        .unwrap();
    }
    rust += "    flush();\n}\n";
    rust
}

fn binary(op: Binary, a: usize, b: usize, line: usize, column: usize) -> String {
    use Binary::*;
    let method = match op {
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
