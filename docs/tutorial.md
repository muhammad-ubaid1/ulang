# Learn ULang from Hello World

**[Install ULang](install.md) · [Begin lesson 01](learn/01-first-program.md) · [Find a language feature](handbook.md)**

Start here if you have never written a program. You will first print one line, then decide what to print, repeat work, give that work a name and organize growing amounts of data. After lesson 32 you can explore [trees](learn/08-trees.md) and [graphs](learn/09-graphs.md) or skip ahead to the [final project](#build-a-shopping-list-calculator). By the end you will have a calculator split across two source files with tests and a standalone executable. You can complete one lesson at a time.

## How to use this book

1. Work through the [step-by-step setup](install.md) for your computer. Keep the terminal in the cloned `ulang` directory, where `Cargo.toml`, `examples` and `docs` sit together. The examples use `ulang` on PATH. The installation guide also shows how to use the repository binary.
2. Open the lesson and read the program before running it. Say what you expect the computer to print. Try writing it yourself in a separate `practice` folder. Keep the numbered files unchanged as reference solutions.
3. Check your copy using `ulang check practice/my_file.ulg`. Interpret it using `ulang interpret practice/my_file.ulg`. Use `ulang run practice/my_file.ulg` when you want to compile and execute it. Replace the filename with yours.
4. Compare the output line by line. If it differs, write down the values of the variables just before each print. When you see an error, read its first line and find its code in the [catalogue](errors.md).
5. Attempt the exercise. Open **Check your answer** after you have made a prediction. If an exercise intentionally causes an error, restore your copy before continuing.

## Reading path

### Part 1 · [Hello World, variables and expressions](learn/01-first-program.md)

Make a file, run it, and predict the value of each expression.

- [01 · Hello, World!](learn/01-first-program.md#01-hello-world) — Make the computer print one sentence.
- [02 · Names, values and types](learn/01-first-program.md#02-names-values-and-types) — Keep a name, a changing score and a yes-or-no answer.
- [03 · Calculate with integers](learn/01-first-program.md#03-calculate-with-integers) — Split 125 seconds into whole minutes and remaining seconds.
- [04 · Ask questions with Bool](learn/01-first-program.md#04-ask-questions-with-bool) — Combine comparisons to decide whether a seat is available.

### Part 2 · [Decisions and loops](learn/02-control-flow.md)

Choose a branch, repeat an action, and trace a loop on paper.

- [05 · Choose between two actions](learn/02-control-flow.md#05-choose-between-two-actions) — Charge a customer only when there is enough money.
- [06 · Classify with several branches](learn/02-control-flow.md#06-classify-with-several-branches) — Choose one grade from a set of score bands.
- [07 · Repeat while a condition holds](learn/02-control-flow.md#07-repeat-while-a-condition-holds) — Count down from three and stop at zero.
- [08 · Visit a range with for](learn/02-control-flow.md#08-visit-a-range-with-for) — Find the sum of the integers from 1 through 5.
- [09 · Skip and stop with continue and break](learn/02-control-flow.md#09-skip-and-stop-with-continue-and-break) — Print only the odd numbers below seven.

### Part 3 · [Functions and recursion](learn/03-functions.md)

Give a calculation a name, return a value, and follow recursive calls.

- [10 · Define and call a function](learn/03-functions.md#10-define-and-call-a-function) — Use one greeting in two places with different names.
- [11 · Return a value to the caller](learn/03-functions.md#11-return-a-value-to-the-caller) — Compute the total price separately from displaying it.
- [12 · Follow a recursive call](learn/03-functions.md#12-follow-a-recursive-call) — Compute 4 factorial by solving smaller copies of the same problem.
- [13 · Choose between recursion and iteration](learn/03-functions.md#13-choose-between-recursion-and-iteration) — Find the greatest common divisor of two nonnegative integers.

### Part 4 · [Lists, arrays, records and grids](learn/04-data.md)

Represent groups of values and decide when changes should be visible.

- [14 · Build a list and total its entries](learn/04-data.md#14-build-a-list-and-total-its-entries) — Keep several measurements under one name.
- [15 · Count into a fixed array](learn/04-data.md#15-count-into-a-fixed-array) — Count how often each rating from one through three appears.
- [16 · Copy a slice and change it](learn/04-data.md#16-copy-a-slice-and-change-it) — Extract a window of a list without changing the original.
- [17 · Give related values a shape](learn/04-data.md#17-give-related-values-a-shape) — Compare a pair of scores using a record and a tuple.
- [18 · Traverse a grid with nested loops](learn/04-data.md#18-traverse-a-grid-with-nested-loops) — Compute a separate sum for each row of a table.

### Part 5 · [Option, stacks, queues, sets and maps](learn/05-structures.md)

Choose a structure based on how you need to retrieve data.

- [19 · Represent a missing value](learn/05-structures.md#19-represent-a-missing-value) — Look up a position supplied by a caller without risking a bounds trap.
- [20 · Implement a stack](learn/05-structures.md#20-implement-a-stack) — Undo actions in reverse order using push and pop.
- [21 · Serve requests in arrival order](learn/05-structures.md#21-serve-requests-in-arrival-order) — Implement a queue and compare its behavior with a stack.
- [22 · Keep only the first occurrence](learn/05-structures.md#22-keep-only-the-first-occurrence) — Print each color once, preserving the order in which it appeared.
- [23 · Count values by key](learn/05-structures.md#23-count-values-by-key) — Turn a sequence of orders into an ordered tally.

### Part 6 · [Unicode, errors, input and files](learn/06-io.md)

Handle text supplied by a person, a shell or a file.

- [24 · Separate text from bytes](learn/06-io.md#24-separate-text-from-bytes) — Measure a String in two ways and convert it to bytes and back.
- [25 · Return an explanation when input is invalid](learn/06-io.md#25-return-an-explanation-when-input-is-invalid) — Validate a quantity before calculating how many pieces to pack.
- [26 · Read until the input ends](learn/06-io.md#26-read-until-the-input-ends) — Add signed integers, one per line, and distinguish EOF from a bad line.
- [27 · Accept command-line arguments](learn/06-io.md#27-accept-command-line-arguments) — Let the user supply one or several names without editing the source.
- [28 · Read a file and recover from failure](learn/06-io.md#28-read-a-file-and-recover-from-failure) — Count words in a named UTF-8 file without assuming it exists.

### Part 7 · [Enums, generics, linked lists and tests](learn/07-design.md)

Model possible states, reuse code across types, and test behavior.

- [29 · Represent alternatives with an enum](learn/07-design.md#29-represent-alternatives-with-an-enum) — Model a counter that accepts additions and resets.
- [30 · Reuse code across types](learn/07-design.md#30-reuse-code-across-types) — Put two different kinds of data into the same kind of container.
- [31 · Link records with indices](learn/07-design.md#31-link-records-with-indices) — Represent the next item using an optional position in a list.
- [32 · Write tests before changing a rule](learn/07-design.md#32-write-tests-before-changing-a-rule) — Protect the exact point at which a delivery fee becomes free.

### Part 8 · [Trees and search structures](learn/08-trees.md)

- [33 · Walk a folder tree](learn/08-trees.md#33-walk-a-folder-tree) — Visit a parent before all of its children and count the folders.
- [34 · Traverse a binary tree in order](learn/08-trees.md#34-traverse-a-binary-tree-in-order) — Use optional links to keep left and right positions distinct.
- [35 · Build and query a binary search tree](learn/08-trees.md#35-build-and-query-a-binary-search-tree) — Insert unsorted keys, ignore duplicates and answer membership queries.
- [36 · Sort with a binary min heap](learn/08-trees.md#36-sort-with-a-binary-min-heap) — Keep the smallest item at the root and remove items in priority order.
- [37 · Share prefixes with a trie](learn/08-trees.md#37-share-prefixes-with-a-trie) — Store words one Unicode scalar at a time and distinguish words from prefixes.
- [38 · Rebalance an AVL search tree](learn/08-trees.md#38-rebalance-an-avl-search-tree) — Repair a search tree after insertion while keeping its keys in order.

### Part 9 · [Graphs and paths](learn/09-graphs.md)

- [39 · Find connected components with DFS](learn/09-graphs.md#39-find-connected-components-with-dfs) — Count the vertices in each connected part of an undirected graph.
- [40 · Measure directed distances with BFS](learn/09-graphs.md#40-measure-directed-distances-with-bfs) — Find the fewest edges from one starting point, even with a cycle.
- [41 · Order a DAG and detect cycles](learn/09-graphs.md#41-order-a-dag-and-detect-cycles) — Schedule tasks only after all their prerequisites have finished.
- [42 · Test whether a graph is bipartite](learn/09-graphs.md#42-test-whether-a-graph-is-bipartite) — Divide vertices into two groups so that each edge crosses groups.
- [43 · Find weighted shortest paths with Dijkstra](learn/09-graphs.md#43-find-weighted-shortest-paths-with-dijkstra) — Compare routes by total cost when an extra hop can be cheaper.
- [44 · Connect a network with a minimum spanning tree](learn/09-graphs.md#44-connect-a-network-with-a-minimum-spanning-tree) — Choose a minimum-cost set of cables that connects every site.

### Part 10 · [Build a shopping list calculator](#build-a-shopping-list-calculator)

Combine the ideas above in a project. Start with three prices in one file. Move the calculation into a public function in a second module. Parse input, handle errors, test both paths and compile the program. The [C developer guide](c-tutorial.md) and [handbook](handbook.md) cover additional details when you want to go deeper.

---


## Build a shopping list calculator

Start with the [installation guide](install.md). This tutorial assumes `ulang` is on PATH. Commands without a shell label work in Linux shells and PowerShell. Use a new working directory. You will build a program that adds prices in cents and reports bad input without throwing away the rest of the project.

### 1. Create and inspect the project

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

### 2. Turn the calculation into a reusable module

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

### 3. Accept arguments and add tests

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

### 4. Build a standalone program

Run these commands from the directory containing basket.

#### Linux

```sh
ulang build basket --release -o basket-tool
./basket-tool 125 350 75
./basket-tool
```

#### Windows PowerShell

```powershell
ulang build basket --release -o basket-tool.exe
.\basket-tool.exe 125 350 75
.\basket-tool.exe
```

Both print `550` then `0`. Standalone programs take their arguments directly. They contain their own runtime. Rebuild them when updating ULang. A binary built for one system does not automatically run on another.

### 5. Try a file operation

Return to the ULang repository and choose an unused scratch filename. The next example **replaces** that file if it exists. Use a directory you control.

```text
ulang run examples/save_note.ulg -- "scratch note.txt" "hello"
```

It prints `saved bytes` then `6`. The sixth byte is the LF added by the example. Inspect the code in [save_note.ulg](../examples/save_note.ulg). The program checks the write result before reading the file back. Try a path under a nonexistent directory to see `file not found`. A successful save alone cannot guarantee recovery after power loss.

### Practice

1. Add a test for the empty basket. Pass `[]` to prices.total and expect Ok(0). The parameter supplies the missing element type.
2. Add a limit of 100,000 cents. Before adding, return Err if `price > 100_000 - cents`. This keeps the sum in range. Test 100000 and 100001.
3. Read one price per line until EOF using the pattern in [average.ulg](../examples/average.ulg). Decide whether a blank line counts as an error.
4. Use [the examples](../examples/README.md) to explore records, enums, generic functions, ordered collections, bytes and Unicode. Consult [the handbook](handbook.md) for signatures and [diagnostics](errors.md) for failed checks.
