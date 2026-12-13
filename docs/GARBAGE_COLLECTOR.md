# Garbage collection status

Integer execution creates no guest heap objects. Frame return reclaims
operand and local slots. Kotlin host allocations are managed by the host JVM.

Before mark-and-sweep can be tested, the object milestone must distinguish
references from integers in live slots. Initial tests should cover a live
reference across a nested call, unreachable cycles and allocation failure
with all objects reachable. No collection algorithm runs today.
