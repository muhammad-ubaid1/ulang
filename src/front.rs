use crate::{diagnostic::Result, ir, lexer, parser, resolver, typecheck};

/// The only path from decoded source to executable IR.
pub fn check(text: &str) -> Result<ir::Program> {
    let tokens = lexer::lex(text)?;
    let syntax = parser::parse(tokens)?;
    let resolved = resolver::resolve(syntax)?;
    typecheck::lower(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ast::{Binary, Expr},
        ir::Type,
        span::Span,
    };

    #[test]
    fn typed_precedence_and_spans() {
        let ir = check("fn main(){print(2+3*4)}").unwrap();
        assert_eq!(ir[0].tree[3].expr, Expr::Bin(Binary::Mul, 1, 2));
        assert_eq!(ir[0].tree[4].expr, Expr::Bin(Binary::Add, 0, 3));
        assert_eq!(ir[0].tree[4].span, Span::new(17, 18));
        assert_eq!(ir[0].span, Span::new(10, 22));
        assert!(ir[0].tree.iter().all(|node| node.ty == Type::Int));
    }
    #[test]
    fn inference_and_rejection() {
        let ir = check("fn main(){let ok=1>=1;print(ok==false)}").unwrap();
        assert!(ir[1].tree.iter().all(|node| node.ty == Type::Bool));
        for expr in [
            "true+1",
            "true>1",
            "false<false",
            "true==0",
            "2!=true",
            "-false",
        ] {
            assert!(check(&format!("fn main(){{print({expr})}}")).is_err());
        }
    }
    #[test]
    fn long_flat_expression() {
        let program = format!("fn main(){{let x={}0}}", "1+".repeat(3900));
        assert_eq!(check(&program).unwrap()[0].tree.len(), 7801);
    }
    #[test]
    fn every_truncation_fails() {
        let input = "fn main() { let a = 1 + 2; print(a) }";
        for i in 0..input.len() {
            assert!(check(&input[..i]).is_err());
        }
    }
}
