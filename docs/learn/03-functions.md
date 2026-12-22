# Part 3 · Functions and recursion

[Course contents](../tutorial.md) · [Installation](../install.md) · [Handbook](../handbook.md)

Give a calculation a name, return a value, and follow recursive calls. Run the commands from the ULang repository root. Use a separate practice copy for your edits.

## 10 Define and call a function

Use one greeting in two places with different names.

[Open 10_functions.ulg](../../examples/learn/10_functions.ulg)

```ulg
fn greet(name: String) {
    print("Hello, " + name + "!")
}

fn main() {
    greet("Ada")
    greet("Lin")
}
```

**Run the example**

```text
ulang interpret examples/learn/10_functions.ulg
```

**Expected output**

```output
Hello, Ada!
Hello, Lin!
```

A function declaration describes work. Its body runs when a call reaches it. Execution begins in main even though greet appears first. The name in parentheses is a **parameter**. `: String` says what type of value the caller must provide. The text `"Ada"` in the first call is an **argument**.

When the first call starts, name holds Ada. The plus operator joins strings in order. The function prints the greeting and reaches the end. Execution resumes in main at the second call. The second call gets its own name binding. It cannot see the previous call's locals.

A function with no result annotation returns Unit. Call it as a statement. `let message = greet("Ada")` would try to use a nonexistent result. Parameter bindings are immutable. If you need a changing copy, initialize a local var. ULang also permits a function to call one declared later in the file.

**Try it.** Add a second parameter `punctuation: String`. Ask the first call for an exclamation mark and the second for a period.

<details>
<summary>Check your answer</summary>

Declare `fn greet(name: String, punctuation: String)`, append punctuation in place of the final literal, then call `greet("Ada", "!")` and `greet("Lin", ".")`. Both calls must match the new signature.

</details>

## 11 Return a value to the caller

Compute the total price separately from displaying it.

[Open 11_return.ulg](../../examples/learn/11_return.ulg)

```ulg
fn cost(quantity: Int, price: Int) -> Int {
    return quantity * price
}

fn main() {
    let total = cost(4, 175)
    print(total)
    print(800 - total)
}
```

**Run the example**

```text
ulang interpret examples/learn/11_return.ulg
```

**Expected output**

```output
700
100
```

The arrow declares the type the caller will receive. Both arguments are Int, and multiplying them produces another Int. `return` ends this invocation immediately. Put its expression on the same line. The returned 700 becomes the initializer of total. The second print can use it again without another call.

If cost printed the result internally and returned Unit, main could not subtract that result from the budget. Returning data gives the caller a choice of displaying it, saving it or using it in a larger calculation.

A function promising a value must return one on every path that reaches its end. If you add an early return for zero quantity, keep the final multiplication for all other inputs. A missing result produces E210. Supplying only one argument produces E208.

**Try it.** Write a function `affordable(budget: Int, total: Int) -> Bool`. Try an exact payment and a payment one cent short.

<details>
<summary>Check your answer</summary>

Return `budget >= total`. For this bill, `affordable(700, total)` gives true and `affordable(699, total)` gives false.

</details>

## 12 Follow a recursive call

Compute 4 factorial by solving smaller copies of the same problem.

[Open 12_factorial.ulg](../../examples/learn/12_factorial.ulg)

```ulg
fn factorial(n: Int) -> Int {
    assert(n >= 0)
    if n == 0 {
        return 1
    }
    return n * factorial(n - 1)
}

fn main() {
    print(factorial(4))
    print(factorial(0))
}
```

**Run the example**

```text
ulang interpret examples/learn/12_factorial.ulg
```

**Expected output**

```output
24
1
```

A recursive function calls itself. Factorial multiplies all positive whole numbers through n. We define the product of zero factors to be 1. This gives the **base case**, which can answer without another call. The other case asks for factorial of a smaller argument. Each invocation keeps its own n.

| Active call | Work waiting for a result | Value returned |
|---|---|---:|
| factorial(4) | 4 times factorial(3) | 24 |
| factorial(3) | 3 times factorial(2) | 6 |
| factorial(2) | 2 times factorial(1) | 2 |
| factorial(1) | 1 times factorial(0) | 1 |
| factorial(0) | Base case | 1 |

Read down the middle column to follow the calls, then read up the last column to follow the results. At maximum depth here, main and five calls to factorial are active. The separate call from main with zero starts after the first chain has returned.

The assertion makes the input assumption explicit. A negative input traps with R007. A correct stopping rule does not make the result fit an Int. Factorial of 20 fits, factorial of 21 overflows with R001. The separate call limit is 64 active functions including main. The next call traps with R003. For long traversals prefer a loop.

**Try it.** Write an iterative factorial using `var product = 1` and a loop over `1..5`. What initial value would make every answer wrong?

<details>
<summary>Check your answer</summary>

Multiply product by each loop value, then print product. You get 24. Starting at zero would keep the product zero. An empty loop should leave product at 1.

</details>

## 13 Choose between recursion and iteration

Find the greatest common divisor of two nonnegative integers.

[Open 13_gcd.ulg](../../examples/learn/13_gcd.ulg)

```ulg
fn gcd(a: Int, b: Int) -> Int {
    if b == 0 {
        return a
    }
    return gcd(b, a % b)
}

fn main() {
    print(gcd(48, 18))
    print(gcd(7, 0))
}
```

**Run the example**

```text
ulang interpret examples/learn/13_gcd.ulg
```

**Expected output**

```output
6
7
```

A common divisor divides both inputs evenly. If a number divides a and b, it divides the remainder after taking whole multiples of b from a. That fact lets us replace the pair with b and the remainder without losing the greatest common divisor.

| a | b | Next step |
|---:|---:|---|
| 48 | 18 | 48 % 18 gives 12 |
| 18 | 12 | 18 % 12 gives 6 |
| 12 | 6 | 12 % 6 gives 0 |
| 6 | 0 | Return 6 |

Test for zero before computing the remainder. For positive b the new remainder is smaller than b, so the chain moves toward zero. Unlike factorial, each caller can return the recursive result directly. These calls still count toward the depth limit. With two zero arguments this implementation returns zero by convention.

A loop can hold the pair in two mutable locals. Compute the remainder before overwriting either value. Then assign the old second value to the first and the saved remainder to the second. Stop when the second becomes zero.

**Try it.** Trace `gcd(18, 48)`. What happens on the first call?

<details>
<summary>Check your answer</summary>

The first remainder is 18. The next call has the pair (48, 18), so the rest of the trace is identical. Compare [algorithms.ulg](../../examples/algorithms.ulg) for a loop-based version.

</details>

---

Previous · [Decisions and loops](02-control-flow.md)

Next · [Lists, arrays, records and grids](04-data.md)
