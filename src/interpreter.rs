use crate::{
    ast::{Action, Binary, Expr, Tag},
    ir::{Program, Statement, TypedNode, CALL_LIMIT},
    source::Source,
    span::Span,
};
use std::io::Write;

use crate::values::{self, Trap, Value};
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
    if let (Add, Value::Text(a), Value::Text(b)) = (op, &left, &right) {
        return Ok(Value::Text(format!("{a}{b}")));
    }
    if let (Value::Fixed(x, t), Value::Fixed(y, _)) = (&left, &right) {
        return crate::numeric::fixed(op, *t, *x, *y);
    }
    if let (Value::Float(x), Value::Float(y)) = (&left, &right) {
        return Ok(crate::numeric::float(op, *x, *y));
    }
    if op == Range {
        return Ok(Value::Range(left.int(), right.int()));
    }
    let (x, y) = (i128::from(left.int()), i128::from(right.int()));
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
        Eq | Ne | And | Or | Range => unreachable!(),
    }
}
fn trap_message(source: &Source, span: Span, trap: Trap) -> String {
    let reason = match trap {
        Trap::Conversion => "R008 conversion out of range",
        Trap::Shift => "R009 invalid shift count",
        Trap::Overflow => "R001 overflow",
        Trap::Zero => "R002 zero divisor",
        Trap::Assertion => "R007 assertion failed",
        Trap::Bounds => "R004 index out of bounds",
        Trap::Byte => "R005 byte out of range",
        Trap::Nesting => "R006 data nesting limit exceeded",
        Trap::Depth => "R003 call depth limit exceeded",
    };
    format!("{} {reason}", source.location(span.start))
}
type Execution<T> = Result<T, (i32, String)>;

fn host(err: std::io::Error) -> (i32, String) {
    (4, format!("cannot write stdout: {err}"))
}

enum Control {
    Next,
    Break,
    Continue,
    Return(Value),
}

struct Interpreter<'a, W> {
    program: &'a Program,
    source: &'a Source,
    output: W,
    args: &'a [std::ffi::OsString],
}
impl<W: Write> Interpreter<'_, W> {
    fn call(&mut self, id: usize, mut locals: Vec<Value>, depth: usize) -> Execution<Value> {
        let body = &self.program.functions[id].body;
        match self.block(body, &mut locals, depth)? {
            Control::Return(value) => Ok(value),
            Control::Next => Ok(Value::Unit),
            _ => unreachable!("loop controls cannot escape a function"),
        }
    }
    fn block(
        &mut self,
        body: &[Statement],
        locals: &mut Vec<Value>,
        depth: usize,
    ) -> Execution<Control> {
        for stmt in body {
            if let Action::While(body) = &stmt.action {
                loop {
                    match self.evaluate(&stmt.tree, locals, depth)? {
                        Ok(Value::Bool(true)) => (),
                        Ok(_) => break,
                        Err(v) => return Ok(Control::Return(v)),
                    }
                    match self.block(body, locals, depth)? {
                        Control::Next | Control::Continue => continue,
                        Control::Break => break,
                        flow @ Control::Return(_) => return Ok(flow),
                    }
                }
                continue;
            }
            let value = match self.evaluate(&stmt.tree, locals, depth)? {
                Ok(v) => v,
                Err(v) => return Ok(Control::Return(v)),
            };
            if let Action::For(name, _, body) = &stmt.action {
                if name.0 >= locals.len() {
                    locals.resize(name.0 + 1, Value::Unit);
                }
                for item in value.snapshot() {
                    locals[name.0] = item;
                    match self.block(body, locals, depth)? {
                        Control::Next | Control::Continue => continue,
                        Control::Break => break,
                        flow @ Control::Return(_) => return Ok(flow),
                    }
                }
                continue;
            }
            let nested = match &stmt.action {
                Action::Bind { name, .. } => {
                    // IDs in untaken branches may leave holes in the frame.
                    if name.0 >= locals.len() {
                        locals.resize(name.0 + 1, Value::Unit);
                    }
                    locals[name.0] = value;
                    continue;
                }
                Action::Assign(name) => {
                    locals[name.0] = value;
                    continue;
                }
                Action::Print => {
                    match value {
                        Value::Fixed(n, _) => writeln!(self.output, "{n}"),
                        Value::Float(f) => writeln!(self.output, "{f}"),
                        Value::Int(n) => writeln!(self.output, "{n}"),
                        Value::Bool(b) => writeln!(self.output, "{b}"),
                        Value::Text(text) => writeln!(self.output, "{text}"),
                        _ => unreachable!("checked print"),
                    }
                    .map_err(host)?;
                    continue;
                }
                Action::Call => continue,
                Action::Match(arms) => {
                    let (tag, payload) = value.parts();
                    let arm = arms
                        .iter()
                        .find(|a| a.tag.is_none() || a.tag == Some(tag))
                        .unwrap();
                    if let Some(id) = arm.binding {
                        if id.0 >= locals.len() {
                            locals.resize(id.0 + 1, Value::Unit);
                        }
                        locals[id.0] = payload.unwrap().clone();
                    }
                    &arm.body
                }
                Action::Block(body) => body,
                Action::If(yes, no) => {
                    if value == Value::Bool(true) {
                        yes
                    } else {
                        no
                    }
                }
                Action::Break => return Ok(Control::Break),
                Action::Continue => return Ok(Control::Continue),
                Action::Return => return Ok(Control::Return(value)),
                Action::While(_) | Action::For(..) => unreachable!("handled above"),
            };
            match self.block(nested, locals, depth)? {
                Control::Next => (),
                flow => return Ok(flow),
            }
        }
        Ok(Control::Next)
    }
    fn evaluate(
        &mut self,
        tree: &[TypedNode],
        locals: &mut [Value],
        depth: usize,
    ) -> Execution<Result<Value, Value>> {
        // An inner Err propagates a language value out of this call only.
        if tree.is_empty() {
            return Ok(Ok(Value::Unit));
        }
        let mut values = vec![Value::Unit; tree.len()];
        let mut i = 0;
        while i < tree.len() {
            let node = &tree[i];
            let result = match node.expr {
                Expr::Int(n) => Ok(Value::Int(n)),
                Expr::Fixed(n, t) => Ok(Value::Fixed(n, t)),
                Expr::Float(bits) => Ok(Value::Float(f64::from_bits(bits))),
                Expr::Bool(b) => Ok(Value::Bool(b)),
                Expr::Read(id) => Ok(locals[id.0].clone()),
                Expr::Neg(id) => crate::numeric::negate(&values[id]),
                Expr::Not(id) => Ok(Value::Bool(values[id] == Value::Bool(false))),
                Expr::Try(base) => {
                    let (tag, payload) = values[base].parts();
                    if matches!(tag, Tag::None | Tag::Err) {
                        return Ok(Err(values[base].clone()));
                    }
                    Ok(payload.unwrap().clone())
                }
                Expr::Call(id, ref args) | Expr::Apply(id, _, ref args) => {
                    if depth >= CALL_LIMIT {
                        Err(Trap::Depth)
                    } else {
                        let args = args.iter().map(|&a| values[a].clone()).collect();
                        Ok(self.call(id.0, args, depth + 1)?)
                    }
                }
                Expr::Bin(Binary::And | Binary::Or, _, b) => Ok(values[b].clone()),
                Expr::Bin(op, a, b) => binary(op, values[a].clone(), values[b].clone()),
                _ => values::evaluate(tree, i, &values, locals, self.args),
            };
            let value = result.map_err(|trap| (3, trap_message(self.source, node.span, trap)))?;
            values[i] = value.clone();
            // A skipped operator may itself be the left operand of another one.
            while let Some(end) = tree[i].shortcut {
                let skip = match tree[end].expr {
                    Expr::Bin(Binary::And, _, _) => value == Value::Bool(false),
                    Expr::Bin(Binary::Or, _, _) => value == Value::Bool(true),
                    _ => unreachable!("checked shortcut"),
                };
                if !skip {
                    break;
                }
                i = end;
                values[i] = value.clone();
            }
            i += 1;
        }
        Ok(Ok(values.pop().unwrap()))
    }
}

pub fn interpret(program: &Program, source: &Source, args: &[std::ffi::OsString]) -> Execution<()> {
    // Deep block nesting can multiply the host stack used by each ULang call.
    std::thread::scope(|scope| {
        let task = std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn_scoped(scope, || {
                let mut engine = Interpreter {
                    program,
                    args,
                    source,
                    output: std::io::stdout().lock(),
                };
                let result = engine.call(program.main, Vec::new(), 1);
                engine.output.flush().map_err(host)?;
                result.map(|_| ())
            })
            .map_err(|e| (4, format!("cannot start interpreter: {e}")))?;
        task.join()
            .map_err(|_| (4, "interpreter thread failed".to_string()))?
    })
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

pub fn fold(tree: &[TypedNode]) -> crate::diagnostic::Result<Expr<&'static str>> {
    let mut data = vec![Value::Unit; tree.len()];
    let mut i = 0;
    while i < tree.len() {
        let node = &tree[i];
        let v = match &node.expr {
            Expr::Int(n) => Ok(Value::Int(*n)),
            Expr::Fixed(n, t) => Ok(Value::Fixed(*n, *t)),
            Expr::Float(bits) => Ok(Value::Float(f64::from_bits(*bits))),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::Text(s) => Ok(Value::Text(s.clone())),
            Expr::Neg(a) => crate::numeric::negate(&data[*a]),
            Expr::Not(a) => Ok(Value::Bool(data[*a] == Value::Bool(false))),
            Expr::Bin(Binary::And | Binary::Or, _, b) => Ok(data[*b].clone()),
            Expr::Bin(op, a, b) => binary(*op, data[*a].clone(), data[*b].clone()),
            _ => unreachable!("pure constant"),
        }
        .map_err(|_| {
            crate::diagnostic::Error::at(node.span, "E222", "constant arithmetic failed")
        })?;
        if matches!(&v,Value::Text(s) if s.len()>4096) {
            return Err(crate::diagnostic::Error::at(
                node.span,
                "E222",
                "constant string exceeds 4096 bytes",
            ));
        }
        while let Some(end) = tree[i].shortcut {
            if matches!(
                (&tree[end].expr, &v),
                (Expr::Bin(Binary::And, ..), Value::Bool(false))
                    | (Expr::Bin(Binary::Or, ..), Value::Bool(true))
            ) {
                i = end
            } else {
                break;
            }
        }
        data[i] = v;
        i += 1;
    }
    Ok(match data.pop().unwrap() {
        Value::Int(n) => Expr::Int(n),
        Value::Fixed(n, t) => Expr::Fixed(n, t),
        Value::Float(f) => Expr::Float(f.to_bits()),
        Value::Bool(b) => Expr::Bool(b),
        Value::Text(s) => Expr::Text(s),
        _ => unreachable!("scalar constant"),
    })
}
