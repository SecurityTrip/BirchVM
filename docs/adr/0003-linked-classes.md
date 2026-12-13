# 0003 — Link a bounded class set per application

**Status** Accepted for 0.0.5.8.

**Context** Object creation requires field offsets, a class identity and
dispatch across class files. Embedded execution cannot depend on filesystem
lookups or host reflection.

**Options** Load classes lazily through host callbacks, require an offline
image, or accept a closed set of ordinary class files.

**Decision** Resolve internal names within the supplied set. Assign dense
class IDs. Reject hierarchy cycles. Lay out superclass fields first. Store
each class's transitive type membership as a 32-bit mask in Rust. Keep
initialization order separate from field lookup order. Use the existing
guest frames for initializers and virtual calls.

**Reasons** The same compiled fixtures work in both engines. Class identity
and link storage have explicit limits, while the core stays allocation-free.
No host-visible reference can outlive a run.

**Consequences** The profile caps classes at 32 and fields at 256. Method
lookup inspects metadata at runtime. Static state is recreated for each host
call. A long-lived application must keep its guest entry method running.
Future GC must trace static roots as well as receiver and field references.
