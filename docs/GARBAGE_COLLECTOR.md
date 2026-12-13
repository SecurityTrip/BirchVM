# Garbage collection status

Frame return releases slots. Objects and arrays survive until the outermost invocation
ends, including objects and arrays that become unreachable earlier. No collector runs.
See the [arena limits](MEMORY_MODEL.md) when allocating inside loops.

A future collector can identify roots through tagged live locals and
operands, static fields and reference fields in reachable instances. Before enabling collection, test a live reference across a nested
call, unreachable cycles, and allocation failure
with all objects reachable. Host Kotlin storage uses the host JVM collector.
