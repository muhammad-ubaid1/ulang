# Design decisions

| Decision | Reason and cost |
|---|---|
| Separate resolution and checking from parsing | The original combined parser made declaration and type rules difficult to test independently. Indexed trees add a pass and some storage, but avoid recursive walks and preserve spans. |
| Stable Rust backend | Safe checked operations, automatic ownership and a host linker give a standalone executable now. An independent machine-code backend would require additional target and ABI work. Build and run pay rustc startup and linking costs. |
| Independent reference arithmetic | i128 intermediates fit every operation on two i64 inputs. Narrowing after every operation catches intermediate overflow. The native backend uses checked i64 methods. The extra implementation needs differential testing. |
| Directly negated minimum | Accept -9223372036854775808 as an Int. This avoids a wider public literal type. A second negation traps at runtime. |
| First error, source excerpt and stable code | Keeps cascades bounded. A second error requires another check. Unknown names and malformed numbers retain E104 for compatibility, with different messages. |
| Temporary output on the same filesystem | Rename protects existing binaries on failed compilation. The destination directory must exist and allow creation. Rust export and executable replacement are separate operations. |
| No dependencies beyond Rust std | Small, offline builds. Python 3 is used only for independent testing and orchestration. |

The former parser's internal precedence and token tests now check tree
edges and token spans directly. The external compiler suite and original
Python oracle remain unchanged. New diagnostics add highlights and related
locations after the existing location and code prefix.
