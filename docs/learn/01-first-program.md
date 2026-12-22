# Part 1 · Hello World, variables and expressions

[Course contents](../tutorial.md) · [Installation](../install.md) · [Handbook](../handbook.md)

Make a file, run it, and predict the value of each expression. Run the commands from the ULang repository root. Use a separate practice copy for your edits.

## 01 Hello, World!

Make the computer print one sentence.

[Open 01_hello_world.ulg](../../examples/learn/01_hello_world.ulg)

```ulg
fn main() {
    print("Hello, World!")
}
```

**Run the example**

```text
ulang interpret examples/learn/01_hello_world.ulg
```

**Expected output**

```output
Hello, World!
```

### Type it yourself

Open your editor and create a folder called `practice` inside the cloned `ulang` directory. Save the program as `practice/hello.ulg` in plain UTF-8. Check the real filename. Some editors silently append `.txt`. Open a terminal in the directory that contains `Cargo.toml`.

Run each command on its own line. The first checks your spelling and types. Silence means success. The second asks the interpreter to execute the checked program. The third compiles and runs a fresh native executable.

```text
ulang check practice/hello.ulg
ulang interpret practice/hello.ulg
ulang run practice/hello.ulg
```

You should see the greeting twice. If `ulang` is missing, return to [installation](../install.md). If you used a repository-only build, use the executable path shown there instead of `ulang`. In a terminal the prompt might start with `$` or `PS`. Leave the prompt out when copying commands.

### Read it line by line

1. `fn` introduces a function. A function is a named group of instructions. The operating system starts your program and ULang calls the function named `main`. Lowercase matters.
2. The empty parentheses mean main takes no parameters. The opening brace starts its body. The closing brace ends it. The four spaces before print make the nesting visible.
3. `print` evaluates the expression between its parentheses and writes one line. The quotes mark a String. They are part of the source and disappear from the output. The comma and exclamation mark are inside the quotes, so they appear on screen.

### Keep the executable

On Linux run `ulang build practice/hello.ulg -o practice/hello` and then `./practice/hello`. On Windows run `ulang build practice/hello.ulg -o practice/hello.exe` and then `.\practice\hello.exe`. The build creates a file without running your program. Change the greeting in the source. The old executable still prints the old message until you rebuild it. This is an easy way to recognize a stale build.

### Make a deliberate mistake

In your practice copy remove the closing quote and run check. Read the filename, line, column and code E112. Look at the first quoted string near the reported position. Restore the quote and check again. This cycle of changing one line, checking and running will carry you through the course.

**Try it.** Add `print("I wrote this.")` on the next line inside the braces. What separates the messages?

<details>
<summary>Check your answer</summary>

Each print finishes its own line. The greeting appears first, then `I wrote this.`. To put both on one line, use a single string with a space between the sentences.

</details>

## 02 Names, values and types

Keep a name, a changing score and a yes-or-no answer.

[Open 02_variables.ulg](../../examples/learn/02_variables.ulg)

```ulg
fn main() {
    let player = "Ada"
    var score: Int = 3
    let active = true
    print(player)
    print(score)
    score = score + 2
    print(score)
    print(active)
}
```

**Run the example**

```text
ulang interpret examples/learn/02_variables.ulg
```

**Expected output**

```output
Ada
3
5
true
```

A variable gives a value a name. `let player = "Ada"` binds the name player to a String. The compiler can infer the type from the text. `let active = true` creates a Bool. The words `true` and `false` need no quotes. `"true"` would be text.

The score is a whole number. `: Int` writes its type explicitly. `var` allows the binding to be updated. Read `score = score + 2` from the right. Fetch the old 3, add 2, then store 5 under the same name. The earlier printed 3 remains on screen.

Use `let` when a binding should stay fixed. To see why, change `var score` to `let score`. The later update is rejected with E107 before any lines print. Changing the assignment to `score = "five"` also fails, because mutable bindings keep their original type.

A name is available from its declaration to the end of its block. A second declaration of the same active name is an error. Use a new name to retain a previous value. A comment starts with `//` and goes to the end of the line.

**Try it.** Save the score before the update in `let previous = score`. Print previous after the update. Does it show 3 or 5?

<details>
<summary>Check your answer</summary>

It shows 3. Binding copies the current value. It does not promise to look the value up again later.

</details>

## 03 Calculate with integers

Split 125 seconds into whole minutes and remaining seconds.

[Open 03_arithmetic.ulg](../../examples/learn/03_arithmetic.ulg)

```ulg
fn main() {
    let seconds = 125
    let per_minute = 60
    print(seconds / per_minute)
    print(seconds % per_minute)
    print(2 + 3 * 4)
    print((2 + 3) * 4)
}
```

**Run the example**

```text
ulang interpret examples/learn/03_arithmetic.ulg
```

**Expected output**

```output
2
5
14
20
```

The slash divides two Int values and drops the fractional part toward zero. The percent sign gives the remainder. Two complete minutes use 120 seconds, leaving 5. Check the calculation by recombining them as `2 * 60 + 5`. With negative inputs `-7 / 3` is −2 and `-7 % 3` is −1.

Multiplication, division and remainder bind more tightly than addition and subtraction. In the third print, compute 3 times 4 first. The fourth print changes the grouping with parentheses. At the same precedence, arithmetic groups from the left. `8 - 3 - 2` gives 3.

A decimal point creates a Float. To compute fractional minutes use `Float(seconds) / 60.0`. Convert the integer explicitly because the operands of arithmetic must agree. For money, using integer cents keeps small amounts exact.

**Checking versus executing.** Replace the divisor with zero in a practice copy. An ordinary expression can pass check and still fail at runtime. Division by zero stops the program with R002. Arithmetic that exceeds the integer range stops it with R001. Both checks apply to optimized builds.

**Try it.** For 3,725 seconds, find hours, remaining minutes and remaining seconds. Use 3,600 seconds per hour.

<details>
<summary>Check your answer</summary>

Use `seconds / 3600`, `(seconds % 3600) / 60` and `seconds % 60`. The answer is 1 hour, 2 minutes, 5 seconds. Compare [duration.ulg](../../examples/duration.ulg).

</details>

## 04 Ask questions with Bool

Combine comparisons to decide whether a seat is available.

[Open 04_booleans.ulg](../../examples/learn/04_booleans.ulg)

```ulg
fn main() {
    let seats = 2
    let sold_out = seats == 0
    print(seats > 0)
    print(sold_out)
    print(!sold_out && seats >= 2)
}
```

**Run the example**

```text
ulang interpret examples/learn/04_booleans.ulg
```

**Expected output**

```output
true
false
true
```

`=` stores a value. `==` asks whether two values are equal. A comparison produces a Bool, so printing it shows true or false. Use `!=` for unequal and `<`, `<=`, `>`, `>=` for numeric ordering.

| A | B | A AND B | A OR B |
|---|---|---|---|
| false | false | false | false |
| false | true | false | true |
| true | false | false | true |
| true | true | true | true |

Write AND as `&&` and OR as `||`. A leading `!` flips a Bool. In the final line sold_out is false, its opposite is true, and there are at least two seats. Both tests succeed.

Evaluation starts on the left. If the left of AND is false, the right side cannot change the answer and is skipped. If the left of OR is true, its right side is skipped too. This lets you guard a division with `count != 0 && total / count >= 10`. Both sides still have to type check. For an interval use `0 <= seats && seats < 10`.

**Try it.** Set seats to 1 and predict all three lines before running.

<details>
<summary>Check your answer</summary>

The output is true, false, false. The last comparison fails even though the event still has one seat.

</details>

---

Next · [Decisions and loops](02-control-flow.md)
