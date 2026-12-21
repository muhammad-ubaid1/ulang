use std::collections::HashMap;
#[derive(Clone, Copy, PartialEq)]
enum Type {
    Int,
    Bool,
}
#[derive(Clone, Copy, Debug)]
pub enum Op<'a> {
    Int(i64),
    Bool(bool),
    Neg(usize),
    Bin(&'a str, usize, usize),
    Print(usize),
}
pub type Ir<'a> = Vec<(Op<'a>, String)>;
struct Parser<'a> {
    t: Vec<(&'a str, usize)>,
    i: usize,
    file: &'a str,
    source: &'a str,
    vars: HashMap<&'a str, (usize, Type)>,
    ir: Ir<'a>,
}
fn lex(s: &str) -> Vec<(&str, usize)> {
    let mut out = vec![];
    let mut i = 0;
    while i < s.len() {
        let start = i;
        let tail = &s[i..];
        let c = tail.chars().next().unwrap();
        i += c.len_utf8();
        if tail.starts_with("//") {
            i = start + tail.find('\n').unwrap_or(tail.len());
            continue;
        }
        if c.is_whitespace() && c != '\n' {
            continue;
        }
        if c.is_ascii_alphanumeric() || c == '_' {
            while i < s.len()
                && (s.as_bytes()[i].is_ascii_alphanumeric() || s.as_bytes()[i] == b'_')
            {
                i += 1;
            }
        } else if matches!(tail.get(..2), Some("==" | "!=" | "<=" | ">=")) {
            i += 1;
        }
        out.push((&s[start..i], start));
    }
    out.push(("", s.len()));
    out
}
impl<'a> Parser<'a> {
    fn peek(&self) -> &'a str {
        self.t[self.i].0
    }
    fn eat(&mut self, x: &str) -> bool {
        if self.peek() == x {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn loc(&self) -> String {
        let pre = &self.source[..self.t[self.i].1];
        format!(
            "{}:{}:{}",
            self.file,
            pre.bytes().filter(|b| *b == 10).count() + 1,
            pre.rsplit('\n').next().unwrap().chars().count() + 1
        )
    }
    fn expect(&mut self, x: &str) -> Result<(), String> {
        if self.eat(x) {
            Ok(())
        } else {
            Err(format!("{} E101 expected {x}", self.loc()))
        }
    }
    fn lines(&mut self) {
        while self.eat("\n") {}
    }
    fn push(&mut self, op: Op<'a>, loc: String) -> usize {
        let n = self.ir.len();
        self.ir.push((op, loc));
        n
    }
    fn expr(&mut self, min: u8, depth: u8, inside: bool) -> Result<(usize, Type), String> {
        self.lines();
        let loc = self.loc();
        let w = self.peek();
        if depth >= 96 {
            return Err(format!("{loc} E102 nesting limit"));
        }
        let mut x = if self.eat("(") {
            let e = self.expr(0, depth + 1, true)?;
            self.expect(")")?;
            e
        } else if self.eat("-") {
            self.lines();
            if self.peek().replace('_', "") == "9223372036854775808" && valid_num(self.peek()) {
                self.i += 1;
                (self.push(Op::Int(i64::MIN), loc), Type::Int)
            } else {
                let (a, t) = self.expr(5, depth + 1, inside)?;
                if t != Type::Int {
                    return Err(format!("{loc} E201 expected Int, found Bool"));
                }
                (self.push(Op::Neg(a), loc), Type::Int)
            }
        } else if self.eat("true") || self.eat("false") {
            (self.push(Op::Bool(w == "true"), loc), Type::Bool)
        } else if valid_num(w) {
            let v = w
                .replace('_', "")
                .parse()
                .map_err(|_| format!("{loc} E103 integer out of range"))?;
            self.i += 1;
            (self.push(Op::Int(v), loc), Type::Int)
        } else if let Some(&e) = self.vars.get(w) {
            self.i += 1;
            e
        } else {
            return Err(format!(
                "{loc} E104 expected expression or known variable, found {w:?}"
            ));
        };
        let mut compared = false;
        loop {
            if inside {
                self.lines();
            }
            let op = self.peek();
            let p = match op {
                "==" | "!=" | "<" | ">" | "<=" | ">=" => 1,
                "+" | "-" => 2,
                "*" | "/" | "%" => 3,
                _ => break,
            };
            if p < min {
                break;
            }
            let loc = self.loc();
            if p == 1 && compared {
                return Err(format!("{loc} E105 chained comparison"));
            }
            self.i += 1;
            let y = self.expr(p + 1, depth + 1, inside)?;
            if x.1 != y.1 || (!matches!(op, "==" | "!=") && x.1 != Type::Int) {
                return Err(format!("{loc} E202 {op} requires matching operands, arithmetic and ordering require Int"));
            }
            compared = p == 1;
            x = (
                self.push(Op::Bin(op, x.0, y.0), loc),
                if compared { Type::Bool } else { Type::Int },
            );
        }
        Ok(x)
    }
    fn program(mut self) -> Result<Ir<'a>, String> {
        for w in ["fn", "main", "(", ")", "{"] {
            self.lines();
            self.expect(w)?;
        }
        loop {
            self.lines();
            if self.eat("}") {
                break;
            }
            let loc = self.loc();
            if self.eat("let") {
                let n = self.peek();
                if !n.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
                    || matches!(
                        n,
                        "let"
                            | "fn"
                            | "true"
                            | "false"
                            | "print"
                            | "var"
                            | "const"
                            | "struct"
                            | "enum"
                            | "match"
                            | "if"
                            | "else"
                            | "while"
                            | "for"
                            | "in"
                            | "break"
                            | "continue"
                            | "return"
                            | "import"
                            | "pub"
                    )
                {
                    return Err(format!("{} E106 expected identifier", self.loc()));
                }
                if self.vars.contains_key(n) {
                    return Err(format!("{} E203 duplicate variable {n}", self.loc()));
                }
                self.i += 1;
                self.expect("=")?;
                let e = self.expr(0, 0, false)?;
                self.vars.insert(n, e);
            } else if self.eat("print") {
                self.expect("(")?;
                let e = self.expr(0, 0, true)?;
                self.expect(")")?;
                self.push(Op::Print(e.0), loc);
            } else {
                return Err(format!("{loc} E107 expected let, print or closing brace"));
            }
            if !self.eat(";") && !matches!(self.peek(), "\n" | "}") {
                return Err(format!("{} E108 expected statement separator", self.loc()));
            }
        }
        self.lines();
        if self.peek() != "" {
            return Err(format!("{} E109 expected end of file", self.loc()));
        }
        Ok(self.ir)
    }
}
fn valid_num(n: &str) -> bool {
    n.starts_with(|c: char| c.is_ascii_digit())
        && !n.ends_with('_')
        && !n.contains("__")
        && n.bytes().all(|b| b.is_ascii_digit() || b == b'_')
}
pub fn check<'a>(file: &'a str, s: &'a str) -> Result<Ir<'a>, String> {
    if s.len() > 131072 {
        return Err(format!("{file}:1:1 E110 input too large"));
    }
    let t = lex(s);
    if t.len() > 8192 {
        return Err(format!("{file}:1:1 E111 token limit"));
    }
    Parser {
        t,
        i: 0,
        file,
        source: s,
        vars: HashMap::new(),
        ir: vec![],
    }
    .program()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tokens_and_offsets() {
        assert_eq!(
            lex("a<=2//x\r\n"),
            vec![("a", 0), ("<=", 1), ("2", 3), ("\n", 8), ("", 9)]
        );
    }
    #[test]
    fn precedence() {
        let ir = check("demo", "fn main(){print(2+3*4)}").unwrap();
        assert!(matches!(ir[3].0, Op::Bin("*", 1, 2)));
        assert!(matches!(ir[4].0, Op::Bin("+", 0, 3)));
    }
    #[test]
    fn nesting_limit() {
        let data = format!("fn main(){{print({}1)}}", "-".repeat(200));
        assert!(check("demo", &data).unwrap_err().contains("E102"));
    }
    #[test]
    fn truncated_input() {
        let input = "fn main() { let a = 1 + 2; print(a) }";
        for i in 0..input.len() {
            assert!(check("demo", &input[..i]).is_err());
        }
    }
}
