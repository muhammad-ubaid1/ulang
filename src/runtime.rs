// Included verbatim in generated Rust programs.
#![forbid(unsafe_code)]
#![allow(dead_code, unused_variables)]
use std::io::{self, Write};

fn output_error(error: io::Error) -> ! {
    eprintln!("cannot write stdout: {error}");
    std::process::exit(4)
}

fn flush() {
    if let Err(error) = io::stdout().flush() {
        output_error(error);
    }
}

fn print_value(value: impl std::fmt::Display) {
    if let Err(error) = writeln!(io::stdout().lock(), "{value}") {
        output_error(error);
    }
}

fn trap(line: usize, column: usize, message: &str) -> ! {
    flush();
    let (start, file) = SOURCES[SOURCES.partition_point(|(start, _)| *start <= line) - 1];
    eprintln!("{file}:{}:{column} {message}", line - start + 1);
    std::process::exit(3)
}

fn checked<T>(value: Option<T>, line: usize, column: usize) -> T {
    match value {
        Some(n) => n,
        None => trap(line, column, "R001 overflow"),
    }
}

fn divisor<T: Default + PartialEq>(value: T, line: usize, column: usize) -> T {
    if value == T::default() {
        trap(line, column, "R002 zero divisor");
    }
    value
}

fn enter(depth: usize, line: usize, column: usize) -> usize {
    if depth >= CALL_LIMIT {
        trap(line, column, "R003 call depth limit exceeded");
    }
    depth + 1
}

static ARGUMENTS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();

fn start(entry: fn()) {
    ARGUMENTS.get_or_init(|| {
        input::arguments(std::env::args_os().skip(1)).unwrap_or_else(|message| {
            eprintln!("{message}");
            std::process::exit(2)
        })
    });
    let task = std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(entry);
    match task {
        Ok(handle) => {
            if handle.join().is_err() {
                eprintln!("native program thread failed");
                std::process::exit(4);
            }
        }
        Err(error) => {
            eprintln!("cannot start native program: {error}");
            std::process::exit(4);
        }
    }
    flush();
}

fn position(index: i64, len: usize, line: usize, col: usize) -> usize {
    if index < 0 || index >= len as i64 {
        trap(line, col, "R004 index out of bounds");
    }
    index as usize
}

fn read_at<T: Clone>(items: &[T], index: i64, line: usize, col: usize) -> T {
    items[position(index, items.len(), line, col)].clone()
}

fn write_at<T>(items: &mut [T], index: i64, line: usize, col: usize) -> &mut T {
    let slot = position(index, items.len(), line, col);
    &mut items[slot]
}

fn slice<T: Clone>(items: &[T], range: std::ops::Range<i64>, line: usize, col: usize) -> Vec<T> {
    if range.start < 0 || range.end < range.start || range.end > items.len() as i64 {
        trap(line, col, "R004 index out of bounds");
    }
    items[range.start as usize..range.end as usize].to_vec()
}

fn get_at<T: Clone>(items: &[T], index: i64) -> Option<T> {
    if index < 0 || index >= items.len() as i64 {
        None
    } else {
        Some(items[index as usize].clone())
    }
}

fn byte(n: i64, line: usize, col: usize) -> i64 {
    if !(0..=255).contains(&n) {
        trap(line, col, "R005 byte out of range");
    }
    n
}

fn bytes(items: Vec<i64>, line: usize, col: usize) -> Vec<i64> {
    for &n in &items {
        byte(n, line, col);
    }
    items
}

trait Depth {
    fn fits(&self, remaining: usize) -> bool {
        remaining > 0
    }
}
impl Depth for i64 {}
impl Depth for i8 {}
impl Depth for i16 {}
impl Depth for i32 {}
impl Depth for u8 {}
impl Depth for u16 {}
impl Depth for u32 {}
impl Depth for u64 {}
impl Depth for f64 {}
impl Depth for bool {}
impl Depth for String {}
impl Depth for std::ops::Range<i64> {}
impl<T: Depth> Depth for Box<T> {
    fn fits(&self, n: usize) -> bool {
        (**self).fits(n)
    }
}
impl<T: Depth> Depth for Vec<T> {
    fn fits(&self, n: usize) -> bool {
        n > 0 && self.iter().all(|v| v.fits(n - 1))
    }
}
impl<T: Depth> Depth for Option<T> {
    fn fits(&self, n: usize) -> bool {
        n > 0 && self.as_ref().is_none_or(|v| v.fits(n - 1))
    }
}

fn limit<T: Depth>(value: &T, line: usize, col: usize) {
    if !value.fits(96) {
        trap(line, col, "R006 data nesting limit exceeded");
    }
}

impl<T: Depth, E: Depth> Depth for Result<T, E> {
    fn fits(&self, n: usize) -> bool {
        n > 0
            && match self {
                Ok(v) => v.fits(n - 1),
                Err(e) => e.fits(n - 1),
            }
    }
}

fn map_insert<K: PartialEq, V>(rows: &mut Vec<Box<(K, V)>>, key: K, value: V) {
    if let Some(row) = rows.iter_mut().find(|row| row.0 == key) {
        row.1 = value;
    } else {
        rows.push(Box::new((key, value)));
    }
}
fn map_remove<K: PartialEq, V>(rows: &mut Vec<Box<(K, V)>>, key: &K) -> Option<V> {
    rows.iter()
        .position(|row| &row.0 == key)
        .map(|i| rows.remove(i).1)
}
fn set_insert<T: PartialEq>(items: &mut Vec<T>, value: T) -> bool {
    if items.contains(&value) {
        return false;
    }
    items.push(value);
    true
}
fn set_remove<T: PartialEq>(items: &mut Vec<T>, value: &T) -> bool {
    if let Some(i) = items.iter().position(|v| v == value) {
        items.remove(i);
        true
    } else {
        false
    }
}

fn shift(count: i64, bits: u32, line: usize, col: usize) -> u32 {
    if count < 0 || count >= i64::from(bits) {
        trap(line, col, "R009 invalid shift count")
    }
    count as u32
}
fn converted<T>(value: Option<T>, line: usize, col: usize) -> T {
    value.unwrap_or_else(|| trap(line, col, "R008 conversion out of range"))
}
