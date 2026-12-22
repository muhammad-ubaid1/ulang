use crate::{
    ast::{
        Action, Arm, Binary, Block, Expr, Field, Function, Id, Method, Node, Parameter, Program,
        Record, Statement, Type,
    },
    diagnostic::{Error, Result},
    span::Span,
    token::{Kind, Token},
};

fn builtin_type(name: &str) -> bool {
    crate::numeric::Number::parse(name).is_some()
        || matches!(
            name,
            "Int"
                | "Bool"
                | "Unit"
                | "Bytes"
                | "String"
                | "List"
                | "Range"
                | "Option"
                | "Result"
                | "Map"
                | "Set"
        )
}
#[cfg(test)]
pub fn parse(tokens: Vec<Token<'_>>) -> Result<Program<&str>> {
    parse_mode(tokens, false)
}
pub fn parse_mode(tokens: Vec<Token<'_>>, testing: bool) -> Result<Program<&str>> {
    let records = tokens
        .windows(2)
        .filter(|pair| matches!(pair[0].text, "struct" | "enum") && pair[1].kind == Kind::Ident)
        .map(|pair| pair[1].symbol)
        .collect();
    Parser {
        records,
        constants: vec![],
        params: vec![],
        tokens,
        cursor: 0,
        tree: vec![],
    }
    .program(testing)
}
struct Parser<'s> {
    constants: Vec<(&'s str, Expr<&'s str>)>,
    records: Vec<&'s str>,
    params: Vec<&'s str>,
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
        if token.kind == Kind::Alias {
            return Err(self.error("E220", "cannot bind an imported module name"));
        }
        if !self.take(Kind::Ident) {
            return Err(self.error("E106", "expected a non-reserved identifier"));
        }
        Ok(token)
    }
    fn field_name(&mut self) -> Result<Token<'s>> {
        let field = self.peek();
        if self.take(Kind::Alias) {
            Ok(field)
        } else {
            self.name()
        }
    }
    fn ty(&mut self, unit: bool) -> Result<Type> {
        self.parse_type(unit, 0)
    }
    fn parse_type(&mut self, unit: bool, depth: u8) -> Result<Type> {
        if depth >= 24 {
            return Err(self.error("E102", "type nesting limit reached"));
        }
        self.lines();
        let ty = if let Some(t) = crate::numeric::Number::parse(self.peek().text) {
            self.cursor += 1;
            t.ty()
        } else if self.word("Bool") {
            Type::Bool
        } else if self.word("String") {
            Type::Text
        } else if self.word("Bytes") {
            Type::Bytes
        } else if self.word("Range") {
            Type::Range
        } else if unit && self.word("Unit") {
            Type::Unit
        } else if let Some(id) = self.params.iter().position(|p| *p == self.peek().text) {
            self.cursor += 1;
            Type::Param(id)
        } else if matches!(
            self.peek().text,
            "List" | "Map" | "Set" | "Option" | "Result"
        ) {
            let name = self.peek().text;
            self.cursor += 1;
            let args = self.type_args(depth)?;
            match (name, args.as_slice()) {
                ("List", [a]) => Type::List(Box::new(a.clone())),
                ("Option", [a]) => Type::Optional(Box::new(a.clone())),
                ("Set", [a]) => Type::Set(Box::new(a.clone())),
                ("Map", [a, b]) => Type::Map(Box::new(a.clone()), Box::new(b.clone())),
                ("Result", [a, b]) => Type::Outcome(Box::new(a.clone()), Box::new(b.clone())),
                _ => {
                    return Err(
                        self.error("E218", format!("wrong number of type arguments for {name}"))
                    )
                }
            }
        } else if self.take(Kind::Bracket) {
            let elem = self.parse_type(false, depth + 1)?;
            self.lines();
            self.expect(Kind::Semicolon, "; before array length")?;
            self.lines();
            let n = self.peek();
            self.expect(Kind::Integer, "nonnegative array length")?;
            let count = magnitude(n)
                .filter(|&v| v <= i64::MAX as u64)
                .ok_or_else(|| Error::at(n.span, "E103", "array length exceeds Int"))?;
            self.lines();
            self.expect(Kind::EndBracket, "] after array length")?;
            Type::Array(Box::new(elem), count as usize)
        } else if self.take(Kind::Open) {
            let mut fields = vec![self.parse_type(false, depth + 1)?];
            self.lines();
            while self.take(Kind::Comma) {
                fields.push(self.parse_type(false, depth + 1)?);
                self.lines();
            }
            if !(2..=12).contains(&fields.len()) {
                return Err(self.error("E113", "expected 2 to 12 tuple fields"));
            }
            self.expect(Kind::Close, ") after tuple type")?;
            Type::Tuple(fields)
        } else if let Some(id) = self
            .records
            .iter()
            .position(|&name| name == self.peek().symbol)
        {
            self.cursor += 1;
            Type::Record(id, self.type_args(depth)?)
        } else {
            return Err(self.error("E101", "expected Int, a fixed-width integer, Float, Bool, String, Bytes, Range, a collection, tuple or declared type"));
        };
        Ok(ty)
    }
    fn type_args(&mut self, depth: u8) -> Result<Vec<Type>> {
        if !self.word("<") {
            return Ok(vec![]);
        }
        let mut args = vec![];
        loop {
            args.push(self.parse_type(false, depth + 1)?);
            self.lines();
            if !self.take(Kind::Comma) {
                break;
            }
        }
        if self.peek().text == ">=" {
            let token = &mut self.tokens[self.cursor];
            token.kind = Kind::Assign;
            token.text = "=";
            token.span.start += 1;
        } else if !self.word(">") {
            return Err(self.error("E101", "expected > after type arguments"));
        }
        Ok(args)
    }
    fn parameters(&mut self) -> Result<usize> {
        self.params.clear();
        if self.word("<") {
            loop {
                self.lines();
                let name = self.name()?;
                if self.params.contains(&name.text)
                    || self.records.contains(&name.symbol)
                    || builtin_type(name.text)
                {
                    return Err(Error::at(
                        name.span,
                        "E218",
                        "duplicate or conflicting type parameter",
                    ));
                }
                self.params.push(name.text);
                self.lines();
                if !self.take(Kind::Comma) {
                    break;
                }
            }
            if !self.word(">") {
                return Err(self.error("E101", "expected > after type parameters"));
            }
        }
        Ok(self.params.len())
    }
    // Distinguish type arguments from a less-than comparison without consuming tokens.
    fn applied(&self, name: &str) -> bool {
        if self.peek().text != "<" {
            return false;
        }
        if !matches!(name, "Map" | "Set")
            && !self.tokens.windows(3).any(|ts| {
                matches!(ts[0].text, "fn" | "struct") && ts[1].symbol == name && ts[2].text == "<"
            })
        {
            return false;
        }
        let mut depth = 0;
        for (i, t) in self.tokens.iter().enumerate().skip(self.cursor) {
            match t.text {
                "<" => depth += 1,
                ">" => {
                    depth -= 1;
                    if depth == 0 {
                        return matches!(self.tokens[i + 1].kind, Kind::Open | Kind::LeftBrace);
                    }
                }
                _ if matches!(
                    t.kind,
                    Kind::Ident
                        | Kind::Qualified
                        | Kind::Integer
                        | Kind::Newline
                        | Kind::Comma
                        | Kind::Bracket
                        | Kind::EndBracket
                        | Kind::Open
                        | Kind::Close
                        | Kind::Semicolon
                ) => {}
                _ => break,
            }
        }
        false
    }
    fn record(&mut self, is_enum: bool) -> Result<Record> {
        let name = self.name()?;
        let arity = if is_enum { 0 } else { self.parameters()? };
        if builtin_type(name.text) {
            return Err(Error::at(
                name.span,
                "E211",
                "record name conflicts with a built-in type",
            ));
        }
        self.lines();
        self.expect(Kind::LeftBrace, "{ before fields")?;
        self.lines();
        let mut fields = vec![];
        while !self.take(Kind::RightBrace) {
            let field = if is_enum {
                self.name()?
            } else {
                self.field_name()?
            };
            let ty = if is_enum {
                if self.take(Kind::Open) {
                    let t = self.ty(false)?;
                    self.lines();
                    self.expect(Kind::Close, ") after payload")?;
                    t
                } else {
                    Type::Unit
                }
            } else {
                self.expect(Kind::Colon, ": after field name")?;
                self.ty(false)?
            };
            fields.push(Parameter {
                name: if is_enum { field.symbol } else { field.text }.to_owned(),
                ty,
                span: field.span,
            });
            if !self.take(Kind::Comma)
                && !matches!(self.peek().kind, Kind::Newline | Kind::RightBrace)
            {
                return Err(self.error("E101", "expected field separator"));
            }
            self.lines();
        }
        if fields.is_empty() {
            return Err(Error::at(
                name.span,
                "E211",
                "expected at least one record field",
            ));
        }
        Ok(Record {
            arity,
            is_enum,
            name: name.symbol.to_owned(),
            fields,
            span: name.span,
        })
    }
    fn binding(&mut self) -> Result<Token<'s>> {
        let name = self.name()?;
        if self.constants.iter().any(|(key, _)| *key == name.symbol) {
            return Err(Error::at(name.span, "E222", "cannot shadow a constant"));
        }
        Ok(name)
    }
    fn constant(&mut self) -> Result<Statement<&'s str>> {
        let name = self.name()?;
        if self.constants.iter().any(|(k, _)| *k == name.symbol) {
            return Err(Error::at(name.span, "E222", "duplicate constant"));
        }
        let ty = if self.take(Kind::Colon) {
            Some(self.ty(false)?)
        } else {
            None
        };
        self.expect(Kind::Assign, "= after constant")?;
        let nodes = self.expression(false)?;
        let value = crate::typecheck::constant(nodes, ty)?;
        self.constants.push((name.symbol, value.clone()));
        // Retain the binding for duplicate-name and assignment checks in blocks.
        Ok(Statement {
            action: Action::Bind {
                name: name.symbol,
                span: name.span,
                mutable: false,
                annotation: None,
            },
            tree: vec![Node {
                expr: value,
                span: name.span,
            }],
            span: name.span,
        })
    }
    fn program(mut self, testing: bool) -> Result<Program<&'s str>> {
        let mut functions = Vec::new();
        let mut records = vec![];
        let mut main = None;
        self.lines();
        while self.peek().kind != Kind::Eof {
            self.params.clear();
            if self.take(Kind::ModuleEnd) {
                self.lines();
                continue;
            }
            self.word("pub");
            if self.word("const") {
                self.constant()?;
                if !self.take(Kind::Semicolon)
                    && !matches!(
                        self.peek().kind,
                        Kind::Newline | Kind::ModuleEnd | Kind::Eof
                    )
                {
                    return Err(self.error("E108", "expected constant separator"));
                }
                self.lines();
                continue;
            }
            let is_enum = self.word("enum");
            if is_enum || self.word("struct") {
                records.push(self.record(is_enum)?);
                self.lines();
                continue;
            }
            let start = self.peek().span;
            self.expect(Kind::Fn, "function declaration")?;
            self.lines();
            let name = self.name()?;
            let arity = self.parameters()?;
            self.lines();
            self.expect(Kind::Open, "(")?;
            self.lines();
            let mut params = vec![];
            if !self.take(Kind::Close) {
                loop {
                    let param = self.binding()?;
                    self.lines();
                    self.expect(Kind::Colon, ": before parameter type")?;
                    self.lines();
                    params.push(Parameter {
                        name: param.symbol,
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
                if arity != 0 || !params.is_empty() || result != Type::Unit {
                    return Err(Error::at(
                        name.span,
                        "E101",
                        "main takes no parameters and must return Unit",
                    ));
                }
            }
            let body = self.block(0)?;
            functions.push(Function {
                arity,
                name: name.symbol,
                span: name.span,
                params,
                result,
                body,
            });
            self.lines();
        }
        let main = main.or_else(|| testing.then_some(0)).ok_or_else(|| {
            Error::at(
                functions.first().map_or(self.peek().span, |f| f.span),
                "E101",
                "expected entry point fn main()",
            )
        })?;
        Ok(Program {
            functions,
            main,
            records,
        })
    }
    fn block(&mut self, depth: u8) -> Result<Block<&'s str>> {
        self.lines();
        if depth >= 32 {
            return Err(self.error("E102", "block nesting limit reached"));
        }
        self.expect(Kind::LeftBrace, "{")?;
        let base = self.constants.len();
        let mut body = vec![];
        self.lines();
        while !self.take(Kind::RightBrace) {
            if self.word("const") {
                body.push(self.constant()?);
            } else {
                body.push(self.statement(depth + 1)?);
            }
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
        self.constants.truncate(base);
        Ok(body)
    }
    fn expression(&mut self, inside: bool) -> Result<Vec<Node<&'s str>>> {
        self.expr(0, 0, inside)?;
        Ok(std::mem::take(&mut self.tree))
    }
    fn statement(&mut self, depth: u8) -> Result<Statement<&'s str>> {
        if depth > 32 {
            return Err(self.error("E102", "statement nesting limit reached"));
        }
        let first = self.peek();
        let mut tree = vec![];
        let action = if self.take(Kind::Let) || self.word("var") {
            let token = self.binding()?;
            let annotation = if self.take(Kind::Colon) {
                Some(self.ty(false)?)
            } else {
                None
            };
            self.expect(Kind::Assign, "= and an initializer")?;
            tree = self.expression(false)?;
            Action::Bind {
                name: token.symbol,
                span: token.span,
                mutable: first.text == "var",
                annotation,
            }
        } else if self.take(Kind::Print) {
            self.expect(Kind::Open, "(")?;
            tree = self.expression(true)?;
            self.expect(Kind::Close, ") after one print argument")?;
            Action::Print
        } else if self.word("return") {
            if !matches!(
                self.peek().kind,
                Kind::Newline | Kind::Semicolon | Kind::RightBrace | Kind::Comma | Kind::Eof
            ) {
                tree = self.expression(false)?;
            }
            Action::Return
        } else if self.word("break") {
            Action::Break
        } else if self.word("continue") {
            Action::Continue
        } else if self.word("match") {
            tree = self.expression(false)?;
            self.lines();
            self.expect(Kind::LeftBrace, "{ before match arms")?;
            self.lines();
            let mut arms = vec![];
            while !self.take(Kind::RightBrace) {
                let variant = self.peek();
                if !self.take(Kind::Qualified) {
                    self.name()?;
                }
                let binding = if self.take(Kind::Open) {
                    let name = self.binding()?;
                    self.expect(Kind::Close, ") after payload binding")?;
                    Some(name.symbol)
                } else {
                    None
                };
                self.expect(Kind::FatArrow, "=> after pattern")?;
                self.lines();
                let body = vec![self.statement(depth + 1)?];
                arms.push(Arm {
                    label: variant.symbol.into(),
                    span: variant.span,
                    binding,
                    body,
                    tag: None,
                });
                self.lines();
                if self.take(Kind::RightBrace) {
                    break;
                }
                self.expect(Kind::Comma, ", between match arms")?;
                self.lines();
            }
            Action::Match(arms)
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
        } else if self.word("for") {
            let var = self.binding()?;
            if !self.word("in") {
                return Err(self.error("E101", "expected in after loop variable"));
            }
            tree = self.expression(false)?;
            Action::For(var.symbol, var.span, self.block(depth)?)
        } else if self.word("while") {
            tree = self.expression(false)?;
            Action::While(self.block(depth)?)
        } else if first.kind == Kind::LeftBrace {
            Action::Block(self.block(depth)?)
        } else if self.take(Kind::Ident) || self.take(Kind::Qualified) {
            if self.take(Kind::Assign) {
                tree = self.expression(false)?;
                Action::Assign(first.symbol)
            } else {
                self.cursor -= 1;
                let root = self.expr(0, 0, false)?;
                if self.take(Kind::Assign) {
                    if !matches!(self.tree[root].expr, Expr::Index(..) | Expr::Field(..)) {
                        return Err(Error::at(
                            first.span,
                            "E107",
                            "expected mutable assignment target",
                        ));
                    }
                    let span = self.tree[root].span;
                    let value = self.expr(0, 0, false)?;
                    self.push(Expr::Store(root, value), span);
                } else if !matches!(
                    self.tree[root].expr,
                    Expr::Call(..) | Expr::Apply(..) | Expr::Method(..) | Expr::Try(..)
                ) {
                    return Err(Error::at(
                        first.span,
                        "E107",
                        "expected assignment or call statement",
                    ));
                }
                tree = std::mem::take(&mut self.tree);
                Action::Call
            }
        } else {
            return Err(self.error("E107", "expected statement or closing brace"));
        };
        // A module-qualified name can have a different byte length after resolution.
        let span = if matches!(action, Action::Assign(_)) {
            first.span
        } else {
            Span::new(first.span.start, self.tokens[self.cursor - 1].span.end)
        };
        Ok(Statement { action, tree, span })
    }
    fn arguments(&mut self, depth: u8) -> Result<Vec<Id>> {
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
        Ok(args)
    }
    fn list(&mut self, span: Span, depth: u8) -> Result<Id> {
        let mut values = vec![];
        self.lines();
        while !self.take(Kind::EndBracket) {
            values.push(self.expr(0, depth + 1, true)?);
            if self.take(Kind::EndBracket) {
                break;
            }
            self.expect(Kind::Comma, ", or ] after element")?;
            self.lines();
        }
        Ok(self.push(Expr::List(values), span))
    }
    fn record_literal(&mut self, name: Token<'s>, ty: Type, depth: u8) -> Result<Id> {
        self.cursor += 1;
        self.lines();
        let mut values = vec![];
        while !self.take(Kind::RightBrace) {
            let field = self.field_name()?;
            self.expect(Kind::Colon, ": after field")?;
            let value = self.expr(0, depth + 1, true)?;
            values.push((
                Field {
                    label: field.text.into(),
                    span: field.span,
                    slot: 0,
                },
                value,
            ));
            if self.take(Kind::RightBrace) {
                break;
            }
            self.expect(Kind::Comma, ", or } after field")?;
            self.lines();
        }
        Ok(self.push(Expr::Record(ty, values), name.span))
    }
    fn postfix(&mut self, mut base: Id, depth: u8, inside: bool) -> Result<Id> {
        loop {
            if inside {
                self.lines();
            }
            let span = self.peek().span;
            if self.take(Kind::Question) {
                base = self.push(Expr::Try(base), span);
            } else if self.take(Kind::Bracket) {
                let index = self.expr(0, depth + 1, true)?;
                self.expect(Kind::EndBracket, "] after index")?;
                base = self.push(Expr::Index(base, index), span);
            } else if self.take(Kind::Dot) {
                let name = self.peek();
                if !self.take(Kind::Integer) {
                    self.name()?;
                }
                if self.take(Kind::Open) {
                    let method = Method::parse(name.text)
                        .ok_or_else(|| Error::at(name.span, "E212", "unknown collection method"))?;
                    let args = self.arguments(depth)?;
                    base = self.push(Expr::Method(method, base, args), name.span);
                } else {
                    let field = Field {
                        label: name.text.to_owned(),
                        span: name.span,
                        slot: 0,
                    };
                    base = self.push(Expr::Field(base, field), name.span);
                }
            } else {
                break;
            }
        }
        Ok(base)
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
                if self.take(Kind::Comma) {
                    let mut items = vec![value];
                    loop {
                        items.push(self.expr(0, depth + 1, true)?);
                        if self.take(Kind::Close) {
                            break;
                        }
                        self.expect(Kind::Comma, ", or ) after tuple element")?;
                    }
                    if items.len() > 12 {
                        return Err(Error::at(token.span, "E113", "tuple limit is 12 fields"));
                    }
                    self.push(Expr::Tuple(items), token.span)
                } else {
                    self.expect(Kind::Close, ")")?;
                    value
                }
            }
            Kind::Operator if token.text == "-" => {
                self.cursor += 1;
                self.lines();
                let next = self.peek();
                if next.kind == Kind::Fixed
                    && fixed_literal(next, true)
                        .is_ok_and(|(_, t, n)| t.signed() && n == t.bounds().0)
                {
                    self.cursor += 1;
                    self.push(
                        fixed_literal(next, true)?.0,
                        Span::new(token.span.start, next.span.end),
                    )
                } else if next.kind == Kind::Integer
                    && magnitude(next) == Some(i64::MIN.unsigned_abs())
                {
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
            Kind::Bracket => {
                self.cursor += 1;
                self.list(token.span, depth)?
            }
            Kind::Text | Kind::Bytes => {
                self.cursor += 1;
                let bytes =
                    crate::literal::decode(token.text, token.span, token.kind == Kind::Bytes)?;
                let expr = if token.kind == Kind::Bytes {
                    Expr::Bytes(bytes)
                } else {
                    Expr::Text(
                        String::from_utf8(bytes)
                            .map_err(|_| Error::at(token.span, "E112", "invalid UTF-8 string"))?,
                    )
                };
                self.push(expr, token.span)
            }
            Kind::Fixed => {
                self.cursor += 1;
                self.push(fixed_literal(token, false)?.0, token.span)
            }
            Kind::Float => {
                self.cursor += 1;
                let f = token
                    .text
                    .replace('_', "")
                    .parse::<f64>()
                    .ok()
                    .filter(|x| x.is_finite())
                    .ok_or_else(|| Error::at(token.span, "E103", "Float literal out of range"))?;
                self.push(Expr::Float(f.to_bits()), token.span)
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
            Kind::Ident | Kind::Qualified => {
                self.cursor += 1;
                if inside {
                    self.lines();
                }
                let types = if self.applied(token.symbol) {
                    self.type_args(0)?
                } else {
                    vec![]
                };
                if self.take(Kind::Open) {
                    let args = self.arguments(depth)?;
                    if types.is_empty() {
                        self.push(Expr::Call(token.symbol, args), token.span)
                    } else {
                        self.push(Expr::Apply(token.symbol, types, args), token.span)
                    }
                } else if self.peek().kind == Kind::LeftBrace
                    && self.tokens[self.cursor + 1..]
                        .iter()
                        .filter(|t| t.kind != Kind::Newline)
                        .nth(1)
                        .is_some_and(|t| t.kind == Kind::Colon)
                {
                    let id = self
                        .records
                        .iter()
                        .position(|&n| n == token.symbol)
                        .ok_or_else(|| Error::at(token.span, "E211", "unknown record type"))?;
                    self.record_literal(token, Type::Record(id, types), depth)?
                } else {
                    if !types.is_empty() {
                        return Err(self.error("E218", "expected generic call or record literal"));
                    }
                    let value = self
                        .constants
                        .iter()
                        .rev()
                        .find(|(k, _)| *k == token.symbol)
                        .map_or(Expr::Read(token.symbol), |(_, v)| v.clone());
                    self.push(value, token.span)
                }
            }
            _ => return Err(self.error("E104", "expected an expression")),
        };
        left = self.postfix(left, depth, inside)?;
        let mut ranged = false;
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
            if power == 0 {
                if ranged {
                    return Err(self.error("E105", "chained range"));
                }
                ranged = true;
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
fn fixed_literal(
    token: Token<'_>,
    negative: bool,
) -> Result<(Expr<&'_ str>, crate::numeric::Number, i128)> {
    let i = token.text.find(['i', 'u']).unwrap();
    let t = crate::numeric::Number::parse(&token.text[i..]).unwrap();
    let (lo, hi) = t.bounds();
    let n = token.text[..i]
        .replace('_', "")
        .parse::<i128>()
        .ok()
        .map(|n| if negative { -n } else { n })
        .filter(|n| (lo..=hi).contains(n))
        .ok_or_else(|| Error::at(token.span, "E103", "integer outside declared width"))?;
    Ok((
        if t == crate::numeric::Number::I64 {
            Expr::Int(n as i64)
        } else {
            Expr::Fixed(n, t)
        },
        t,
        n,
    ))
}
fn magnitude(token: Token<'_>) -> Option<u64> {
    token.text.replace('_', "").parse().ok()
}
fn binary(text: &str) -> Option<Binary> {
    use Binary::*;
    Some(match text {
        ".." => Range,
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
