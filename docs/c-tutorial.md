# ULang for C programmers

[Installation](install.md) · [Language handbook](handbook.md) · [Beginner course](tutorial.md) · [Reference grammar](grammar.ebnf)

This guide assumes you have written C functions, passed arrays by pointer and worked with structs and files. It takes ten complete C11 programs and rebuilds them in ULang. The examples keep a small observable contract so you can check the port as you go. The hard parts of a port are deciding what should happen at a boundary, who can update a value, and how callers learn about failure.

Use the guide in order for a first port. If you already have a C program, start with the row that describes its most important representation. Finish with the project workshop and the migration checklist.

## Contents

1. [Entry points, printing and the build model](#1-entry-points-printing-and-the-build-model)
2. [Conditions, control flow and tests](#2-conditions-control-flow-and-tests)
3. [Integer promotions, narrowing and wrapping](#3-integer-promotions-narrowing-and-wrapping)
4. [Arrays, pointers, lengths and optional results](#4-arrays-pointers-lengths-and-optional-results)
5. [Struct updates, aliasing and lifetime](#5-struct-updates-aliasing-and-lifetime)
6. [String boundaries, embedded NUL and UTF-8](#6-string-boundaries-embedded-nul-and-utf-8)
7. [Replace a tagged union with an enum](#7-replace-a-tagged-union-with-an-enum)
8. [Turn a pointer chain into an indexed graph](#8-turn-a-pointer-chain-into-an-indexed-graph)
9. [Return multiple values and replace type-specific helpers](#9-return-multiple-values-and-replace-type-specific-helpers)
10. [Port a file-processing utility](#10-port-a-file-processing-utility)
11. [Workshop on functions, copying and modules](#11-workshop-on-functions-copying-and-modules)
12. [Compatibility boundaries and port review](#12-compatibility-boundaries-and-port-review)

## Set up a comparison directory

Install ULang and a C compiler if you want to compile both halves. Use a new, empty directory for the exercises. Save each listing under the filename in its first comment. Keep the source in UTF-8. For the first comparison on Linux run

```sh
cc -std=c11 -Wall -Wextra -Werror -O2 hello.c -o hello-c
./hello-c
ulang check hello.ulg
ulang interpret hello.ulg
ulang build hello.ulg -o hello-ulg --release
./hello-ulg
```

On Windows use a Developer PowerShell for Visual Studio for the C command and a stable MSVC Rust toolchain for ULang. The following commands use distinct output names to avoid overwriting the other executable.

```powershell
cl /nologo /std:c11 /W4 /O2 hello.c /Fe:hello-c.exe
.\hello-c.exe
ulang check hello.ulg
ulang interpret hello.ulg
ulang build hello.ulg -o hello-ulg.exe --release
.\hello-ulg.exe
```

Repeat with each base name. The last pair also takes a filename. Linux verification builds all ten C programs using cc. On both target systems the ULang listings run through the interpreter and both native optimization modes. Test a target C toolchain separately when platform-specific I/O or CRT behavior matters.

## Translation desk

| Familiar C construct | ULang starting point | Decision to make |
|---|---|---|
| `int main(int argc, char **argv)` | `fn main()` and `args()` | Executable name, Unicode and exit status |
| `const int x = expression` | `let x = expression` | Runtime binding or compile-time scalar constant |
| `int64_t total = 0` | `var total: Int = 0` | Does it need later updates? |
| `static` at file scope | Private declaration | Which names need pub? |
| `#define` for a numeric constant | `const LIMIT = 100` | Scalar constant evaluation can fail during checking |
| Header prototype | Function declaration with typed parameters | Forward calls are permitted |
| `NULL` as missing data | `Option<T>` | Absence or a failure with a reason? |
| Return code and out parameter | `Result<T,E>` | Which errors can the caller handle? |
| `size_t` index | Int | Handle negative and oversized input |
| `char *` | String or Bytes | Text encoding, length and mutability |
| `struct` with pointer fields | Owned fields or table indices | Preserve shared identity only where intended |
| `enum` with a separate payload | Enum with variant payloads | Define each permitted case |
| `void *` plus element size | Generic function or record | Supply type arguments at the call site |
| Header and source files | `import`, `pub`, qualified references | Keep dependency graph acyclic |
| Manual destructor and goto cleanup | Automatic value cleanup and Result propagation | Preserve required external actions on every exit |

## 1 Entry points, printing and the build model

Build a one-line program before porting a library. This establishes the entry point, host toolchain, output convention and executable naming.

**C11**

```c
// hello.c
#include <stdio.h>

int main(void) {
    puts("Hello, World!");
    return 0;
}
```

**ULang**

```ulang
// hello.ulg
fn main() {
    print("Hello, World!")
}
```

**Expected output from each program**

```text
Hello, World!
```

### What the compiler does

The C translation unit includes a declaration for puts. Your C compiler turns the translation unit into an object and the linker joins it with runtime startup and library code. In ULang, print is a language statement available without a header. The compiler checks all declarations, resolves names and assigns types before either engine runs. The interpreter walks checked code. The native path emits safe Rust, invokes rustc and the host linker, then publishes the executable. A built program runs without a separate ULang interpreter.

A ULang main has no process parameters and returns Unit. A normal return gives process status 0. Use `args()` to read arguments. You cannot translate `return EXIT_FAILURE` inside main by returning an Int. A handled Err followed by a normal return also exits successfully. If a calling shell relies on domain-specific status codes, this is a real porting constraint.

`print` always writes a newline. Numeric display follows the language rules and Bool prints lowercase. A String containing percent signs is just data. There is no format string, varargs, field width or output-stream parameter. For a protocol requiring byte-exact records, write a fixture before assuming one print per field is acceptable.

**Experiment.** Save a Rust export with `ulang build hello.ulg -o hello-ulg --emit-rust hello.generated.rs`. Look for the checked runtime helpers and entry wrapper. The generated identifiers are implementation details. Editing the export will not change the .ulg source or subsequent builds.

## 2 Conditions, control flow and tests

Assume a delivery fee of 150 cents for a subtotal below 1,000 cents and zero otherwise. Exercise one value on each side of the exact threshold. Keeping prices in integer cents avoids introducing floating-point rounding into the comparison.

**C11**

```c
// fee.c
#include <inttypes.h>
#include <stdio.h>

static int64_t delivery(int64_t cents) {
    if (cents >= 1000) {
        return 0;
    }
    return 150;
}

int main(void) {
    const int64_t cases[] = {999, 1000, 1001};
    for (size_t i = 0; i < sizeof cases / sizeof cases[0]; ++i) {
        printf("%" PRId64 "\n", delivery(cases[i]));
    }
    return 0;
}
```

**ULang**

```ulang
// fee.ulg
fn delivery(cents: Int) -> Int {
    if cents >= 1000 {
        return 0
    }
    return 150
}

fn main() {
    for cents in [999, 1000, 1001] {
        print(delivery(cents))
    }
}
```

**Expected output from each program**

```text
150
0
0
```

### How a loop changes shape

In the C main, `sizeof cases` measures the complete array because the declaration is visible there. Divide by the first element's size for the element count. Passing that array to a function as a pointer would discard this information. The ULang bracket literal infers `List<Int>`. The loop visits each value from a snapshot. Index arithmetic adds nothing to this particular calculation.

Translate `for (i = 0; i < n; ++i)` to `for i in 0..n` when n is fixed for the traversal. The upper endpoint is excluded and evaluated once. A C loop that recomputes n or modifies i in the body has different behavior. Use a while with an explicit counter when the next index depends on a previous value. In C, continue in a for loop still executes the increment expression. In a ULang while, continue goes directly to the condition. Moving the increment below a continue can create an infinite loop.

### Conditions and expression sequencing

ULang conditions require Bool. Spell a nonzero test `n != 0`, a text check `!s.is_empty()` and an optional-value check `item.is_some()`. C's assignment-in-condition idiom needs two statements or a match. There is no postincrement, ternary expression or switch fallthrough. Use braces, make intermediate state changes explicit and put a returned expression on the same line as return.

Both languages short-circuit logical AND and OR. ULang also specifies left-to-right evaluation of operands and function arguments. C does not generally specify which function argument runs first. If two arguments update shared state, first make the desired order explicit in the C code. Undefined or unspecified behavior is a poor test oracle.

**Boundary test.** Change `>=` to `>`. The second answer changes from 0 to 150. See [the executable test version](../examples/learn/32_tests.ulg) for a regression that catches precisely that mistake.

## 3 Integer promotions, narrowing and wrapping

Add the unsigned bytes 250 and 10. The calculation needs two answers, the full mathematical sum and its low eight bits. The difference is easy to hide in a C assignment.

**C11**

```c
// octets.c
#include <stdint.h>
#include <stdio.h>

int main(void) {
    uint8_t a = 250, b = 10;
    int wide = a + b;
    uint8_t wrapped = (uint8_t)wide;
    printf("%d\n%u\n%u\n", wide, (unsigned)wrapped,
           (unsigned)(wrapped & 0x0fu));
    return 0;
}
```

**ULang**

```ulang
// octets.ulg
fn main() {
    let a = 250u8
    let b = 10u8
    let wide = Int(a) + Int(b)
    let wrapped = wrapping_add(a, b)
    print(wide)
    print(wrapped)
    print(bit_and(wrapped, 15u8))
}
```

**Expected output from each program**

```text
260
4
4
```

### Where the extra bits went

In this C example the two bytes promote to int, which can represent every uint8_t value. Addition yields 260. Conversion to the unsigned eight-bit type reduces the value modulo 256. The portable guarantee for conversion to an unsigned type does not make ordinary signed overflow safe. A direct ULang `a + b` uses u8 arithmetic and traps with R001 here. Widen both operands **before** addition to keep 260. Wrapping_add expresses the modulo result. The last line applies a low-nibble mask written in decimal because ULang source has no hexadecimal integer tokens.

| Intention | ULang operation | Boundary to test |
|---|---|---|
| Compute a wider sum | `Int(a) + Int(b)` | Maximum input values |
| Reject a narrowing error | `to_u8(wide)` and match the Result | 255 and 256 |
| Require a value to fit | `u8(wide)` | R008 on 260 |
| Compute modulo the width | `wrapping_add`, `wrapping_sub`, `wrapping_mul` | 255u8 plus 1u8 gives 0 |
| Combine flags | `bit_or`, `bit_and`, `bit_xor`, `bit_not` | Mask must have the same type |
| Shift by a count | `shl(value, count)`, `shr(value, count)` | Int count from 0 through width minus 1 |

C int, long, size_t and ptrdiff_t depend on the platform. Windows x64 uses a 32-bit long. Common Linux x86-64 environments use a 64-bit long. Select a ULang type from the required value range or file format. ULang Int means i64 on both. Keep counts in Int when using collection APIs and check conversions of unsigned file lengths.

### Arithmetic failure policy

Integer division and remainder truncate toward zero in the usual representable cases. Both minimum signed value divided by −1 and the corresponding remainder trap in ULang. Check both before executing an expression that must return a recoverable error. See [divide.ulg](../examples/divide.ulg). A zero divisor traps with R002. Shift counts never silently wrap. Negative counts and counts equal to the width trap with R009. Signed right shift sign extends. Left shift discards high bits.

Float uses binary64. Integer conversion truncates the fractional part before the range check. NaN and infinity fail conversion to integers. Keep identifiers above 2⁵³ in integer form. In a port from C float, wider intermediates can change rounding. Write tests near comparison thresholds and check signed zero if your output is consumed as text.

## 4 Arrays, pointers, lengths and optional results

An ordinary C interface uses a pointer, a count, an index and a caller-provided output slot. Write down the conditions for reading and writing each address before replacing that interface.

**C11**

```c
// bounds.c
#include <inttypes.h>
#include <stdbool.h>
#include <stdio.h>

static bool at(const int64_t *data, size_t len, size_t i, int64_t *out) {
    if (i >= len) {
        return false;
    }
    *out = data[i];
    return true;
}

int main(void) {
    const int64_t data[] = {10, 20};
    const size_t len = sizeof data / sizeof data[0];
    for (size_t i = 1; i <= 2; ++i) {
        int64_t value;
        if (at(data, len, i, &value)) {
            printf("%" PRId64 "\n", value);
        } else {
            puts("missing");
        }
    }
    return 0;
}
```

**ULang**

```ulang
// bounds.ulg
fn main() {
    let data: [Int; 2] = [10, 20]
    for i in 1..3 {
        match data.get(i) {
            Some(value) => print(value),
            None => print("missing"),
        }
    }
}
```

**Expected output from each program**

```text
20
missing
```

### Move the contract into the type

The C caller must guarantee that data covers len elements and that out points to a writable object on the success path. It must also respect the Boolean result before reading value. If the supplied length is wrong, the test inside at cannot discover the true allocation size. In ULang the container supplies its own length. The return type of get is Option<Int>. There is no independent output slot to read accidentally.

Choose `data[i]` when a failed index demonstrates a broken invariant and should stop execution. Choose `data.get(i)` when the index comes from user input or an unsuccessful search. A negative Int yields None from get and R004 from indexing. There is no unsigned conversion of −1 into a massive size_t index.

| C representation | Candidate ULang representation | What changes |
|---|---|---|
| `int64_t x[2]` | `[Int; 2]` | Length participates in the type. |
| Growable buffer with size and capacity | `List<Int>` | Automatic storage management. No reserve or raw capacity interface. |
| `ptr + start` and a count | `data[start..end]` | Independent slice with checked half-open bounds. |
| Optional element pointer | `Option<T>` | A contained value is a copy. |
| Pointer and output size for bytes | `Bytes` | Byte values are Int in 0 through 255. There is no C layout promise. |

The return of get can be handled with a match or with `unwrap_or(default)`. The default expression is evaluated eagerly. A C conditional expression evaluates only its selected operand. Use a match when the fallback performs I/O or expensive work.

**Exercise.** Extend the loop through index 3, then try `data.get(-1)` separately. Both invalid queries should take the missing branch. Test the zero-length array case by declaring `let empty: [Int; 0] = []`.

## 5 Struct updates, aliasing and lifetime

A caller needs both the previous value and the new one. Decide which copy the C helper can modify. Preserve the two observable results when rewriting the API.

**C11**

```c
// update.c
#include <inttypes.h>
#include <stdio.h>

struct Counter { int64_t value; };

static void increment(struct Counter *c, int64_t delta) {
    c->value += delta;
}

int main(void) {
    struct Counter old = {7};
    struct Counter current = old;
    increment(&current, 2);
    printf("%" PRId64 "\n%" PRId64 "\n", old.value, current.value);
    return 0;
}
```

**ULang**

```ulang
// update.ulg
struct Counter {
    value: Int
}

fn increment(c: Counter, delta: Int) -> Counter {
    var next = c
    next.value = next.value + delta
    return next
}

fn main() {
    let old = Counter { value: 7 }
    let current = increment(old, 2)
    print(old.value)
    print(current.value)
}
```

**Expected output from each program**

```text
7
9
```

### Who owns the change?

In C a function accepting `struct Counter *` can update a caller's object. The previous value survives here because main made a separate struct copy. If a struct contains a pointer, copying that struct copies the address. The pointed-to storage remains shared. A ULang record containing a list has independent value semantics for the list as well. Updating a copy cannot change the original through an alias.

The ULang parameter c is immutable. Make a local mutable value, update it and return it. To update an existing mutable binding at a call site, write `counter = increment(counter, 2)`. Forgetting the assignment discards an ordinary returned Counter. A standalone Result, in contrast, must be handled. For two logically related outputs, return a tuple or a record.

### Porting storage management

1. Identify every owner in the C version. Mark borrowed readers, mutation through pointers, shared caches and functions that release the storage.
2. Replace each owned buffer with a value container. Keep one authoritative mutable binding for state that must evolve.
3. Decide which aliases deliberately shared updates. When several entities need the same changing item, store it once in a collection and pass its index. Validate the index before use.
4. Remove malloc, realloc and free from the algorithm. A ULang program cannot call them directly. A file read or parse can return Err, while host memory exhaustion has no general recoverable Result.
5. Test both independence and update visibility. A successful compilation does not show that callers retained the returned state.

### Cost of a direct translation

A function that receives an entire list for every element may copy it repeatedly. Snapshot iteration also has a cost. Prefer one pass inside a single function where practical. Native code can avoid copies for some directly named sequence accesses. General deep copies and complex index expressions still matter. Benchmark before concluding that a pointer-based design and its value-based port have similar throughput.

## 6 String boundaries, embedded NUL and UTF-8

The sample contains the four bytes `41 00 CF 80` in hexadecimal. It includes an interior zero and a two-byte scalar. Preserve all four bytes.

**C11**

```c
// text.c
#include <stdio.h>

int main(void) {
    /* A, an interior zero, then the two UTF-8 bytes for pi. */
    const unsigned char data[] = {65, 0, 207, 128};
    const size_t length = sizeof data;
    size_t starts = 0;
    /* Count only for this known-valid UTF-8 input. */
    for (size_t i = 0; i < length; ++i) {
        if ((data[i] & 0xc0u) != 0x80u) {
            ++starts;
        }
    }
    printf("%zu\n%zu\n%u\n", length, starts, (unsigned)data[1]);
    return 0;
}
```

**ULang**

```ulang
// text.ulg
fn main() {
    let text = "A\0π"
    let data = text.bytes()
    print(text.byte_len())
    print(text.scalar_count())
    print(data[1])
}
```

**Expected output from each program**

```text
4
3
0
```

### Four quantities that look like length

The C byte array occupies four elements. Treating the same data as a NUL-terminated C string would expose only the initial A to strlen. The ULang String stores all four UTF-8 bytes. Its three scalar values are A, zero and π. The number of user-perceived characters can differ again when combining marks or emoji sequences are present. Count the unit required by the interface.

The C loop merely counts non-continuation bytes in **known-valid** UTF-8. It is not a decoder or validator. For untrusted octets use ULang `decode_utf8(bytes)` and handle Err. With `b"\xff"` the result is invalid UTF-8. Reading a String through read_text already validates UTF-8. There is no unchecked conversion of arbitrary bytes to String.

| Common C task | ULang approach | Detail |
|---|---|---|
| Compare text content | `left == right` | Exact UTF-8 equality, no implicit Unicode normalization |
| Concatenate text | `left + right` | Produces another String. Repeated concatenation can copy prefixes. |
| Scan characters | `for c in text` | Each c is a one-scalar String. |
| Inspect encoded bytes | `let bytes = text.bytes()` | Index bytes only after checking positions. |
| Split words | `text.split_whitespace()` | Handles Unicode whitespace and drops empty runs. No mutation like strtok. |
| Carry interior zeros | String or Bytes | String still requires UTF-8. Host file names reject embedded NUL. |

A C structure serialized with fwrite may contain padding, native byte order and platform-sized fields. Reconstruct a documented wire format explicitly. For example, after checking that two bytes exist, `shl(data[0], 8) + data[1]` interprets them as a big-endian unsigned 16-bit quantity held in Int. Verify `[1, 2]` gives 258. There is no supported equivalent of casting a byte slice to a struct pointer.

## 7 Replace a tagged union with an enum

An event stream adds two amounts and then resets the counter. The C representation separates the discriminator from the storage. The ULang type describes which payload belongs to each case.

**C11**

```c
// event.c
#include <stdio.h>

enum Kind { ADD, RESET };
struct Event {
    enum Kind kind;
    union { int amount; } data;
};

int main(void) {
    const struct Event events[] = {
        {ADD, {.amount = 2}}, {ADD, {.amount = 5}}, {RESET, {0}}
    };
    int total = 0;
    for (size_t i = 0; i < 3; ++i) {
        switch (events[i].kind) {
        case ADD: total += events[i].data.amount; break;
        case RESET: total = 0; break;
        }
        printf("%d\n", total);
    }
    return 0;
}
```

**ULang**

```ulang
// event.ulg
enum Event { Add(Int), Reset }

fn main() {
    var total = 0
    for event in [Add(2), Add(5), Reset] {
        match event {
            Add(amount) => total = total + amount,
            Reset => total = 0,
        }
        print(total)
    }
}
```

**Expected output from each program**

```text
2
7
0
```

### Make invalid states harder to represent

A C enum provides integral names. A union provides overlapping storage. Correctness depends on the convention connecting the kind field to the active member of data. The reset initializer has a dummy payload even though the program never reads it. The ULang declaration gives Add an Int and gives Reset no payload. A match binds amount only when that value exists.

A C switch can use fallthrough. ULang matches a single arm. There is no need for a break after each arm. In fact, a break inside a match nested in a loop leaves that loop. If several cases share code, put it in a helper or after the match. A block arm can contain several statements.

**Maintenance exercise.** Add an event called SetTo carrying an Int. Without an additional match arm the ULang checker reports E215. Handle it with `SetTo(value) => total = value,`. A final wildcard arm would accept the new case silently. Prefer explicit arms for protocols that should force every consumer to change when the protocol grows.

Only one payload is supported per variant. Use a tuple for a compact pair or a named record for a larger message. Keep protocol numbers separate from the enum definition. ULang provides no exposed tag layout, numeric discriminants, union reinterpretation or stable binary ABI.

## 8 Turn a pointer chain into an indexed graph

Walk a three-node chain from the first item to its end. The records are deliberately small. The important choice is how a node identifies the next node.

**C11**

```c
// chain.c
#include <stdio.h>

struct Node {
    int value;
    const struct Node *next;
};

int main(void) {
    const struct Node c = {30, NULL};
    const struct Node b = {20, &c};
    const struct Node a = {10, &b};
    for (const struct Node *p = &a; p != NULL; p = p->next) {
        printf("%d\n", p->value);
    }
    return 0;
}
```

**ULang**

```ulang
// chain.ulg
struct Node {
    value: Int,
    next: Option<Int>
}

fn main() {
    let a = Node { value: 10, next: Some(1) }
    let b = Node { value: 20, next: Some(2) }
    let c = Node { value: 30, next: None }
    let nodes = [a, b, c]
    var seen = Set<Int>()
    var cursor: Option<Int> = Some(0)
    while true {
        match cursor {
            None => break,
            Some(i) => {
                if !seen.insert(i) {
                    print("cycle")
                    break
                }
                match nodes.get(i) {
                    None => {
                        print("bad link")
                        break
                    },
                    Some(node) => {
                        print(node.value)
                        cursor = node.next
                    },
                }
            },
        }
    }
}
```

**Expected output from each program**

```text
10
20
30
```

### Beyond one next pointer

Try the [binary traversal](learn/08-trees.md#34-traverse-a-binary-tree-in-order)
after the chain example. A C node with two nullable child pointers becomes
a record with two `Option<Int>` links into the same list. Reallocating
storage during append leaves row numbers usable. Removing a row shifts later
positions, so rebuild incoming links or keep a vacant slot. Reusing a slot
can silently redirect an old link even if the index is in bounds.

For a graph, put the outgoing IDs into a list at each vertex. The
[BFS lesson](learn/09-graphs.md#40-measure-directed-distances-with-bfs)
checks all IDs before traversal, including unreachable rows. In C you might
use a pointer to shared mutable state for the visit flags. Here the search
owns a local list of distances and returns it. A distance of −1 marks an
unvisited vertex. Cycles share an ID rather than copies of the full vertex.

### Replace address identity deliberately

The C list is valid while all three automatic objects remain alive. Its links are addresses. The ULang list owns the records in one table. A link identifies a logical slot. The cursor begins at slot 0, and None takes the place of a null terminator. The next field is just data and has no ownership effect on a second record.

The ULang traversal checks two conditions that the three-node C fixture assumes. A repeated index signals a cycle. An absent position signals a broken link. A valid index alone cannot prove that the chain terminates. During each pass the set records the slot before following the next link. The inner break leaves the enclosing while.

| Change to the last link | Expected final behavior |
|---|---|
| `None` | End after 30 |
| `Some(0)` | Print cycle after 30 |
| `Some(90)` | Print bad link after 30 |

The stored order matters. Removing slot 1 shifts later positions, so a previously valid link can silently identify a different node. An append-only table works when nodes never disappear. If you must delete records, consider a `List<Option<Node>>` with empty slots and a policy for stale identifiers. A slot number alone cannot distinguish an old occupant from its replacement. When reuse matters, include a generation counter in the identifier and validate both parts.

This representation is suitable for graphs whose edges use stable indices. It does not make lookup in the visited set constant time. ULang currently implements ordered sets and maps with linear scans. For dense small indices a fixed array of Bool flags may be a better choice. The [graph example](../examples/graph.ulg) is a useful next comparison.

## 9 Return multiple values and replace type-specific helpers

Return a pair in reverse order. The C example specializes the helper for two int fields. The ULang function can also exchange two fields of different types.

**C11**

```c
// pair.c
#include <stdio.h>

struct Pair { int left, right; };

static struct Pair reverse(struct Pair p) {
    return (struct Pair){p.right, p.left};
}

int main(void) {
    struct Pair result = reverse((struct Pair){4, 9});
    printf("%d\n%d\n", result.left, result.right);
    return 0;
}
```

**ULang**

```ulang
// pair.ulg
fn reverse<A, B>(p: (A, B)) -> (B, A) {
    return (p.1, p.0)
}

fn main() {
    let result = reverse<Int, Int>((4, 9))
    print(result.0)
    print(result.1)
}
```

**Expected output from each program**

```text
9
4
```

### Replace macros and output pointers

A pair of same-typed integers makes the result easy to check. The ULang version also accepts `reverse<String, Int>(("key", 7))`, whose result has type `(Int, String)`. Type arguments are explicit. Tuple positions are fixed in the source, and the compiler knows the type of each returned field.

C code might solve a related problem with a macro, a void pointer plus element size, or separate helpers for each type. A generic ULang function is type checked for arbitrary arguments. It can copy, return and compare values as permitted by the type system. It cannot assume that a parameter supports multiplication or a particular field. Write an operation specialized for the concrete type when it needs such behavior.

C macros can evaluate an argument expression multiple times. A regular function call evaluates each argument once. If the original used a macro with effects, record when those effects occurred before choosing the new structure. Macros that assemble identifiers or emit declarations do not have a direct language equivalent.

### Recursion and stack budgets

ULang supports direct and mutual recursion, with forward references. The runtime permits 64 active calls including main. Tail-position calls count. A C traversal that works for thousands of nodes can encounter R003 after porting. Prefer a while loop, a list used as an explicit work stack, or a bounded queue. A long list can be processed with a constant number of active function calls. The data itself remains subject to resource limits. See [the factorial trace](learn/03-functions.md) and [stack example](../examples/learn/20_stack.ulg).

## 10 Port a file-processing utility

Build a report that reads a filename and prints a sum. Accept nonnegative decimal amounts separated by ASCII whitespace. The running total must stay at or below 1,000,000. For this comparison use a small ordinary file, tokens of at most 62 bytes, no embedded NUL, and amounts that fit a signed 64-bit integer. Create `orders.txt` with `2  5` on the first line and `8` on the next. Pass the file as the single argument to both programs.

**C11**

```c
// report.c
#include <errno.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(int argc, char **argv) {
    if (argc != 2) {
        puts("usage: report FILE");
        return 0;
    }
    FILE *in = fopen(argv[1], "rb");
    if (in == NULL) {
        puts(errno == ENOENT ? "file not found" : "file error");
        return 0;
    }
    char token[64];
    int64_t total = 0;
    const char *error = NULL;
    while (fscanf(in, "%63s", token) == 1) {
        if (strlen(token) == sizeof token - 1) {
            error = "token too long";
            break;
        }
        errno = 0;
        char *end;
        intmax_t n = strtoimax(token, &end, 10);
        if (end == token || *end || errno == ERANGE) {
            error = "invalid Int";
            break;
        }
        if (n < 0 || n > 1000000 - total) {
            error = "out of range";
            break;
        }
        total += n;
    }
    if (ferror(in)) {
        error = "file error";
    }
    if (fclose(in) != 0) {
        error = "file error";
    }
    if (error) {
        puts(error);
    } else {
        printf("%" PRId64 "\n", total);
    }
    return 0;
}
```

**ULang**

```ulang
// report.ulg
fn total(path: String) -> Result<Int, String> {
    let text = read_text(path)?
    var sum = 0
    for word in text.split_whitespace() {
        let amount = parse_int(word)?
        if amount < 0 || amount > 1000000 - sum {
            return Err("out of range")
        }
        sum = sum + amount
    }
    return Ok(sum)
}

fn main() {
    let a = args()
    if a.len() != 1 {
        print("usage: report FILE")
        return
    }
    match total(a[0]) {
        Ok(sum) => print(sum),
        Err(reason) => print(reason),
    }
}
```

**Expected output from each program**

```text
15
```

### Run the port

On Linux, in the directory containing your copies of both programs, use

```sh
printf '2  5\n8\n' > orders.txt
cc -std=c11 -Wall -Wextra -Werror -O2 report.c -o report-c
./report-c orders.txt
ulang interpret report.ulg -- orders.txt
ulang build report.ulg --release -o report-ulg
./report-ulg orders.txt
```

In Windows PowerShell use an ASCII file for this comparison.

```powershell
@('2  5','8') | Set-Content -Encoding ascii orders.txt
ulang run report.ulg -- orders.txt
ulang build report.ulg --release -o report-ulg.exe
.\report-ulg.exe orders.txt
```

### Follow one successful run

1. The C argc includes the executable. Therefore the C check expects two entries and the filename is argv[1]. ULang excludes the executable. It expects one entry at index zero.
2. The C version opens the stream, converts each token in turn, tracks the stream error indicator and closes the handle. The ULang helper reads the entire file as validated UTF-8. The first question mark returns a read error to main immediately.
3. The ULang loop sees three text values. Each parse returns a Result. The second question mark unpacks a valid amount or stops at the first invalid token.
4. The guard compares amount against the remaining budget **before** adding it. The running sum begins at zero, and accepted steps keep it from going negative or above the maximum. This proves the subtraction and addition in this loop stay representable.
5. The amounts take the subtotal from zero to 2, then 7, then 15. The caller receives Ok(15) and prints one line. No partial sum is printed on a failure.

### Define the input domain before claiming equivalence

The C example uses C11 syntax on a POSIX host with ENOENT. It accepts bounded ASCII tokens from an ordinary text file. The field width prevents a buffer overrun and the length test rejects a full token buffer. The C implementation streams the file. The ULang implementation buffers a String and a list of words. Large files may exhaust memory. A program that needs a bounded-memory streaming file parser cannot use read_text as a drop-in substitute.

C strtoimax accepts a prefix unless the caller checks the end pointer. ULang parse_int requires a valid complete signed decimal number after trimming. The C locale and Unicode whitespace rules can differ. The comparative fixture deliberately avoids such differences. ULang rejects invalid UTF-8 input and integer text outside the Int range. For exact compatibility with an existing parser, add fixtures for empty input, leading signs, leading zeros, long tokens, embedded NULs, line endings and non-ASCII text.

| Input or invocation | ULang output | Reason |
|---|---|---|
| Empty file | `0` | Loop has no words |
| `2  5` and `8` | `15` | All tokens accepted |
| `-1` | `out of range` | Valid signed number, invalid policy |
| `oops` | `invalid Int` | Parse failure |
| `1000001` | `out of range` | Over the maximum |
| Missing path | `file not found` | Read failed |
| Missing argument | `usage: report FILE` | Main rejects the invocation |

### Write results safely

If you extend the program to replace a report, the C pattern of opening an existing file with mode w truncates on success before any later writes. A failed write can therefore leave a damaged report. ULang `write_text` stages a complete sibling file, flushes and syncs it, then replaces the destination with a rename. It returns Result<Bool, String>. See the [save example](../examples/save_note.ulg). Never assume that a directory allowing reads also allows replacement.

Replacement changes file identity and can change metadata. Final symlinks, special files and read-only destinations are refused. Other hard links keep their original contents. Success is not a power-loss guarantee. Review [permissions and durability](limitations.md#file-integrity-and-native-names) before porting a configuration-file editor or a report generator. Keep backups, work in a trusted directory and define who wins if two writers update the same path.

## 11 Workshop on functions, copying and modules

Use this section as four small labs. The first three stand alone. The last lab creates a project and moves a helper into a separate file.

### A counted loop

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

### Copying, indexing and bounds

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

### Recoverable errors and arguments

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

### Make a small project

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



### How the module replaces a header

In C you might place a declaration in math.h, the definition in math.c and a caller in main.c. The include guard prevents repeated inclusion of a header in one translation unit. The linker resolves external function symbols later. In ULang the compiler follows the import graph, checks that each referenced declaration is public, and resolves its type while checking the project. No header guard, object file list or extra linker flag is needed for a ULang sibling module.

Try removing pub from square. Checking sample now reports an inaccessible export. Restore it, then move the helper under a separate directory with its own manifest only if you want a local dependency. See the [manifest example](m5.md#source-units). A source-file invocation resolves siblings. Pass the project directory to enable declared dependencies.

Headers that use conditional compilation often represent build variants. There is no textual preprocessor in ULang. Keep alternative implementations behind ordinary functions, separate the source trees where needed, and make configuration explicit as data. Local imports have no install scripts or network resolution. Do not flatten two different units into one file if their private names collide.

### Turn the square example into a review task

1. Add tests for zero and a negative value. Check positive and negative inputs of equal magnitude give the same square.
2. Predict what happens at `3037000500`. Its square exceeds the signed Int maximum. The current implementation traps. Decide whether your application should return an error instead.
3. For a recoverable variant, reject values outside −3037000499 through 3037000499 before multiplying. Avoid taking the absolute value of the signed minimum. Change the result type to `Result<Int,String>` and handle it at each call.
4. Test both sides of both thresholds. Compare interpreted and optimized results. Remove the guard only in a scratch copy to prove the tests notice.

## 12 Compatibility boundaries and port review

### Error channels

| Situation | Observable behavior | Typical porting choice |
|---|---|---|
| Missing required source or invalid expression | Compiler status 1, diagnostic on stderr | Fix the source before testing runtime behavior |
| Invalid host argument | ARG001, exit 2 before main | Supply a valid Unicode path or retain an OS-specific wrapper |
| Unavailable element | None from get | Handle absence at the caller |
| Read, parse or explicit fallible conversion fails | Err value | Match, return it, or propagate with `?` |
| Arithmetic overflow, bad index or failed assert | Trap, exit 3 | Guard user-supplied values before the operation |
| Compiler or linker failure | Exit 4 | Check rustc, target tools and output permissions |
| OS termination or resource exhaustion | Host-specific outcome | Apply external resource controls and backups |

The expression `parse_int(text)?` is an early return on Err. It can skip later work. If your C code used a cleanup label to release a resource and also to commit a transaction, these are separate obligations. ULang-owned memory is cleaned up automatically. A required log entry or final file update still needs explicit control flow. Write the operation in a helper returning Result and handle the final action in the caller.

### What must stay outside a direct port

- **ABI and interoperability.** ULang currently has no C FFI, raw addresses, stable record layout, function pointer declarations or object-file ABI contract. Keep C-only integrations in C or use a separately managed application boundary with a documented format. Generated Rust is an inspection aid and has no stable interface.
- **Streaming and binary protocols.** Input functions read lines. File helpers handle complete UTF-8 files. Bytes stores arbitrary octets in memory, but the current library has no binary file stream, socket or memory mapping API. Avoid translating a streaming service into a whole-file read without a bound.
- **Systems programming.** There is no direct access to volatile registers, signals, shared-memory threading, atomics, manual allocators, arbitrary environment mutation or process control. Check that a user-space command-line application fits before attempting a low-level port.
- **Timing and allocation.** Native builds can reduce some copies. Value semantics, ordered collections, runtime bounds checks and the cost of emitting and compiling Rust still affect performance. The [benchmark notes](benchmarks.md) describe representative measurements and their limits. Reproduce on the target hardware.
- **Safety boundaries.** Running arbitrary ULang with your account gives it your account's file access. Memory safety and bounds checks do not make the program a sandbox. Use disposable files for port comparisons.

### Acceptance checklist for a real migration

1. Record the C compiler flags, architecture, type widths, locale and input encoding. Enable warnings and eliminate undefined behavior before collecting reference results.
2. Record expected stdout, stderr, exit status and modified bytes separately. Include empty input, duplicates, maximum sizes, malformed text and missing files.
3. Port scalar calculations first. Choose explicit widths, decide which arithmetic must wrap and define how errors reach callers.
4. Draw the ownership relationships for each struct and pointer. Test independence after copying and intentional sharing by index.
5. Introduce modules only after a small vertical slice works. Keep imports explicit and write entry-module tests for public behavior.
6. For each input run check, interpret, a debug native build and an optimized native build. Compare all of them with independently justified outcomes. A disagreement may reveal a bad assumption in the original C code.
7. Rebuild after runtime changes. Check memory and throughput with representative input sizes. Record unsupported semantics rather than hiding them behind a superficially similar translation.

Continue with the [ULang handbook](handbook.md), the [tested basket project](tutorial.md#build-a-shopping-list-calculator) or the [word counter](../examples/word%20count/src/main.ulg).
