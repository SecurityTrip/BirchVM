# Memory model

Each slot is uninitialized, an integer, a null reference or a handle.
Kotlin stores tagged values in separate local and operand arrays per frame.
It caches decoded methods for the lifetime of a RuntimeClass. Each class
file and each individual read block is limited to 16 MiB. Managed allocation
overhead can exceed the input size.

Rust `Vm<FRAMES, SLOTS, HEAP>` owns SLOTS tagged cells and HEAP i32 words. A call reserves
max_locals and max_stack within the arena. Arguments already on the stack
form the prefix of the next locals. Frames hold byte slices and indices.
The CLI selects 128 frames and 8192 cells. Per class there are 1024 pool
offsets including index zero and 128 method offsets. The byte slice must
outlive Class. The CLI caps its file input at 16 MiB.

Rust validation uses two temporary 8192-byte bitmaps, plus frame storage
and compiler-dependent stack overhead. Budget for these before any device
port. Both engines default in the examples to one million instructions per
entry call. A switch may scan many entries, so this is not a time bound.
## Array arena

Both engines default to 4096 words (16 KiB of array storage). Set
`BytecodeInterpreter(heapWords = 102)` or `Vm::<4, 64, 102>::default()`
to fit one int[100] exactly. Each allocation uses two words for type and
length, plus one per element, even for boolean and byte. Handles are offsets
into the arena. Zero is a valid offset and has a distinct tag from null.

Each entry invocation starts with an empty arena. Callees share the arena,
so a returned array remains live. Entries are zeroed before use, including
on VM reuse after failure. The bump allocator never frees individual arrays.
Unreachable arrays count against the budget until the entry invocation ends.
Negative lengths, exhausted storage, null dereferences, type mismatches and
invalid indices terminate execution with a VM error. Java catch is unsupported.
See [ADR 2](adr/0002-array-arena.md).
