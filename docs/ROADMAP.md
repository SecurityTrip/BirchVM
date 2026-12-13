# BirchVM roadmap

These are development milestones, not published releases.

The desktop subset through 0.0.4 and the first three parts of 0.0.5
pass local checks. See [compatibility](COMPATIBILITY.md) for precise limits.
Remote CI and a complete class verifier remain outstanding.

### 0.0.5 progress

- [x] Typed integer, reference, null and uninitialized slots
- [x] Bounded per-invocation heap
- [x] One-dimensional arrays of int, boolean, byte, char and short
- [ ] Next: load a second class and resolve a static helper across classes
- [ ] Static fields and class initialization
- [ ] Instances, constructors, inheritance and interface calls

### Milestones

* 0.0.1 Audit, reproducible Java 8 fixtures, parser checks and CI.
* 0.0.2 Integer control flow, switches, disassembly.
* 0.0.3 Descriptors and bounded static calls, including recursion.
* 0.0.4 Native Rust core and CLI. Compare both engines with the JDK.
* 0.0.5 Objects, fields, arrays, constructors, dispatch and inheritance.
* 0.0.6 Managed memory and stress testing.
* 0.0.7 Exceptions, verification, resource accounting and fuzzing.
* 0.0.8 Minimal Java runtime and native Hello World.
* 0.0.9 Offline linker and verified application images.
* 0.1 Hardware gate: run Blink on a physical ESP32-S3.
* 0.2–0.4 Hardware SDK and simulator, Kotlin runtime, Gradle and flashing.
* 0.5–0.9 Networking, RP and STM32 ports, debugger, scheduling, stabilization.
* 1.0 Stable documented profile, SDK and reproducible device builds.
