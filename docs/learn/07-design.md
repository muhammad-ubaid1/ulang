# Part 7 · Enums, generics, linked lists and tests

[Course contents](../tutorial.md) · [Installation](../install.md) · [Handbook](../handbook.md)

Model possible states, reuse code across types, and test behavior. Run the commands from the ULang repository root. Use a separate practice copy for your edits.

## 29 Represent alternatives with an enum

Model a counter that accepts additions and resets.

[Open 29_enums.ulg](../../examples/learn/29_enums.ulg)

```ulg
enum Event { Add(Int), Reset }

fn apply(total: Int, event: Event) -> Int {
    match event {
        Add(n) => return total + n,
        Reset => return 0,
    }
}

fn main() {
    var total = 0
    for event in [Add(3), Add(2), Reset] {
        total = apply(total, event)
        print(total)
    }
}
```

**Run the example**

```text
ulang interpret examples/learn/29_enums.ulg
```

**Expected output**

```output
3
5
0
```

One Event is either Add carrying an Int or Reset carrying nothing. The tag tells the match which form the value has. Unlike a pair of loosely related variables, there is no unused amount to accidentally read during a reset.

Apply returns a fresh total. The caller chooses when to update its variable. The first two events take the total from 0 to 3 and then 5. The final event ignores the previous total and returns zero.

If you add a variant, every match must still cover the full set of possibilities. A final underscore can handle the remaining cases together. Naming each case explicitly lets the checker point out handling you forgot when the enum grows. A variant has zero or one payload. A tuple or record can hold several related fields.

**Try it.** Add `Double` to Event and place it before Reset in the input. Check the code once before adding the new arm.

<details>
<summary>Check your answer</summary>

The first check reports a missing case. Add `Double => return total * 2,`. The sequence becomes 3, 5, 10, 0.

</details>

## 30 Reuse code across types

Put two different kinds of data into the same kind of container.

[Open 30_generics.ulg](../../examples/learn/30_generics.ulg)

```ulg
struct Boxed<T> {
    value: T
}

fn unpack<T>(item: Boxed<T>) -> T {
    return item.value
}

fn main() {
    let number = Boxed<Int> { value: 7 }
    let message = Boxed<String> { value: "ready" }
    print(unpack<Int>(number))
    print(unpack<String>(message))
}
```

**Run the example**

```text
ulang interpret examples/learn/30_generics.ulg
```

**Expected output**

```output
7
ready
```

The T in angle brackets is a type parameter. Read `Boxed<Int>` as a Boxed whose value field has type Int. In the second construction the same field holds a String. The two concrete record types are distinct.

Read unpack as a promise. For any chosen T, give the function a Boxed of T and it will return a T. The function can read the field regardless of what T is. It cannot add 1 to that field because a valid T might be a String. ULang requires the explicit type argument at each generic invocation.

The compiler first checks the generic body under its declared assumptions. At a call it also checks that the supplied type argument agrees with the actual value. `unpack<Int>(message)` is rejected. The explicit angle brackets do not convert a String to an integer.

**Try it.** Create a box holding true and unpack it into a print statement.

<details>
<summary>Check your answer</summary>

Use `let flag = Boxed<Bool> { value: true }` and `print(unpack<Bool>(flag))`. The output gains a third line, true.

</details>

## 31 Link records with indices

Represent the next item using an optional position in a list.

[Open 31_linked_list.ulg](../../examples/learn/31_linked_list.ulg)

```ulg
struct Node {
    name: String,
    next: Option<Int>
}

fn main() {
    let lin = Node { name: "Lin", next: Some(2) }
    let ada = Node { name: "Ada", next: Some(0) }
    let sam = Node { name: "Sam", next: None }
    let nodes = [lin, ada, sam]
    var cursor: Option<Int> = Some(1)
    while true {
        match cursor {
            Some(i) => {
                let node = nodes[i]
                print(node.name)
                cursor = node.next
            },
            None => break,
        }
    }
}
```

**Run the example**

```text
ulang interpret examples/learn/31_linked_list.ulg
```

**Expected output**

```output
Ada
Lin
Sam
```

Storage order is Lin, Ada, Sam. Traversal starts from index 1, so the first printed name is Ada. The next field describes where to go after printing that node. None marks the end. There is no special negative integer to remember.

| Cursor before match | Name | Cursor after the step |
|---|---|---|
| Some(1) | Ada | Some(0) |
| Some(0) | Lin | Some(2) |
| Some(2) | Sam | None |
| None | End | Leave the loop |

This example owns a known, valid table. With external data, `nodes.get(i)` lets you detect an invalid position. A valid position can still create a cycle. Track visited indices in `Set<Int>` or stop after at most nodes.len() visits. Removing a list element shifts later indices. Avoid removal while these links are live unless you also repair the links.

Compare the generic [linked list](../../examples/linked_list.ulg) that builds a chain by inserting new heads, and [graph traversal](../../examples/graph.ulg) for more than one neighbor.

**Try it.** Start the cursor at Some(0). Which nodes remain reachable?

<details>
<summary>Check your answer</summary>

Lin points to Sam, and Sam ends the chain. Ada is still stored but is never visited.

</details>

## 32 Write tests before changing a rule

Protect the exact point at which a delivery fee becomes free.

[Open 32_tests.ulg](../../examples/learn/32_tests.ulg)

```ulg
fn delivery(subtotal: Int) -> Int {
    if subtotal >= 1000 {
        return 0
    }
    return 150
}

fn test_regular() {
    assert(delivery(999) == 150)
}

fn test_boundary() {
    assert(delivery(1000) == 0)
    assert(delivery(1001) == 0)
}

fn main() {
    print(delivery(750))
}
```

**Run the example**

```text
ulang interpret examples/learn/32_tests.ulg
```

**Expected output**

```output
150
```

Interpret runs main. The test command discovers parameterless Unit functions whose names start with test_ in the entry module. Run it explicitly.

```text
ulang test examples/learn/32_tests.ulg
```

Expect `ok test_regular` and `ok test_boundary` on separate lines. The test command does not automatically run main. The ordinary program does not automatically run the tests.

The policy charges 150 cents for orders under 1,000 cents and waives the charge at exactly 1,000. Tests cover one below, exactly at and one above the boundary. The expected values come directly from that policy. Recomputing the same condition in the tests could hide the same mistake in two places.

Make an intentional change in a practice copy. Replace `>=` with `>`. The source still type checks. Running the tests now reports R007 at the assertion for 1000. Restore the original operator and check that both tests pass. This is the difference between an accepted program and one that satisfies a requirement.

**Try it.** Change the policy to use 2,000 cents. Which test inputs should move with the rule?

<details>
<summary>Check your answer</summary>

Use 1999, 2000 and 2001 to keep testing the new boundary. Retain the earlier values as ordinary examples with their updated expected fees.

</details>

---

Previous · [Unicode, errors, input and files](06-io.md)

Next · [Trees and search structures](08-trees.md) · [Skip ahead to the basket calculator](../tutorial.md#build-a-shopping-list-calculator)
