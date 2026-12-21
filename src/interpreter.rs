use crate::{
    ast::{Action, Binary, Expr},
    ir::Program,
    source::Source,
    span::Span,
};
use std::io::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Value {
    Int(i64),
    Bool(bool),
}
impl Value {
    fn int(self) -> i128 {
        match self {
            Value::Int(n) => i128::from(n),
            Value::Bool(_) => unreachable!("type checked Int"),
        }
    }
}
#[derive(Debug, PartialEq, Eq)]
enum Trap {
    Overflow,
    Zero,
}
fn narrow(n: i128) -> Result<Value, Trap> {
    i64::try_from(n).map(Value::Int).map_err(|_| Trap::Overflow)
}
fn binary(op: Binary, left: Value, right: Value) -> Result<Value, Trap> {
    use Binary::*;
    if op == Eq {
        return Ok(Value::Bool(left == right));
    }
    if op == Ne {
        return Ok(Value::Bool(left != right));
    }
    let (x, y) = (left.int(), right.int());
    // Every arithmetic result on two i64 inputs fits i128, including MIN / -1.
    match op {
        Add => narrow(x + y),
        Sub => narrow(x - y),
        Mul => narrow(x * y),
        Div | Rem if y == 0 => Err(Trap::Zero),
        Rem if x == i128::from(i64::MIN) && y == -1 => Err(Trap::Overflow),
        Div => narrow(x / y),
        Rem => narrow(x % y),
        Lt => Ok(Value::Bool(x < y)),
        Le => Ok(Value::Bool(x <= y)),
        Gt => Ok(Value::Bool(x > y)),
        Ge => Ok(Value::Bool(x >= y)),
        Eq | Ne => unreachable!(),
    }
}
fn trap_message(source: &Source, span: Span, trap: Trap) -> String {
    let reason = match trap {
        Trap::Overflow => "R001 overflow",
        Trap::Zero => "R002 zero divisor",
    };
    format!("{} {reason}", source.location(span.start))
}
pub fn interpret(
    program: &Program,
    source: &Source,
    mut output: impl Write,
) -> Result<(), (i32, String)> {
    let mut locals: Vec<Value> = vec![];
    let mut values: Vec<Value> = vec![];
    let host = |err: std::io::Error| (4, format!("cannot write stdout: {err}"));
    for statement in program {
        values.clear();
        for node in &statement.tree {
            let value = match node.expr {
                Expr::Int(n) => Ok(Value::Int(n)),
                Expr::Bool(b) => Ok(Value::Bool(b)),
                Expr::Read(id) => Ok(locals[id.0]),
                Expr::Neg(id) => narrow(-values[id].int()),
                Expr::Bin(op, a, b) => binary(op, values[a], values[b]),
            };
            match value {
                Ok(v) => values.push(v),
                Err(trap) => {
                    output.flush().map_err(host)?;
                    return Err((3, trap_message(source, node.span, trap)));
                }
            }
        }
        let result = values.pop().expect("checked expression");
        match statement.action {
            Action::Let { .. } => locals.push(result),
            Action::Print => match result {
                Value::Int(n) => writeln!(output, "{n}"),
                Value::Bool(b) => writeln!(output, "{b}"),
            }
            .map_err(host)?,
        }
    }
    output.flush().map_err(host)
}

#[test]
fn widened_arithmetic() {
    use Value::Int;
    assert_eq!(
        binary(Binary::Rem, Int(i64::MIN), Int(-1)),
        Err(Trap::Overflow)
    );
    assert_eq!(binary(Binary::Div, Int(-7), Int(3)), Ok(Int(-2)));
    assert_eq!(
        binary(Binary::Mul, Int(i64::MIN), Int(i64::MIN)),
        Err(Trap::Overflow)
    );
    assert_eq!(binary(Binary::Div, Int(0), Int(0)), Err(Trap::Zero));
}
