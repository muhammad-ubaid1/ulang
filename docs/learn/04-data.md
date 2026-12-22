# Part 4 · Lists, arrays, records and grids

[Course contents](../tutorial.md) · [Installation](../install.md) · [Handbook](../handbook.md)

Represent groups of values and decide when changes should be visible. Run the commands from the ULang repository root. Use a separate practice copy for your edits.

## 14 Build a list and total its entries

Keep several measurements under one name.

[Open 14_lists.ulg](../../examples/learn/14_lists.ulg)

```ulg
fn main() {
    var samples = [12, 8]
    samples.push(11)
    print(samples.len())
    print(samples[0])
    var total = 0
    for value in samples {
        total = total + value
    }
    print(total)
}
```

**Run the example**

```text
ulang interpret examples/learn/14_lists.ulg
```

**Expected output**

```output
3
12
31
```

The compiler sees two Int values between brackets and infers `List<Int>`. A list holds a variable number of elements of the same type. Push adds one element at the end. The length is now 3, while the largest valid index is 2.

| Index | 0 | 1 | 2 |
|---|---:|---:|---:|
| Value | 12 | 8 | 11 |

A position starts at zero. Use `samples[0]` for the first value. To visit all the values in order, the for loop can use the list directly. Its binding is an element rather than an index. If you need positions, use `for i in 0..samples.len()`.

Write `var samples: List<Int> = []` when starting empty. The annotation answers the question an empty literal leaves open. A single list cannot mix numbers and strings. To remove a specific element, `samples.remove(1)` returns 8 and moves 11 to position 1. A position outside the list traps with R004.

**Try it.** Change the first value to 20 with `samples[0] = 20` just after push. Predict the new length and sum.

<details>
<summary>Check your answer</summary>

The length stays 3 and the sum becomes 39. Assignment replaces a value in an existing slot. Push would add a new slot.

</details>

## 15 Count into a fixed array

Count how often each rating from one through three appears.

[Open 15_arrays.ulg](../../examples/learn/15_arrays.ulg)

```ulg
fn main() {
    var counts: [Int; 3] = [0, 0, 0]
    for rating in [2, 3, 2] {
        let slot = rating - 1
        counts[slot] = counts[slot] + 1
    }
    for count in counts {
        print(count)
    }
    print(counts[2])
}
```

**Run the example**

```text
ulang interpret examples/learn/15_arrays.ulg
```

**Expected output**

```output
0
2
1
1
```

The type `[Int; 3]` fixes the element type and length. The initializer must contain exactly three elements. The array can change entries because counts is a var. There is no push on a fixed array.

A user gives ratings beginning at 1. Arrays begin at 0. Subtract one once, store the result in slot, and use the same slot for reading and writing.

| Rating | Slot | Counts after the update |
|---:|---:|---|
| 2 | 1 | [0, 1, 0] |
| 3 | 2 | [0, 1, 1] |
| 2 | 1 | [0, 2, 1] |

The loop reports the counts for ratings 1, 2 and 3. The final print asks directly for the count of three-star ratings. A real survey can contain invalid ratings. Reject them before subtracting one, especially if the input might be the minimum Int.

**Try it.** Add 0 and 4 to the input. Put a guard at the start of the loop so only valid ratings change counts.

<details>
<summary>Check your answer</summary>

Use `if rating < 1 || rating > counts.len() { continue }`. Invalid ratings are ignored. All four output lines stay the same.

</details>

## 16 Copy a slice and change it

Extract a window of a list without changing the original.

[Open 16_slices.ulg](../../examples/learn/16_slices.ulg)

```ulg
fn main() {
    var prices = [10, 20, 30, 40]
    var middle = prices[1..3]
    middle[0] = 99
    print(prices[1])
    print(middle[0])
    print(middle.len())
    for price in prices {
        if price == 20 {
            prices.remove(0)
        }
    }
    print(prices.len())
}
```

**Run the example**

```text
ulang interpret examples/learn/16_slices.ulg
```

**Expected output**

```output
20
99
2
3
```

The expression `prices[1..3]` includes positions 1 and 2. Its end position 3 is excluded. `prices.slice(1, 3)` gives the same independent values. Changing the first item of middle leaves 20 at position 1 of prices. A slice of an array produces a List. A slice of Bytes produces Bytes.

Iteration takes a snapshot when the loop begins. The loop visits 10, 20, 30 and 40 in that order, even though removing the first element changes the source to [20, 30, 40]. That rule avoids having to guess which element will be visited after a deletion.

An empty interval with equal endpoints is valid, even at the length. A reversed interval, a negative endpoint or an end past the length traps. Copying large values in a tight loop can be expensive. Keep one snapshot if the same view is reused many times.

**Try it.** Use `prices[0..0]` instead. What must you change before running this version?

<details>
<summary>Check your answer</summary>

The result is empty. Remove the assignment and read of `middle[0]` or guard them with `if !middle.is_empty()`. The length will be zero.

</details>

## 17 Give related values a shape

Compare a pair of scores using a record and a tuple.

[Open 17_records.ulg](../../examples/learn/17_records.ulg)

```ulg
struct Player {
    name: String,
    score: Int
}

fn main() {
    var player = Player { name: "Ada", score: 7 }
    let original = player
    player.score = player.score + 2
    let scores = (original.score, player.score)
    print(player.name)
    print(scores.0)
    print(scores.1)
}
```

**Run the example**

```text
ulang interpret examples/learn/17_records.ulg
```

**Expected output**

```output
Ada
7
9
```

A list is useful for repeated values of one type. A record groups fields that describe a single thing. Player has a String name and an Int score. Supply each field once when constructing the value. A field label describes what the value means, so readers can understand `player.score` without memorizing a position.

The copy in original keeps score 7. Updating the field under player requires a mutable root. If player were declared with let, the update would be rejected. Ordinary assignment and argument passing also copy nested collections.

A tuple is a short group whose positions carry meaning. Here scores has type `(Int, Int)`. The labels `.0` and `.1` choose positions fixed in the source. Tuples may contain different types. They have between 2 and 12 entries. Prefer a named record when readers might mix up the positions.

**Try it.** Add a Bool field called active. Print the name only when the player is active.

<details>
<summary>Check your answer</summary>

Add `active: Bool` to the declaration and `active: true` to the initializer. Put `print(player.name)` inside `if player.active { ... }`. Remember the comma separating fields.

</details>

## 18 Traverse a grid with nested loops

Compute a separate sum for each row of a table.

[Open 18_grid.ulg](../../examples/learn/18_grid.ulg)

```ulg
fn main() {
    let grid = [[1, 2, 3], [4, 5, 6]]
    for row in grid {
        var sum = 0
        for cell in row {
            sum = sum + cell
        }
        print(sum)
    }
}
```

**Run the example**

```text
ulang interpret examples/learn/18_grid.ulg
```

**Expected output**

```output
6
15
```

The outer list holds two lists. Its type is `List<List<Int>>`. The first loop binds row to one list at a time. The second visits the cells in that row. The placement of sum decides what is accumulated.

| Row | Running total inside the inner loop | Printed |
|---|---|---:|
| [1, 2, 3] | 1, 3, 6 | 6 |
| [4, 5, 6] | 4, 9, 15 | 15 |

Each time the outer body begins, a new sum starts at zero. If sum were declared before the outer loop, the second line would instead be 21. If print moved inside the inner loop, you would get six lines.

Use `grid[1][2]` for the second row's third value. Both indices must be valid. Nested lists can have different row lengths, so use each row's own length when indexing. If a row is empty, its inner loop runs zero times and the printed sum is zero.

**Try it.** Change the example to compute one grand total. Where should the initialization and print go?

<details>
<summary>Check your answer</summary>

Move both outside the outer loop. Keep only the addition inside the inner loop. Expect 21. For a larger example see [matrix multiplication](../../examples/matrix.ulg).

</details>

---

Previous · [Functions and recursion](03-functions.md)

Next · [Option, stacks, queues, sets and maps](05-structures.md)
