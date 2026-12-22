# Example gallery

Run commands from the repository root after [installing ULang](../docs/install.md). Use `ulang interpret examples/hello.ulg` to try the interpreter and `ulang run examples/hello.ulg --release` for an optimized native program. Replace `ulang` with `./target/release/ulang` or `.\target\release\ulang.exe` when using a repository build.

Each comma in an output list below separates lines. Programs read no input unless indicated.

## Start here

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
