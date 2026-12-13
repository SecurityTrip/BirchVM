# 0002 — Tagged slots and a per-invocation array arena

**Status** Accepted for 0.0.5.

**Context** Arrays introduce mutable identity. The same array can be visible
to several frames. An integer with the same numeric value as a handle must
never grant access to an array.

**Options** Use host objects, allocate per frame, or share a fixed word
arena across all frames of one invocation.

**Decision** Use tagged slots and checked offsets into a shared arena.
Each array stores its JVM kind and length followed by one word per element.
Keep the host interface integer-only until reference lifetimes are specified.

**Reasons** Returned arrays remain accessible to the caller. Array capacity
and failure conditions are identical on both hosts. Rust requires no allocator.

**Consequences** Small element types waste space. Allocation is monotonic
within a run. Repeated allocation can exhaust storage even if no live
references remain. Future collection or compaction must preserve identity.
