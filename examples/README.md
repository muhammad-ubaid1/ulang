# Example gallery

Run commands from the repository root after [installing ULang](../docs/install.md). Use `ulang interpret examples/learn/01_hello_world.ulg` to try the interpreter and `ulang run examples/hello.ulg --release` for an optimized native program. Replace `ulang` with `./target/release/ulang` or `.\target\release\ulang.exe` when using a repository build.

Each comma in an output list below separates lines. Programs read no input unless indicated.

## Numbered course examples

These examples follow [the beginner course](../docs/tutorial.md). Each row links the full source and the corresponding lesson. Run from the repository root. For example, `ulang interpret examples/learn/01_hello_world.ulg` prints `Hello, World!`. Lesson 26 needs standard input, 27 takes names, and 28 uses [input.txt](learn/input.txt). Lessons 32–44 support `ulang test`. For [tree examples](../docs/learn/08-trees.md) and [graph examples](../docs/learn/09-graphs.md) the linked lessons include diagrams, exact output and exercises. Lesson 37 accepts optional words to look up.

| Program | Lesson |
|---|---|
| [01_hello_world.ulg](learn/01_hello_world.ulg) | [01 · Hello, World!](../docs/learn/01-first-program.md#01-hello-world) |
| [02_variables.ulg](learn/02_variables.ulg) | [02 · Names, values and types](../docs/learn/01-first-program.md#02-names-values-and-types) |
| [03_arithmetic.ulg](learn/03_arithmetic.ulg) | [03 · Calculate with integers](../docs/learn/01-first-program.md#03-calculate-with-integers) |
| [04_booleans.ulg](learn/04_booleans.ulg) | [04 · Ask questions with Bool](../docs/learn/01-first-program.md#04-ask-questions-with-bool) |
| [05_if_else.ulg](learn/05_if_else.ulg) | [05 · Choose between two actions](../docs/learn/02-control-flow.md#05-choose-between-two-actions) |
| [06_else_if.ulg](learn/06_else_if.ulg) | [06 · Classify with several branches](../docs/learn/02-control-flow.md#06-classify-with-several-branches) |
| [07_while.ulg](learn/07_while.ulg) | [07 · Repeat while a condition holds](../docs/learn/02-control-flow.md#07-repeat-while-a-condition-holds) |
| [08_for.ulg](learn/08_for.ulg) | [08 · Visit a range with for](../docs/learn/02-control-flow.md#08-visit-a-range-with-for) |
| [09_loop_control.ulg](learn/09_loop_control.ulg) | [09 · Skip and stop with continue and break](../docs/learn/02-control-flow.md#09-skip-and-stop-with-continue-and-break) |
| [10_functions.ulg](learn/10_functions.ulg) | [10 · Define and call a function](../docs/learn/03-functions.md#10-define-and-call-a-function) |
| [11_return.ulg](learn/11_return.ulg) | [11 · Return a value to the caller](../docs/learn/03-functions.md#11-return-a-value-to-the-caller) |
| [12_factorial.ulg](learn/12_factorial.ulg) | [12 · Follow a recursive call](../docs/learn/03-functions.md#12-follow-a-recursive-call) |
| [13_gcd.ulg](learn/13_gcd.ulg) | [13 · Choose between recursion and iteration](../docs/learn/03-functions.md#13-choose-between-recursion-and-iteration) |
| [14_lists.ulg](learn/14_lists.ulg) | [14 · Build a list and total its entries](../docs/learn/04-data.md#14-build-a-list-and-total-its-entries) |
| [15_arrays.ulg](learn/15_arrays.ulg) | [15 · Count into a fixed array](../docs/learn/04-data.md#15-count-into-a-fixed-array) |
| [16_slices.ulg](learn/16_slices.ulg) | [16 · Copy a slice and change it](../docs/learn/04-data.md#16-copy-a-slice-and-change-it) |
| [17_records.ulg](learn/17_records.ulg) | [17 · Give related values a shape](../docs/learn/04-data.md#17-give-related-values-a-shape) |
| [18_grid.ulg](learn/18_grid.ulg) | [18 · Traverse a grid with nested loops](../docs/learn/04-data.md#18-traverse-a-grid-with-nested-loops) |
| [19_option.ulg](learn/19_option.ulg) | [19 · Represent a missing value](../docs/learn/05-structures.md#19-represent-a-missing-value) |
| [20_stack.ulg](learn/20_stack.ulg) | [20 · Implement a stack](../docs/learn/05-structures.md#20-implement-a-stack) |
| [21_queue.ulg](learn/21_queue.ulg) | [21 · Serve requests in arrival order](../docs/learn/05-structures.md#21-serve-requests-in-arrival-order) |
| [22_set.ulg](learn/22_set.ulg) | [22 · Keep only the first occurrence](../docs/learn/05-structures.md#22-keep-only-the-first-occurrence) |
| [23_map.ulg](learn/23_map.ulg) | [23 · Count values by key](../docs/learn/05-structures.md#23-count-values-by-key) |
| [24_unicode.ulg](learn/24_unicode.ulg) | [24 · Separate text from bytes](../docs/learn/06-io.md#24-separate-text-from-bytes) |
| [25_result.ulg](learn/25_result.ulg) | [25 · Return an explanation when input is invalid](../docs/learn/06-io.md#25-return-an-explanation-when-input-is-invalid) |
| [26_input.ulg](learn/26_input.ulg) | [26 · Read until the input ends](../docs/learn/06-io.md#26-read-until-the-input-ends) |
| [27_arguments.ulg](learn/27_arguments.ulg) | [27 · Accept command-line arguments](../docs/learn/06-io.md#27-accept-command-line-arguments) |
| [28_files.ulg](learn/28_files.ulg) | [28 · Read a file and recover from failure](../docs/learn/06-io.md#28-read-a-file-and-recover-from-failure) |
| [29_enums.ulg](learn/29_enums.ulg) | [29 · Represent alternatives with an enum](../docs/learn/07-design.md#29-represent-alternatives-with-an-enum) |
| [30_generics.ulg](learn/30_generics.ulg) | [30 · Reuse code across types](../docs/learn/07-design.md#30-reuse-code-across-types) |
| [31_linked_list.ulg](learn/31_linked_list.ulg) | [31 · Link records with indices](../docs/learn/07-design.md#31-link-records-with-indices) |
| [32_tests.ulg](learn/32_tests.ulg) | [32 · Write tests before changing a rule](../docs/learn/07-design.md#32-write-tests-before-changing-a-rule) |
| [33_tree.ulg](learn/33_tree.ulg) | [33 · Walk a folder tree](../docs/learn/08-trees.md#33-walk-a-folder-tree) |
| [34_binary_tree.ulg](learn/34_binary_tree.ulg) | [34 · Traverse a binary tree in order](../docs/learn/08-trees.md#34-traverse-a-binary-tree-in-order) |
| [35_search_tree.ulg](learn/35_search_tree.ulg) | [35 · Build and query a binary search tree](../docs/learn/08-trees.md#35-build-and-query-a-binary-search-tree) |
| [36_min_heap.ulg](learn/36_min_heap.ulg) | [36 · Sort with a binary min heap](../docs/learn/08-trees.md#36-sort-with-a-binary-min-heap) |
| [37_trie.ulg](learn/37_trie.ulg) | [37 · Share prefixes with a trie](../docs/learn/08-trees.md#37-share-prefixes-with-a-trie) |
| [38_avl.ulg](learn/38_avl.ulg) | [38 · Rebalance an AVL search tree](../docs/learn/08-trees.md#38-rebalance-an-avl-search-tree) |
| [39_components.ulg](learn/39_components.ulg) | [39 · Find connected components with DFS](../docs/learn/09-graphs.md#39-find-connected-components-with-dfs) |
| [40_bfs.ulg](learn/40_bfs.ulg) | [40 · Measure directed distances with BFS](../docs/learn/09-graphs.md#40-measure-directed-distances-with-bfs) |
| [41_dag.ulg](learn/41_dag.ulg) | [41 · Order a DAG and detect cycles](../docs/learn/09-graphs.md#41-order-a-dag-and-detect-cycles) |
| [42_bipartite.ulg](learn/42_bipartite.ulg) | [42 · Test whether a graph is bipartite](../docs/learn/09-graphs.md#42-test-whether-a-graph-is-bipartite) |
| [43_dijkstra.ulg](learn/43_dijkstra.ulg) | [43 · Find weighted shortest paths with Dijkstra](../docs/learn/09-graphs.md#43-find-weighted-shortest-paths-with-dijkstra) |
| [44_spanning_tree.ulg](learn/44_spanning_tree.ulg) | [44 · Connect a network with a minimum spanning tree](../docs/learn/09-graphs.md#44-connect-a-network-with-a-minimum-spanning-tree) |

## More standalone examples

| Source | Try it | Output |
|---|---|---|
| [hello](hello.ulg) | Change the precedence with parentheses | 14, true |
| [duration](duration.ulg) | Divide 3,725 seconds into hours, minutes and seconds | 1, 2, 5 |
| [budget](budget.ulg) | Compare a price to a budget in cents | 3950, true, 1050 |
| [loops](loops.ulg) | Skip even numbers, break, short-circuit a zero divisor | 25, false |
| [algorithms](algorithms.ulg) | Factorial, GCD and prime checks | 720, 21, true, false |
| [divide](divide.ulg) | Return a Result and handle each variant | 5 |
| [permissions](permissions.ulg) | Set and clear u8 flags, then run `ulang test examples/permissions.ulg` | true, false, 8 |

## Build a data structure

| Source | Technique | Output |
|---|---|---|
| [copy](copy.ulg) | Change a copy while preserving the original list | 10, 99 |
| [binary search](binary_search.ulg) | Search a sorted sequence, a missing key and an empty list | 3, −1, −1 |
| [matrix](matrix.ulg) | Multiply rectangular matrices with nested lists | 58, 64, 139, 154 |
| [stack](stack.ulg) | Pop values in reverse order and check for empty | 3, 2, 1, true |
| [circular queue](circular_queue.ulg) | Wrap around a fixed capacity | 1, 2, 3, 4, −1 |
| [graph](graph.ulg) | Visit vertices by index while handling a cycle | 0, 1, 2, 3, 4 |
| [linked list](linked_list.ulg) | Use a generic record and Option links | Sam, Lin, Ada |
| [inventory](inventory.ulg) | Apply enum operations, handle overselling and keep the old balance | insufficient stock, pens, 7 |

## Work with text and files

- [Unicode](unicode.ulg) prints 3 scalars, 7 bytes, a successful round-trip and each scalar on its own line for `Aπ😀`. Pass `-- "hello"` to explore another string.
- [Unique words](unique_words.ulg) uses Set insertion order. Run `ulang run examples/unique_words.ulg -- "red blue" "red green"` to print red, blue and green once each.
- [Average](average.ulg) reads one integer per line until EOF. Values 2 and 3 print 2.5. Try an empty stream or invalid input.
- [Word frequency](word_frequency.ulg) counts words from standard input in first-seen order. Input `red blue red` prints red, 2, blue, 1.
- [Save a note](save_note.ulg) takes a destination and a message. **It replaces an existing regular file.** Use an unused scratch path. `ulang run examples/save_note.ulg -- "my note.txt" "hello"` writes hello followed by LF, then prints saved bytes and 6.
- [Word count project](word%20count/src/main.ulg) reads a UTF-8 file, calls [a sibling module](word%20count/src/words.ulg) and handles read failures. Run `ulang test "examples/word count"` and `ulang run "examples/word count" -- "my note.txt"`. The note above contains one word.

### Pipe input on Linux

```sh
printf '2\n3\n' | ulang run examples/average.ulg
printf 'red blue red\n' | ulang interpret examples/word_frequency.ulg
```

### Pipe input on Windows PowerShell

```powershell
@('2','3') | ulang run examples/average.ulg
'red blue red' | ulang interpret examples/word_frequency.ulg
```

For a source-to-executable walkthrough, follow the [project tutorial](../docs/tutorial.md).
