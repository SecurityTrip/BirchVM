# Memory model

Each slot is uninitialized, an integer, a null reference, a heap handle or a built-in
reference (throwable, string literal or output stream). Rust also reserves
one trace location per allowed frame.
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
## Shared object and array arena

Both engines default to 4096 words (16 KiB of array storage). Set
`BytecodeInterpreter(heapWords = 102)` or `Vm::<4, 64, 102>::default()`
to fit one int[100] exactly. Each array uses two words for type and
length, plus one per element, even for boolean and byte. Handles are offsets
into the arena. Zero is a valid offset and has a distinct tag from null.

An object header stores the bitwise complement of the class ID and the
instance field count. Array tags are positive. Fields start with all
superclass slots followed by declared instance slots. A hidden field gets
its own word. A reference word holds zero for null or handle plus one for
an arena offset. Static fields live outside the heap and are scoped to a run.

The Rust runtime reserves space for 32 layouts, 256 static cells and a
32 by 128 method validation table. Each borrowed class has its own pool
and method indices. Include this metadata and the guest frame stack when
sizing a device port. Compiling the library does not establish a safe
firmware stack size.

Each entry invocation starts with an empty arena. Callees share the arena,
so a returned array remains live. Entries are zeroed before use, including
on VM reuse after failure. [Mark and sweep](GARBAGE_COLLECTOR.md) frees
unreachable blocks on allocation pressure. Budget one mark byte per heap word.
Negative lengths, exhausted storage, null dereferences, type mismatches and
invalid indices terminate execution with a VM error. Java catch is unsupported.
See [ADR 2](adr/0002-array-arena.md).
