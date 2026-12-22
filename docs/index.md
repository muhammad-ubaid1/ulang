# ULang specification index

Start with [installation](install.md), the [44 lessons and a project](tutorial.md)
or the [ten C11 ports and migration workshop](c-tutorial.md). The
[handbook](handbook.md) explains programming techniques and library behavior.
Use the [operation index](handbook.md#operation-index) to look up a name,
the [glossary](handbook.md#glossary) to learn a term and the
[diagnostic workflow](handbook.md#diagnostic-workflow) to investigate errors. The [example gallery](../examples/README.md) lists inputs
and outputs for every sample program.
The language reference and project reference describe the implemented
candidate. The [plan](../LANGUAGE_PLAN.md) also contains future work.

## Language

| Topic | Reference | Example |
|---|---|---|
| UTF-8, identifiers, comments and newlines | [Source](spec.md#source) and [grammar](grammar.ebnf) | [Hello](../examples/hello.ulg) |
| Entry point, bindings and scopes | [Programs](spec.md#programs) | [Budget](../examples/budget.ulg) |
| Branches and loops | [Control flow](spec.md#control-flow) | [Loops](../examples/loops.ulg) |
| Functions, recursion and return paths | [Functions](spec.md#functions) | [Algorithms](../examples/algorithms.ulg) |
| Precedence, short-circuiting and overflow | [Expressions](spec.md#expressions) | [Duration](../examples/duration.ulg) |
| Widths, Float, constants, casts and shifts | [Numbers](m5.md#numbers) and [operations](m5.md#numeric-operations) | [Benchmark](../benchmarks/work.ulg) |
| Value semantics and bounds | [Practical data](spec.md#practical-data) | [Copies](../examples/copy.ulg) |
| Unicode and binary data | [Text and bytes](spec.md#text-and-bytes) | [Word splitting](../examples/word%20count/src/words.ulg) |
| Lists, arrays, slices and iteration | [Collections](spec.md#collections-and-iteration) | [Matrix](../examples/matrix.ulg) |
| Fields and nominal records | [Tuples and records](spec.md#tuples-and-records) | [Circular queue](../examples/circular_queue.ulg) |
| Enums, Option, Result, match and propagation | [Tagged values](spec.md#tagged-values) | [Checked division](../examples/divide.ulg) |
| Type parameters | [Generic declarations](spec.md#generic-declarations) | [Generic example](../README.md#reusing-a-function-across-types) |
| Map and Set | [Ordered collections](spec.md#ordered-collections) | [Word frequencies](../examples/word_frequency.ulg) |
| General trees, binary trees, BSTs, heaps, tries and AVL rotations | [Tree guide](handbook.md#trees-and-search-structures) | [Lessons 33–38](learn/08-trees.md) |
| Components, BFS, DAGs, two-coloring, shortest paths and spanning trees | [Graph guide](handbook.md#graphs-and-paths) | [Lessons 39–44](learn/09-graphs.md) |
| Input and library functions | [Typed input](spec.md#typed-input) and [library](m5.md#standard-library) | [File input](../examples/word%20count/src/main.ulg) |
| Modules, visibility and dependencies | [Source units](m5.md#source-units) | [Manifest](../examples/word%20count/ULang.toml) |

## Tools and support

- [Argument validation and file replacement](spec.md#program-arguments-and-file-replacement), [file integrity limits](limitations.md#file-integrity-and-native-names)
- [Contributing](../CONTRIBUTING.md), [security](../SECURITY.md), [MIT license](../LICENSE)

- [Compiler commands](../README.md#command-reference), [project tools](m5.md#tool-behavior), [diagnostics and exit codes](errors.md)
- [Compatibility](compatibility.md), [known limitations](limitations.md), [changelog](../CHANGELOG.md)
- [Rule coverage](rules.md), [test commands](testing.md), [measured performance](benchmarks.md), [current status](../STATUS.md)
- [Architecture](architecture.md), [design decisions](decisions.md), [contributor instructions](../AGENTS.md)
