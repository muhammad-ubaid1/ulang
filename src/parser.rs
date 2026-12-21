use crate::{
    ast::{Action, Binary, Block, Expr, Function, Id, Node, Parameter, Program, Statement, Type},
    diagnostic::{Error, Result},
    span::Span,
    token::{Kind, Token},
};

pub fn parse(tokens: Vec<Token<'_>>) -> Result<Program<&str>> {
    Parser {
        tokens,
        cursor: 0,
        tree: vec![],
    }
    .program()
}
struct Parser<'s> {
    tokens: Vec<Token<'s>>,
    cursor: usize,
    tree: Vec<Node<&'s str>>,
}
impl<'s> Parser<'s> {
    fn peek(&self) -> Token<'s> {
        self.tokens[self.cursor]
    }
    fn take(&mut self, kind: Kind) -> bool {
        if self.peek().kind != kind {
            return false;
        }
        self.cursor += 1;
        true
    }
    fn expect(&mut self, kind: Kind, description: &str) -> Result<()> {
        if self.take(kind) {
            Ok(())
        } else {
            Err(self.error("E101", format!("expected {description}")))
        }
    }
    fn error(&self, code: &'static str, message: impl Into<String>) -> Error {
        Error::at(self.peek().span, code, message)
    }
    fn lines(&mut self) {
        while self.take(Kind::Newline) {}
    }
    fn word(&mut self, word: &str) -> bool {
        if self.peek().text == word {
            self.cursor += 1;
            true
        } else {
            false
        }
    }
    fn name(&mut self) -> Result<Token<'s>> {
        let token = self.peek();
        if !self.take(Kind::Ident) {
            return Err(self.error("E106", "expected a non-reserved identifier"));
        }
        Ok(token)
    }
    fn ty(&mut self, unit: bool) -> Result<Type> {
        if self.word("Int") {
            Ok(Type::Int)
        } else if self.word("Bool") {
            Ok(Type::Bool)
        } else if unit && self.word("Unit") {
            Ok(Type::Unit)
        } else {
            Err(self.error(
                "E101",
                if unit {
                    "expected Int, Bool or Unit"
                } else {
                    "expected Int or Bool"
                },
            ))
        }
    }
    fn program(mut self) -> Result<Program<&'s str>> {
        let mut functions = Vec::new();
        let mut main = None;
        self.lines();
        while self.peek().kind != Kind::Eof {
            let start = self.peek().span;
            self.expect(Kind::Fn, "function declaration")?;
            self.lines();
            let name = self.name()?;
            self.lines();
            self.expect(Kind::Open, "(")?;
            self.lines();
            let mut params = vec![];
            if !self.take(Kind::Close) {
                loop {
                    let param = self.name()?;
                    self.lines();
                    self.expect(Kind::Colon, ": before parameter type")?;
                    self.lines();
                    params.push(Parameter {
                        name: param.text,
                        span: param.span,
                        ty: self.ty(false)?,
                    });
                    self.lines();
                    if self.take(Kind::Close) {
                        break;
                    }
                    self.expect(Kind::Comma, ", or )")?;
                    self.lines();
                }
            }
            self.lines();
            let result = if self.take(Kind::Arrow) {
                self.lines();
                self.ty(true)?
            } else {
                Type::Unit
            };
            if name.text == "main" {
                if main.replace(functions.len()).is_some() {
                    return Err(Error::at(start, "E109", "duplicate function main"));
                }
                if !params.is_empty() || result != Type::Unit {
                    return Err(Error::at(
                        name.span,
                        "E101",
                        "main takes no parameters and must return Unit",
                    ));
                }
            }
            let body = self.block(0)?;
            functions.push(Function {
                name: name.text,
                span: name.span,
                params,
                result,
                body,
            });
            self.lines();
        }
        let main = main.ok_or_else(|| {
            Error::at(
                functions.first().map_or(self.peek().span, |f| f.span),
                "E101",
                "expected entry point fn main()",
            )
        })?;
        Ok(Program { functions, main })
    }
    fn block(&mut self, depth: u8) -> Result<Block<&'s str>> {
        self.lines();
        if depth >= 32 {
            return Err(self.error("E102", "block nesting limit reached"));
        }
        self.expect(Kind::LeftBrace, "{")?;
        let mut body = vec![];
        self.lines();
        while !self.take(Kind::RightBrace) {
            body.push(self.statement(depth + 1)?);
            if !self.take(Kind::Semicolon)
                && !matches!(
                    self.peek().kind,
                    Kind::Newline | Kind::RightBrace | Kind::Eof
                )
            {
                return Err(self.error("E108", "separate statements with a newline or ';'"));
            }
            self.lines();
        }
        Ok(body)
    }
    fn expression(&mut self, inside: bool) -> Result<Vec<Node<&'s str>>> {
        self.expr(0, 0, inside)?;
        Ok(std::mem::take(&mut self.tree))
    }
    fn statement(&mut self, depth: u8) -> Result<Statement<&'s str>> {
        let first = self.peek();
        let mut tree = vec![];
        let action = if self.take(Kind::Let) || self.word("var") {
            let token = self.name()?;
            self.expect(Kind::Assign, "= and an initializer")?;
            tree = self.expression(false)?;
            Action::Bind {
                name: token.text,
                span: token.span,
                mutable: first.text == "var",
            }
        } else if self.take(Kind::Print) {
            self.expect(Kind::Open, "(")?;
            tree = self.expression(true)?;
            self.expect(Kind::Close, ") after one print argument")?;
            Action::Print
        } else if self.word("return") {
            if !matches!(
                self.peek().kind,
                Kind::Newline | Kind::Semicolon | Kind::RightBrace | Kind::Eof
            ) {
                tree = self.expression(false)?;
            }
            Action::Return
        } else if self.word("break") {
            Action::Break
        } else if self.word("continue") {
            Action::Continue
        } else if self.word("if") {
            tree = self.expression(false)?;
            let yes = self.block(depth)?;
            let after = self.cursor;
            self.lines();
            let no = if self.word("else") {
                self.lines();
                if self.peek().text == "if" {
                    vec![self.statement(depth + 1)?]
                } else {
                    self.block(depth)?
                }
            } else {
                self.cursor = after;
                vec![]
            };
            Action::If(yes, no)
        } else if self.word("while") {
            tree = self.expression(false)?;
            Action::While(self.block(depth)?)
        } else if first.kind == Kind::LeftBrace {
            Action::Block(self.block(depth)?)
        } else if self.take(Kind::Ident) {
            if self.take(Kind::Assign) {
                tree = self.expression(false)?;
                Action::Assign(first.text)
            } else {
                self.expect(Kind::Open, "assignment or function call")?;
                self.call(first, 0)?;
                tree = std::mem::take(&mut self.tree);
                Action::Call
            }
        } else {
            return Err(self.error("E107", "expected statement or closing brace"));
        };
        let span = Span::new(first.span.start, self.tokens[self.cursor - 1].span.end);
        Ok(Statement { action, tree, span })
    }
    fn call(&mut self, name: Token<'s>, depth: u8) -> Result<Id> {
        let mut args = vec![];
        self.lines();
        if !self.take(Kind::Close) {
            loop {
                args.push(self.expr(0, depth + 1, true)?);
                if self.take(Kind::Close) {
                    break;
                }
                self.expect(Kind::Comma, ", or ) after argument")?;
            }
        }
        Ok(self.push(Expr::Call(name.text, args), name.span))
    }
    fn push(&mut self, expr: Expr<&'s str>, span: Span) -> Id {
        let id = self.tree.len();
        self.tree.push(Node { expr, span });
        id
    }
    fn expr(&mut self, min: u8, depth: u8, inside: bool) -> Result<Id> {
        self.lines();
        if depth >= 96 {
            return Err(self.error("E102", "expression nesting limit reached"));
        }
        let token = self.peek();
        let mut left = match token.kind {
            Kind::Open => {
                self.cursor += 1;
                let value = self.expr(0, depth + 1, true)?;
                self.expect(Kind::Close, ")")?;
                value
            }
            Kind::Operator if token.text == "-" => {
                self.cursor += 1;
                self.lines();
                let next = self.peek();
                if next.kind == Kind::Integer && magnitude(next) == Some(i64::MIN.unsigned_abs()) {
                    self.cursor += 1;
                    self.push(
                        Expr::Int(i64::MIN),
                        Span::new(token.span.start, next.span.end),
                    )
                } else {
                    let child = self.expr(6, depth + 1, inside)?;
                    self.push(Expr::Neg(child), token.span)
                }
            }
            Kind::Operator if token.text == "!" => {
                self.cursor += 1;
                let child = self.expr(6, depth + 1, inside)?;
                self.push(Expr::Not(child), token.span)
            }
            Kind::Integer => {
                let value = magnitude(token)
                    .and_then(|v| i64::try_from(v).ok())
                    .ok_or_else(|| self.error("E103", "integer outside signed 64-bit range"))?;
                self.cursor += 1;
                self.push(Expr::Int(value), token.span)
            }
            Kind::True | Kind::False => {
                self.cursor += 1;
                self.push(Expr::Bool(token.kind == Kind::True), token.span)
            }
            Kind::Ident => {
                self.cursor += 1;
                if inside {
                    self.lines();
                }
                if self.take(Kind::Open) {
                    self.call(token, depth)?
                } else {
                    self.push(Expr::Read(token.text), token.span)
                }
            }
            _ => {
                return Err(self.error("E104", "expected an integer, boolean, variable, '-' or '('"))
            }
        };
        let mut compared = false;
        loop {
            if inside {
                self.lines();
            }
            let token = self.peek();
            let Some(op) = binary(token.text) else {
                break;
            };
            let power = op.precedence();
            if power < min {
                break;
            }
            if power == 3 && compared {
                return Err(self.error("E105", "chained comparison: parenthesize each comparison"));
            }
            self.cursor += 1;
            let right = self.expr(power + 1, depth + 1, inside)?;
            left = self.push(Expr::Bin(op, left, right), token.span);
            compared = power == 3;
        }
        Ok(left)
    }
}
fn magnitude(token: Token<'_>) -> Option<u64> {
    token.text.replace('_', "").parse().ok()
}
fn binary(text: &str) -> Option<Binary> {
    use Binary::*;
    Some(match text {
        "&&" => And,
        "||" => Or,
        "+" => Add,
        "-" => Sub,
        "*" => Mul,
        "/" => Div,
        "%" => Rem,
        "==" => Eq,
        "!=" => Ne,
        "<" => Lt,
        "<=" => Le,
        ">" => Gt,
        ">=" => Ge,
        _ => return None,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;
    #[test]
    fn precedence() {
        let ast = parse(lex("fn main(){print(2+3*4)}").unwrap()).unwrap();
        assert_eq!(
            ast.functions[0].body[0].tree[3].expr,
            Expr::Bin(Binary::Mul, 1, 2)
        );
        assert_eq!(
            ast.functions[0].body[0].tree[4].expr,
            Expr::Bin(Binary::Add, 0, 3)
        );
    }
    #[test]
    fn left_associative_tree_and_spans() {
        let ast = parse(lex("fn main(){let x=-8-3-2}").unwrap()).unwrap();
        let tree = &ast.functions[0].body[0].tree;
        assert_eq!(tree[1].expr, Expr::Neg(0));
        assert_eq!(tree[3].expr, Expr::Bin(Binary::Sub, 1, 2));
        assert_eq!(tree[5].expr, Expr::Bin(Binary::Sub, 3, 4));
        assert_eq!(tree[5].span, Span::new(20, 21));
    }
    #[test]
    fn nesting_limit() {
        let data = format!("fn main(){{print({}1)}}", "-".repeat(200));
        assert_eq!(parse(lex(&data).unwrap()).unwrap_err().code, "E102");
    }
    #[test]
    fn truncated_input() {
        let input = "fn main() { let a = 1 + 2; print(a) }";
        for i in 0..input.len() {
            assert!(parse(lex(&input[..i]).unwrap()).is_err());
        }
    }
}

#[test]
fn nested_calls_and_boolean_binding() {
    let tokens = crate::lexer::lex("fn main(){print(!a(1,b()) || true && x<2)}").unwrap();
    let program = parse(tokens).unwrap();
    let nodes = &program.functions[0].body[0].tree;
    assert_eq!(nodes[2].expr, Expr::Call("a", vec![0, 1]));
    assert_eq!(nodes[3].expr, Expr::Not(2));
    assert_eq!(nodes[7].expr, Expr::Bin(Binary::Lt, 5, 6));
    assert_eq!(nodes[8].expr, Expr::Bin(Binary::And, 4, 7));
    assert_eq!(nodes[9].expr, Expr::Bin(Binary::Or, 3, 8));
}

#[test]
fn bounded_statements_and_calls() {
    for body in [
        "{".repeat(40),
        "if true {} else ".repeat(50),
        "f(".repeat(100),
    ] {
        let input = format!("fn main(){{{body}");
        assert_eq!(
            parse(crate::lexer::lex(&input).unwrap()).unwrap_err().code,
            "E102"
        );
    }
}

#[test]
fn incomplete_function_headers_and_nested_blocks() {
    let input = "fn main(){if a(1,true){return}else{while false {break}}}";
    for i in 0..input.len() {
        assert!(parse(crate::lexer::lex(&input[..i]).unwrap()).is_err());
    }
}
