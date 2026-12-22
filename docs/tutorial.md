# Build a shopping list calculator

Start with the [installation guide](install.md). This tutorial assumes `ulang` is on PATH. Commands without a shell label work in Linux shells and PowerShell. Use a new working directory. You will build a program that adds prices in cents and reports bad input without throwing away the rest of the project.

## 1. Create and inspect the project

```text
ulang new basket
ulang check basket
ulang test basket
ulang run basket
```

Expect a silent check, `ok test_example` and `Hello, ULang!`. Open `basket/ULang.toml`. The package name identifies the project. Its entry points to `src/main.ulg`. Check and build accept the directory. Format takes a single source file.

Replace the contents of `basket/src/main.ulg` with the following program. Save as UTF-8 without a BOM.

```ulg
fn main() {
    let prices = [125, 350, 75]
    var total = 0
    for price in prices {
        total = total + price
    }
    print(total)
}
```

Run `ulang interpret basket`. The answer is `550`. Integer cents avoid rounding prices in floating point. The list is immutable. Its elements are Int and every price is visited once. The running total changes, so its declaration uses var. Change var to let, run `ulang check basket` and look for E107 at the assignment. Restore var. The check reads the program without running it.

## 2. Turn the calculation into a reusable module

Create `basket/src/prices.ulg` beside the entry file.

```ulg
pub fn total(items: List<String>) -> Result<Int, String> {
    var cents = 0
    for text in items {
        let price = parse_int(text)?
        if price < 0 {
            return Err("negative price")
        }
        cents = cents + price
    }
    return Ok(cents)
}
```

The function is public so a sibling file can use it. The parameter is a list of strings because shell arguments arrive as text. `parse_int` trims whitespace and checks that the price fits an Int. The postfix question mark returns the first parsing error from the function. The explicit branch rejects a negative price even though it is a valid integer. The successful return wraps the total in Ok. An empty list gives zero. Very large totals can still trap on checked addition. See [error handling](handbook.md#absence-errors-and-traps).

## 3. Accept arguments and add tests

Replace `basket/src/main.ulg` again. Keep the import above the functions.

```ulg
import prices

fn main() {
    match prices.total(args()) {
        Ok(cents) => print(cents),
        Err(message) => print(message),
    }
}

fn test_prices() {
    match prices.total(["125", "350", "75"]) {
        Ok(n) => assert(n == 550),
        Err(message) => assert(false),
    }
}

fn test_negative() {
    match prices.total(["-1"]) {
        Ok(n) => assert(false),
        Err(message) => assert(message == "negative price"),
    }
}
```

Each match handles both outcomes. Only one arm runs. Test functions take no parameters and have no return value. The test command discovers names starting with `test_` in the entry module. A failed assertion is R007. The test runner does not automatically call main.

```text
ulang fmt basket/src/main.ulg --check
ulang fmt basket/src/prices.ulg --check
ulang check basket
ulang test basket
ulang interpret basket -- 125 350 75
ulang run basket -- 125 bad
ulang run basket --release -- -1
```

The first three commands are silent. The rest print the following lines in order.

```text
ok test_prices
ok test_negative
550
invalid Int
negative price
```

The separator `--` ends compiler options. Everything after it becomes program data. A negative argument therefore reaches the calculator. The two error messages here are ordinary program output. The handling code returns normally. An argument the host cannot represent as Unicode is rejected with ARG001 before the first statement.

## 4. Build a standalone program

Run these commands from the directory containing basket.

### Linux

```sh
ulang build basket --release -o basket-tool
./basket-tool 125 350 75
./basket-tool
```

### Windows PowerShell

```powershell
ulang build basket --release -o basket-tool.exe
.\basket-tool.exe 125 350 75
.\basket-tool.exe
```

Both print `550` then `0`. Standalone programs take their arguments directly. They contain their own runtime. Rebuild them when updating ULang. A binary built for one system does not automatically run on another.

## 5. Try a file operation

Return to the ULang repository and choose an unused scratch filename. The next example **replaces** that file if it exists. Use a directory you control.

```text
ulang run examples/save_note.ulg -- "scratch note.txt" "hello"
```

It prints `saved bytes` then `6`. The sixth byte is the LF added by the example. Inspect the code in [save_note.ulg](../examples/save_note.ulg). The program checks the write result before reading the file back. Try a path under a nonexistent directory to see `file not found`. A successful save alone cannot guarantee recovery after power loss.

## Practice

1. Add a test for the empty basket. Pass `[]` to prices.total and expect Ok(0). The parameter supplies the missing element type.
2. Add a limit of 100,000 cents. Before adding, return Err if `price > 100_000 - cents`. This keeps the sum in range. Test 100000 and 100001.
3. Read one price per line until EOF using the pattern in [average.ulg](../examples/average.ulg). Decide whether a blank line counts as an error.
4. Use [the examples](../examples/README.md) to explore records, enums, generic functions, ordered collections, bytes and Unicode. Consult [the handbook](handbook.md) for signatures and [diagnostics](errors.md) for failed checks.
