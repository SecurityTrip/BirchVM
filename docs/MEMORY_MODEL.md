# Memory model

Kotlin uses separate IntArray storage for locals and operands per frame.
It caches decoded methods for the lifetime of a RuntimeClass. Each class
file and each individual read block is limited to 16 MiB. Managed allocation
overhead can exceed the input size.

Rust Vm<FRAMES, SLOTS> owns SLOTS signed 32-bit cells. A call reserves
max_locals and max_stack within the arena. Arguments already on the stack
form the prefix of the next locals. Frames hold byte slices and indices.
The CLI selects 128 frames and 8192 cells. Per class there are 1024 pool
offsets including index zero and 128 method offsets. The byte slice must
outlive Class. The CLI caps its file input at 16 MiB.

Rust validation uses two temporary 8192-byte bitmaps, plus frame storage
and compiler-dependent stack overhead. Budget for these before any device
port. Both engines default in the examples to one million instructions per
entry call. A switch may scan many entries, so this is not a time bound.
No object references or garbage collection exist in this profile.
