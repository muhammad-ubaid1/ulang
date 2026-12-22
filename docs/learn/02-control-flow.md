# Part 2 · Decisions and loops

[Course contents](../tutorial.md) · [Installation](../install.md) · [Handbook](../handbook.md)

Choose a branch, repeat an action, and trace a loop on paper. Run the commands from the ULang repository root. Use a separate practice copy for your edits.

## 05 Choose between two actions

Charge a customer only when there is enough money.

[Open 05_if_else.ulg](../../examples/learn/05_if_else.ulg)

```ulg
fn main() {
    var balance = 250
    let price = 200
    if balance >= price {
        balance = balance - price
        print("Ticket purchased")
    } else {
        print("Insufficient funds")
    }
    print(balance)
}
```

**Run the example**

```text
ulang interpret examples/learn/05_if_else.ulg
```

**Expected output**

```output
Ticket purchased
50
```

An `if` tests a Bool once. When the answer is true, execution enters the first block and skips the else block. When the answer is false, execution jumps to else. Both paths meet again at the last print. If nothing should happen on the false path, omit the entire else block.

| Starting balance | Test | Action | Ending balance |
|---:|---|---|---:|
| 250 | true | Subtract 200 | 50 |
| 200 | true | Subtract 200 | 0 |
| 199 | false | Leave balance alone | 199 |

Amounts are in cents. Notice the boundary at exactly 200. Changing `>=` to `>` would turn away a customer who has the exact price. Conditions must have type Bool. `if balance` is invalid even when the amount is positive.

The outer balance can be changed in either branch because it was declared with var. A new name declared inside a branch disappears when the branch ends. Keep braces even around a single statement. Do not put a semicolon between the closing brace and else.

**Try it.** Try a customer with 199 cents. What would go wrong if the subtraction moved below the entire conditional?

<details>
<summary>Check your answer</summary>

The message would say insufficient funds and the balance would still drop to −1. Keep updates inside the path where they are valid.

</details>

## 06 Classify with several branches

Choose one grade from a set of score bands.

[Open 06_else_if.ulg](../../examples/learn/06_else_if.ulg)

```ulg
fn main() {
    let score = 84
    if score < 0 || score > 100 {
        print("Invalid")
    } else if score >= 90 {
        print("A")
    } else if score >= 80 {
        print("B")
    } else if score >= 70 {
        print("C")
    } else {
        print("Retry")
    }
}
```

**Run the example**

```text
ulang interpret examples/learn/06_else_if.ulg
```

**Expected output**

```output
B
```

Read the branches from top to bottom. First reject scores outside the permitted interval. A score of 84 is valid. It fails the threshold of 90 and passes the threshold of 80. The chain ends there, even though 84 also exceeds 70.

Four independent `if` statements could produce several grades for one score. An `else if` chain makes the choices exclusive. For lower-bound tests, place the largest threshold first. The final else covers everything left, including zero.

A useful test strategy is to pick one value on each side of each boundary. Here, try −1, 0, 69, 70, 79, 80, 89, 90, 100 and 101. Check the rejected values as well as the letter grades.

**Try it.** Add an A+ band beginning at 95 and keep scores over 100 invalid.

<details>
<summary>Check your answer</summary>

Insert `else if score >= 95 { print("A+") }` between the invalid branch and the A branch. Check 94, 95 and 101.

</details>

## 07 Repeat while a condition holds

Count down from three and stop at zero.

[Open 07_while.ulg](../../examples/learn/07_while.ulg)

```ulg
fn main() {
    var remaining = 3
    while remaining > 0 {
        print(remaining)
        remaining = remaining - 1
    }
    print("Go!")
}
```

**Run the example**

```text
ulang interpret examples/learn/07_while.ulg
```

**Expected output**

```output
3
2
1
Go!
```

A loop is a block the program can execute repeatedly. `while` checks its condition before each pass. It needs a starting state, a condition for continuing and a way for the state to change.

| Check | Value before the body | Output | Value after the body |
|---|---:|---|---:|
| 1 | 3 | 3 | 2 |
| 2 | 2 | 2 | 1 |
| 3 | 1 | 1 | 0 |
| 4 | 0 | Leave the loop | 0 |

The last check performs no subtraction. The program continues with the greeting after the loop. Starting at zero or a negative value skips the body entirely.

If remaining never decreases, a positive starting value keeps the loop running. Use Ctrl+C in the terminal to interrupt a runaway practice program. When debugging, write down the variable that must change and check every route through the body.

**Try it.** Move the subtraction above the print. Keep the same starting value and condition.

<details>
<summary>Check your answer</summary>

The body still runs three times, but it now prints 2, 1, 0. The value used by print depends on the order of the statements.

</details>

## 08 Visit a range with for

Find the sum of the integers from 1 through 5.

[Open 08_for.ulg](../../examples/learn/08_for.ulg)

```ulg
fn main() {
    var total = 0
    for n in 1..6 {
        total = total + n
        print(total)
    }
}
```

**Run the example**

```text
ulang interpret examples/learn/08_for.ulg
```

**Expected output**

```output
1
3
6
10
15
```

The range `1..6` starts at 1 and ends just before 6. The loop supplies a fresh immutable n on every pass. The accumulated total lives outside the body so it survives from one pass to the next. The range supplies the next number automatically.

| n | Total before addition | Total after addition |
|---:|---:|---:|
| 1 | 0 | 1 |
| 2 | 1 | 3 |
| 3 | 3 | 6 |
| 4 | 6 | 10 |
| 5 | 10 | 15 |

If you only need the answer, move the print after the closing brace. Printing inside the loop is useful for seeing the running total. A range with equal endpoints is empty. A decreasing range such as `5..1` also produces no values. Use a decrementing while for a countdown.

**Try it.** Sum 1 through 100 and print only the result. Decide what the upper endpoint should be.

<details>
<summary>Check your answer</summary>

Use `1..101` and a single print after the loop. Expect 5050. One check is to pair 1 with 100, 2 with 99 and so on to get 50 pairs of 101.

</details>

## 09 Skip and stop with continue and break

Print only the odd numbers below seven.

[Open 09_loop_control.ulg](../../examples/learn/09_loop_control.ulg)

```ulg
fn main() {
    for n in 1..11 {
        if n == 7 {
            break
        }
        if n % 2 == 0 {
            continue
        }
        print(n)
    }
}
```

**Run the example**

```text
ulang interpret examples/learn/09_loop_control.ulg
```

**Expected output**

```output
1
3
5
```

At 1, both conditions fail, so print runs. At 2, the remainder is zero. `continue` skips the rest of this pass and the range supplies 3. At 7, `break` ends the entire loop. Even though the range extends through 10, the loop never visits 8.

Use continue to reject an item while leaving later items eligible. Use break when further work is unnecessary. In a nested loop each affects only the nearest enclosing loop. A continue in a while returns to the condition. Update a manual counter before any path that might skip the update.

This loop makes two decisions per item. Trace each one separately before combining conditions. Moving the break below print would let 7 appear.

**Try it.** Change the stopping value to 8. What happens if the even-number continue is checked first?

<details>
<summary>Check your answer</summary>

With break first, the output ends at 7. With continue first, 8 is skipped before the stop check and 9 is printed too.

</details>

---

Previous · [Hello World, variables and expressions](01-first-program.md)

Next · [Functions and recursion](03-functions.md)
