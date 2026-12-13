# Stop-the-world mark and sweep

Both VMs collect when allocation cannot find a contiguous block, retry
once and report exhaustion if the request still cannot fit. Guest
`System.gc()` also requests a collection. The optional monotonic mode
(`gcEnabled = false` in Kotlin or `vm.gc_enabled = false` in Rust) ignores
these requests. A host call starts with an empty arena.

Roots are tagged locals and active operands in all frames, including
suspended callers, and reference-valued statics. Rust stores the live
frames in a contiguous prefix. Field descriptors identify references inside
instances. Primitive arrays are leaves. No external native handles are retained.

A byte per heap word holds mark state. Repeated scans mark transitive
references without a recursive host stack. Sweeping clears dead blocks.
At a block boundary a zero tag denotes a free word, allowing adjacent free
runs to coalesce. Objects keep stable offsets. Fragmentation can prevent
allocation even with enough aggregate free space. A reverse-linked chain
can require many scans. There is no real-time pause bound.

Read statistics on the interpreter after execution. Used and free count
32-bit words. Reachable counts live objects at the last collection. Rust
reports pause times only if a monotonic nanosecond clock is supplied.
The Memory fixture tests cycles and caller roots with 48 guest words.
The mark table, class metadata and frames are additional storage.
