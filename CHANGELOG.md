# Unreleased

## 0.0.8-dev.1

* Added mark-and-sweep collection, heap statistics and cyclic graph tests.
* Added built-in exceptions, handler validation and guest traces.
* Implemented literal strings, String.length and System.out.println on both hosts.
* Linked Java and Kotlin Blink images and tested RAM execution on ESP-12E.
  See docs/HARDWARE_SUPPORT.md for the experimental port and remaining gates.

## 0.0.5-dev.8

* Added closed class sets, field resolution, class initialization and per-run statics.
* Added instances, constructors, inheritance, checked casts, virtual calls and Java 8 interface defaults.
* Both desktop commands accept --class FILE and --classpath DIR. Single-class APIs remain available.
* Added differential object tests and failure cases. See docs/CLASS_LOADING.md for profile limits.

## Earlier development

* Added tagged slots, bounded heaps and one-dimensional int, boolean, byte,
  short and char arrays in both interpreters. Same-class helpers can pass
  and return array references. Host entry signatures remain integer-only.
* Kotlin JvmStackFrame.locals is now private to prevent untyped writes.
  Pass integer arguments through BytecodeInterpreter.execute. The legacy
  stackSnapshot helper accepts only integer stacks. Rust Vm now reserves
  4096 heap words by default and uses larger tagged slots.

* Added Java 8 control flow, static calls, recursion, disassembly and descriptor parsing to the Kotlin reference.
* Added the Rust no_std integer interpreter, native run command, common fixtures and CI.
* ClassFileParser now enforces 52.0, complete consumption and a 16 MiB limit.
  Recompile guest sources with javac --release 8. The Kotlin entry point
  now defaults to a generated recursive factorial fixture.
