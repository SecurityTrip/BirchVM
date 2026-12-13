# Reproduce the checks

Run from the root with JDK 21, the wrapper and stable Rust with Clippy and rustfmt.

```sh
bash gradlew build
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
cargo doc --workspace --locked --no-deps
rustup target add thumbv6m-none-eabi
cargo build -p birchvm-core --locked --release --target thumbv6m-none-eabi
```

Use gradlew.bat on Windows. The oracle task creates build/fixtures and
build/oracle.txt. Rust integration tests request that task if the shared
outputs are absent. Run the Gradle build after changing Java sources to
refresh them. A vector contains class, method, descriptor, expected result
and arguments. Both interpreters consume the same 441 vectors, covering
exception propagation, rethrow, null throws, handler order, signed extremes, overflow, branches, both switches, argument order,
recursion, loops, wide pool indices and wide jumps. Array cases include a 4094-element allocation,
shared references across calls, nulls and element narrowing. Additional tests
check heap exhaustion, type confusion, invalid indices and reuse after failure. The generated Wide
source keeps 11,000 increments out of version control.

The ObjectDemo vectors compare cross-class statics, reentrant class initialization,
hidden fields, default interface methods, two runtime receiver classes, checked
casts and a cyclic graph. Each example uses a deterministic initial state.
Additional tests run a second invocation on the same VM and check that statics
are reset. Tests also exercise missing classes, duplicate names, circular
inheritance, bad invokeinterface padding and null receivers.

Negative tests mutate compiled bytes or run methods with deliberate errors.
Inspect instructions with javap -c or the Kotlin --disassemble option.
Run hardware tests separately once a platform port exists.
