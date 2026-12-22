use std::env;

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    assert_eq!(args.len(), 2);
    let n: i64 = args[0].parse().unwrap();
    let mode: i64 = args[1].parse().unwrap();
    assert!((0..=10_000_000).contains(&n) && (0..=1).contains(&mode));
    let mut state = 1i64;
    if mode == 0 {
        for _ in 0..n {
            state = state * 48271 % 2147483647;
        }
    } else {
        let mut data = Vec::new();
        for _ in 0..n {
            state = state * 48271 % 2147483647;
            data.push(state);
        }
        let mut i = data.len();
        while i > 0 {
            i -= 1;
            state = (state + data[i]) % 2147483647;
        }
    }
    println!("{state}");
}
