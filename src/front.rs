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
        assert_eq!(
            ir.functions[0].body[0].tree[3].expr,
            Expr::Bin(Binary::Mul, 1, 2)
        );
        assert_eq!(
            ir.functions[0].body[0].tree[4].expr,
            Expr::Bin(Binary::Add, 0, 3)
        );
        assert_eq!(ir.functions[0].body[0].tree[4].span, Span::new(17, 18));
        assert_eq!(ir.functions[0].body[0].span, Span::new(10, 22));
        assert!(ir.functions[0].body[0]
            .tree
            .iter()
            .all(|node| node.ty == Type::Int));
    }
    #[test]
    fn inference_and_rejection() {
        let ir = check("fn main(){let ok=1>=1;print(ok==false)}").unwrap();
        assert!(ir.functions[0].body[1]
            .tree
            .iter()
            .all(|node| node.ty == Type::Bool));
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
        assert_eq!(
            check(&program).unwrap().functions[0].body[0].tree.len(),
            7801
        );
    }
    #[test]
    fn every_truncation_fails() {
        let input = "fn main() { let a = 1 + 2; print(a) }";
        for i in 0..input.len() {
            assert!(check(&input[..i]).is_err());
        }
    }
}

#[cfg(test)]
mod control_flow {
    use super::*;
    use crate::{
        ast::{Action, Expr},
        ir::Type,
        resolver::Symbol,
    };

    #[test]
    fn ids_are_unique_even_in_sibling_blocks() {
        let p = check("fn main(){if true{let a=1}else{let a=false};var a=2;a=a+1}").unwrap();
        let body = &p.functions[p.main].body;
        let Action::If(yes, no) = &body[0].action else {
            panic!("expected branch")
        };
        for (i, stmt) in [&yes[0], &no[0], &body[1]].iter().enumerate() {
            assert!(matches!(stmt.action,Action::Bind{name:Symbol(id),..} if id==i));
        }
        assert!(matches!(body[2].action, Action::Assign(Symbol(2))));
        assert_eq!(body[2].tree[0].expr, Expr::Read(Symbol(2)));
    }

    #[test]
    fn signatures_resolve_before_bodies() {
        let p=check("fn first()->Bool{return last(2)} fn main(){print(first())} fn last(a:Int)->Bool{return a==2}").unwrap();
        assert_eq!(p.main, 1);
        let node = &p.functions[0].body[0].tree[1];
        assert_eq!(node.expr, Expr::Call(Symbol(2), vec![0]));
        assert_eq!(node.ty, Type::Bool);
    }

    #[test]
    fn shortcut_points_to_own_operator() {
        let p = check("fn main(){print(false && false || true && true)}").unwrap();
        let tree = &p.functions[0].body[0].tree;
        assert_eq!(tree[0].shortcut, Some(2));
        assert_eq!(tree[2].shortcut, Some(6));
        assert_eq!(tree[3].shortcut, Some(5));
        assert_eq!(tree[6].shortcut, None);
    }

    #[test]
    fn transfers_and_return_paths() {
        for (body, code) in [
            ("if b{return 1}", "E210"),
            ("while b{return 1}", "E210"),
            ("while true{if b{break};return 1}", "E210"),
            ("if b{return 1}else{return 0};return 2", "E206"),
            ("{return 1};print(3)", "E206"),
            ("while b {break;continue};return 0", "E206"),
            ("return\n", "E204"),
            ("break", "E205"),
        ] {
            let source = format!("fn main(){{}} fn f(b:Bool)->Int{{{body}}}");
            assert_eq!(check(&source).unwrap_err().code, code, "{source}");
        }
        check("fn main(){} fn f()->Int{while true{while true{break};return 7}}").unwrap();
    }
}

#[cfg(test)]
mod practical_data {
    use super::*;
    use crate::ast::{Action, Expr, Type};

    #[test]
    fn default_list_and_contextual_array() {
        let p =
            check("fn main(){let a=[1,2];let b:[Int;2]=[1,2];let c:List<List<Int>>=[[]]}").unwrap();
        let stmts = &p.functions[0].body;
        let list = Type::List(Box::new(Type::Int));
        assert_eq!(stmts[0].tree.last().unwrap().ty, list);
        assert_eq!(
            stmts[1].tree.last().unwrap().ty,
            Type::Array(Box::new(Type::Int), 2)
        );
        assert_eq!(stmts[2].tree[0].ty, list);
    }

    #[test]
    fn named_slots_preserve_initializer_order() {
        let p = check("fn main(){let p=P{y:true,x:1};print(p.x)} struct P{x:Int,y:Bool}").unwrap();
        let body = &p.functions[0].body;
        let Expr::Record(_, fields) = &body[0].tree[2].expr else {
            panic!("record")
        };
        assert_eq!((fields[0].0.slot, fields[0].1), (1, 0));
        assert_eq!((fields[1].0.slot, fields[1].1), (0, 1));
        assert_eq!(body[1].tree.last().unwrap().ty, Type::Int);
    }

    #[test]
    fn illegal_layouts_and_field_types() {
        for (src, code) in [
            ("struct A{child:A} fn main(){}", "E211"),
            ("struct A{child:B} struct B{a:(Bool,A)} fn main(){}", "E211"),
            ("fn main(){let a=[1,false]}", "E204"),
            ("fn main(){let a=[]}", "E213"),
            ("fn main(){let a=[2];print(a[true])}", "E214"),
            ("fn main(){let a=[2];a[0]=1}", "E107"),
            ("fn main(){for i in 1..4{};print(i)}", "E104"),
        ] {
            assert_eq!(check(src).unwrap_err().code, code, "{src}");
        }
        check("struct A{children:List<A>} fn main(){}").unwrap();
    }

    #[test]
    fn range_and_subscript_shape() {
        let p = check("fn main(){for i in 1+1..5*2{print([1,2][i])}}").unwrap();
        let s = &p.functions[0].body[0];
        assert_eq!(s.tree.last().unwrap().ty, Type::Range);
        let Action::For(_, _, body) = &s.action else {
            panic!("for loop")
        };
        assert_eq!(body[0].tree[4].expr, Expr::Index(2, 3));
    }

    #[test]
    fn truncated_data_and_nesting_limits() {
        let input = "struct A{x:List<(Int,Bool)>} fn main(){let a=A{x:[(1,true)]}}";
        for i in 0..input.len() {
            assert!(check(&input[..i]).is_err());
        }
        let nested = format!("fn main(){{let x={}0{}}}", "[".repeat(25), "]".repeat(25));
        assert_eq!(check(&nested).unwrap_err().code, "E102");
    }
}
