# 0001 — Java 8 integer execution on two hosts

**Status** Accepted for the initial desktop profile.

**Context** The repository already has a Kotlin class reader and an
educational instruction machine. Microcontrollers require predictable storage.

**Options** Extend the synthetic instruction set, call host methods, or
interpret real class bytes in independent Kotlin and Rust implementations.

**Decision** Keep the educational VM separate. Decode 52.0 class files
directly. Kotlin caches instructions for inspection. Rust borrows the bytes,
checks boundaries with temporary bitmaps and uses fixed guest storage.
Both manage Java calls iteratively.

**Reasons** Shared javac input makes the two interpreters comparable to a
host JDK. Explicit guest frames allow limits independent of host recursion.

**Consequences** The two decoders need differential tests. Rust trades
repeated decoding for bounded memory. Class initialization, object identity
and reference tracking need a separate design before widening this profile.
