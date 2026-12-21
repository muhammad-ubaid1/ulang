use crate::{
    ast::{Action, Binary, Expr, Id, Node, Program, Statement},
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
    fn program(mut self) -> Result<Program<&'s str>> {
        self.lines();
        self.expect(Kind::Fn, "fn main()")?;
        self.lines();
        if self.peek().text != "main" {
            return Err(self.error("E101", "expected entry point main"));
        }
        self.cursor += 1;
        for (kind, description) in [
            (Kind::Open, "("),
            (Kind::Close, ")"),
            (Kind::LeftBrace, "{"),
        ] {
            self.lines();
            self.expect(kind, description)?;
        }
        let mut program = vec![];
        self.lines();
        while !self.take(Kind::RightBrace) {
            program.push(self.statement()?);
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
        self.lines();
        if self.peek().kind != Kind::Eof {
            return Err(self.error("E109", "only one fn main() is allowed"));
        }
        Ok(program)
    }
    fn statement(&mut self) -> Result<Statement<&'s str>> {
        let start = self.peek().span.start;
        let action = if self.take(Kind::Let) {
            let token = self.peek();
            if !self.take(Kind::Ident) {
                return Err(self.error("E106", "expected a non-reserved identifier after let"));
            }
            self.expect(Kind::Assign, "= and an initializer")?;
            self.expr(0, 0, false)?;
            Action::Let {
                name: token.text,
                span: token.span,
            }
        } else if self.take(Kind::Print) {
            self.expect(Kind::Open, "(")?;
            self.expr(0, 0, true)?;
            self.expect(Kind::Close, ") after one print argument")?;
            Action::Print
        } else {
            return Err(self.error("E107", "expected let, print or closing brace"));
        };
        let span = Span::new(start, self.tokens[self.cursor - 1].span.end);
        Ok(Statement {
            action,
            tree: std::mem::take(&mut self.tree),
            span,
        })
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
                    let child = self.expr(4, depth + 1, inside)?;
                    self.push(Expr::Neg(child), token.span)
                }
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
                self.push(Expr::Read(token.text), token.span)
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
            if power == 1 && compared {
                return Err(self.error("E105", "chained comparison: parenthesize each comparison"));
            }
            self.cursor += 1;
            let right = self.expr(power + 1, depth + 1, inside)?;
            left = self.push(Expr::Bin(op, left, right), token.span);
            compared = power == 1;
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
        assert_eq!(ast[0].tree[3].expr, Expr::Bin(Binary::Mul, 1, 2));
        assert_eq!(ast[0].tree[4].expr, Expr::Bin(Binary::Add, 0, 3));
    }
    #[test]
    fn left_associative_tree_and_spans() {
        let ast = parse(lex("fn main(){let x=-8-3-2}").unwrap()).unwrap();
        let tree = &ast[0].tree;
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
