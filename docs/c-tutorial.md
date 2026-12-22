# ULang for C programmers

Start with the [installation guide](install.md). Save each complete example
in its own UTF-8 file. For `sum.ulg`, run `ulang check sum.ulg`, then
`ulang interpret sum.ulg`. Use `ulang run sum.ulg --release` to build and
execute optimized machine code.

## A counted loop

In C a function that sums an array might take a pointer and a length.
A ULang list carries its length. This program prints `12`.

```ulg
fn sum(values: List<Int>) -> Int {
    var total = 0
    for value in values {
        total = total + value
    }
    return total
}

fn main() {
    let samples = [3, 4, 5]
    print(sum(samples))
}
```

- Type annotations follow the name. Every parameter has a type. An
  omitted return type means Unit. Write `return` for a returned value.
- Use `let` for immutable bindings, `var` for updates and `const` for
  compile-time expressions. Every binding needs an initializer.
- Conditions require Bool. Write `if count != 0` for an integer test.
  Braces are required. A newline usually ends a statement.
- `Int` is signed 64-bit. The addition traps on overflow in both profiles.
  For deliberate wraparound, use `wrapping_add(255u8, 1u8)`, which yields
  `0u8`. Types must agree. Convert explicitly with `Int(value)`.

## Copying, indexing and bounds

In `copy.ulg`, assignment and argument passing give independent values.
Iteration sees a snapshot. The half-open range below visits indices 0
and 1. The three output lines are `10`, `11` and `-1`.

```ulg
fn main() {
    let input = [10, 20]
    var output = input
    for i in 0..input.len() {
        output[i] = output[i] + 1
    }
    print(input[0])
    print(output[0])
    print(output.get(2).unwrap_or(-1))
}
```

`output[2]` would trap with R004. Use `get` to receive an Option when
absence is expected. Large copies can be expensive. A `String` contains
UTF-8. Use `byte_len()` for the byte count and `scalar_count()` for
Unicode scalar values. Use `Bytes` for arbitrary binary input.

## Recoverable errors and arguments

Use `Result<T, String>` when a caller can recover. In this example,
`?` returns a parse error immediately. An exhaustive match handles both
possibilities. Save as `double.ulg`.

```ulg
fn twice(text: String) -> Result<Int, String> {
    let n = parse_int(text)?
    return Ok(n * 2)
}

fn main() {
    let text = args().get(0).unwrap_or("21")
    match twice(text) {
        Ok(n) => print(n),
        Err(message) => print(message),
    }
}
```

| Command | Output |
|---|---|
| `ulang run double.ulg` | `42` |
| `ulang run double.ulg -- -5` | `-10` |
| `ulang run double.ulg -- bad` | `invalid Int` |

A valid integer that overflows during multiplication still traps. To
handle that case, check bounds before multiplying. See
[checked division](../examples/divide.ulg) for the same pattern.

## Make a small project

Run `ulang new sample`. In `sample/src/main.ulg` replace the starter
program with the following.

```ulg
import math

fn main() {
    print(math.square(9))
}

fn test_square() {
    assert(math.square(-3) == 9)
}
```

Save this function as `sample/src/math.ulg`. The `pub` makes it visible
to importers. The module name comes from the file name.

```ulg
pub fn square(n: Int) -> Int {
    return n * n
}
```

Run `ulang fmt sample/src/main.ulg`, then `ulang test sample`. Expect
`ok test_square`. Build with `ulang build sample -o squares --release`.
Run `./squares` on Linux or `.\squares.exe` in PowerShell. It prints `81`.

Next try the [word counter](../examples/word%20count), or use the
[reference index](index.md) to look up a specific rule.
