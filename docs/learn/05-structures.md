# Part 5 · Option, stacks, queues, sets and maps

[Course contents](../tutorial.md) · [Installation](../install.md) · [Handbook](../handbook.md)

Choose a structure based on how you need to retrieve data. Run the commands from the ULang repository root. Use a separate practice copy for your edits.

## 19 Represent a missing value

Look up a position supplied by a caller without risking a bounds trap.

[Open 19_option.ulg](../../examples/learn/19_option.ulg)

```ulg
fn show_color(colors: List<String>, index: Int) {
    match colors.get(index) {
        Some(color) => print(color),
        None => print("no color"),
    }
}

fn main() {
    let colors = ["red", "blue"]
    show_color(colors, 1)
    show_color(colors, 2)
}
```

**Run the example**

```text
ulang interpret examples/learn/19_option.ulg
```

**Expected output**

```output
blue
no color
```

The index might be wrong. Bracket indexing assumes the position is valid. `get` makes absence something your code can handle. Here the result has type `Option<String>`. Either it contains a String wrapped in Some or it has the tag None.

A match examines its subject once and selects the matching arm. The first arm gives the payload the temporary name color. That name is available only in its arm. The second arm has no payload. Leaving out a possible case produces E215. The comma separates arms.

For short lookups `colors.get(index).unwrap_or("no color")` supplies a default. The default expression is evaluated even when Some is present. Use match if the alternative is expensive or has side effects. Use `is_some()` or `is_none()` if all you need is a Bool. To store absence explicitly, supply the type, for example `let missing: Option<String> = None`.

**Try it.** Call `show_color(colors, -1)`. What output do you expect? What if you use `colors[-1]` directly?

<details>
<summary>Check your answer</summary>

The get version prints no color. Direct indexing traps with R004. Use get when absence is a normal outcome.

</details>

## 20 Implement a stack

Undo actions in reverse order using push and pop.

[Open 20_stack.ulg](../../examples/learn/20_stack.ulg)

```ulg
fn main() {
    var history: List<String> = []
    history.push("first")
    history.push("second")
    history.push("third")
    while true {
        match history.pop() {
            Some(action) => print(action),
            None => break,
        }
    }
    print(history.is_empty())
}
```

**Run the example**

```text
ulang interpret examples/learn/20_stack.ulg
```

**Expected output**

```output
third
second
first
true
```

A stack returns the most recently added item first. Think of three edits to a document. Undoing the third edit reveals the state that followed the second. A list provides both operations at its end.

| Operation | Result | Remaining history |
|---|---|---|
| Push first, second, third | No returned value | first, second, third |
| Pop | Some(third) | first, second |
| Pop | Some(second) | first |
| Pop | Some(first) | empty |
| Pop | None | empty |

The loop condition is always true. The break in the None arm is its exit. Each successful pop shortens the list. The code makes one pop per iteration. Calling pop once to check and again to fetch would lose every other action.

Use this pattern for undo history and depth-first traversal. An empty stack is expected, so explicitly handle None.

**Try it.** Remove the three push statements. Does the program loop forever?

<details>
<summary>Check your answer</summary>

The first pop returns None, break leaves the loop and the only output is true.

</details>

## 21 Serve requests in arrival order

Implement a queue and compare its behavior with a stack.

[Open 21_queue.ulg](../../examples/learn/21_queue.ulg)

```ulg
fn main() {
    var waiting = ["Ada", "Lin"]
    waiting.push("Sam")
    while !waiting.is_empty() {
        let next = waiting.remove(0)
        print(next)
    }
}
```

**Run the example**

```text
ulang interpret examples/learn/21_queue.ulg
```

**Expected output**

```output
Ada
Lin
Sam
```

A queue returns the oldest pending item first. New arrivals go to the end with push. The next person is at position zero. Removing that position returns the value and moves every later item one slot toward the front.

Notice the guard on the while loop. Unlike pop, remove takes an index and traps when it is invalid. The nonempty test establishes that index zero exists. Nothing changes the list between the guard and remove.

For a handful of people this is easy to read. For a long queue, repeatedly moving all the later items can make the total work grow quadratically. An alternative keeps a head position and advances it. A bounded circular queue reuses space by wrapping positions at capacity. See [circular_queue.ulg](../../examples/circular_queue.ulg) once the simple version is clear.

**Try it.** Replace the removal with `waiting.pop().unwrap_or("empty")`. Which person is served first?

<details>
<summary>Check your answer</summary>

Sam. Removing from the end changes the ordering to a stack. The loop guard makes the fallback unnecessary here.

</details>

## 22 Keep only the first occurrence

Print each color once, preserving the order in which it appeared.

[Open 22_set.ulg](../../examples/learn/22_set.ulg)

```ulg
fn main() {
    var seen = Set<String>()
    for color in ["red", "blue", "red", "green", "blue"] {
        if seen.insert(color) {
            print(color)
        }
    }
    print(seen.len())
}
```

**Run the example**

```text
ulang interpret examples/learn/22_set.ulg
```

**Expected output**

```output
red
blue
green
3
```

A Set answers whether an element is present. `Set<String>()` creates an empty set of strings. Inserting a new color changes the set and returns true. Inserting a duplicate leaves the set alone and returns false. The if uses this returned Bool directly.

The insertion results are true, true, false, true, false. The three successful insertions explain both the printed order and the final length. To check membership without changing the set, use `seen.contains("red")`.

ULang preserves insertion order. Removing an item and inserting it again places it last. This version supports Int, Bool and String elements and uses linear searches. Prefer an array for small known integer slots. Use a set when membership is the question and you want one copy per distinct key.

**Try it.** After the loop, remove red, insert red again and iterate over seen. What is the order now?

<details>
<summary>Check your answer</summary>

Use `seen.remove("red")` then `seen.insert("red")`. Iteration gives blue, green, red.

</details>

## 23 Count values by key

Turn a sequence of orders into an ordered tally.

[Open 23_map.ulg](../../examples/learn/23_map.ulg)

```ulg
fn main() {
    var counts = Map<String, Int>()
    for order in ["tea", "cake", "tea", "tea"] {
        let previous = counts.get(order).unwrap_or(0)
        counts.insert(order, previous + 1)
    }
    for entry in counts {
        print(entry.0)
        print(entry.1)
    }
}
```

**Run the example**

```text
ulang interpret examples/learn/23_map.ulg
```

**Expected output**

```output
tea
3
cake
1
```

A Map associates a key with a value. Here each String identifies one product and its Int value holds the count. `get` gives an Option. The first time a product appears, None becomes zero through unwrap_or. Adding one and inserting the result either creates the entry or updates its count.

| Order | Previous count | Ordered entries after insertion |
|---|---:|---|
| tea | 0 | tea 1 |
| cake | 0 | tea 1, cake 1 |
| tea | 1 | tea 2, cake 1 |
| tea | 2 | tea 3, cake 1 |

Updating an existing key preserves its position. The second loop receives a snapshot of key and value pairs, each a tuple. Use `entry.0` for the name and `entry.1` for the count. Use `contains_key` for a membership test and `remove` to retrieve an optional old value while deleting the entry.

**Choosing a structure.** For ordered measurements with duplicates, use List. For one membership flag per distinct value, use Set. For a count or other data attached to each distinct key, use Map. For a fixed, small number of numeric slots, consider an array.

**Try it.** Count the words in `"tea   cake tea"` without writing a list literal.

<details>
<summary>Check your answer</summary>

Iterate over `"tea   cake tea".split_whitespace()`. The empty region between the spaces contributes no words. Expect tea 2 and cake 1.

</details>

---

Previous · [Lists, arrays, records and grids](04-data.md)

Next · [Unicode, errors, input and files](06-io.md)
