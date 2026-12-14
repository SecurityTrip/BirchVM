# BirchVM roadmap

These are development milestones, not published releases.

The desktop subset through 0.0.5.8 passes local checks on both engines.
See [compatibility](COMPATIBILITY.md) for precise limits. Remote CI and
full bytecode verification remain outstanding.

### 0.0.5 progress

- [x] 0.0.5.1 Typed integer, reference, null and uninitialized slots
- [x] 0.0.5.2 Bounded per-invocation heap
- [x] 0.0.5.3 One-dimensional arrays of int, boolean, byte, char and short
- [x] 0.0.5.4 Linked class sets and cross-class static calls
- [x] 0.0.5.5 Static fields, initialization order and cycles
- [x] 0.0.5.6 Instances, fields and constructors
- [x] 0.0.5.7 Inheritance, virtual calls, casts and type tests
- [x] 0.0.5.8 Interfaces, inherited defaults and interface dispatch

0.0.6 implements [mark and sweep](GARBAGE_COLLECTOR.md) and heap counters.
Both interpreters pass the bounded cyclic graph stress test.

0.0.7 includes built-in exceptions and bounded guest traces. Full verification
and sustained fuzzing remain pending.

0.0.8-dev.1 runs [HelloWorld](../tests/fixtures/HelloWorld.java) on both
desktop engines. The [native library](BYTECODE.md) is limited to selected
operations on literals, console output and manual garbage collection.

### Experimental hardware path

The BVM1 linker, Kotlin/Java hardware API and desktop
simulator pass Blink tests. The ESP8266 SDK adds PWM, UART, I2C and
optional Wi-Fi station mode with single-byte UDP output. An experimental C port executed the same image
on an ESP8266 from RAM. An embedded MyBlink image also ran from Flash
after power cycling. See [hardware evidence](HARDWARE_SUPPORT.md).
0.1.0 adds [embedded function calls](APPLICATION_IMAGE.md) on ESP8266.
The Calls example ran through OTA independently of the USB firmware update.
The separate ESP32-S3 hardware gate remains open.
0.2.0 adds Kotlin string templates, signed byte arrays and integer arrays.
The [Values example](../examples/blink/src/main/kotlin/values/Values.kt)
ran on ESP8266 after OTA and a cold start.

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
* 0.1.0 Embedded static calls, bounded frames, recursion and OTA validation on ESP8266.
* 0.2.0 Strings and primitive arrays in a bounded per-invocation arena.
* 0.3.0 Final Kotlin classes, constructors, instance methods and compacting GC on ESP8266.
* 0.4.0 Kotlin hardware SDK, serial and bus I/O, simulator and persistent settings.
* 0.5–0.9 Networking, RP and STM32 ports, debugger, scheduling, stabilization.
* 1.0 Stable documented profile, SDK and reproducible device builds.
