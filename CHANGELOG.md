# Unreleased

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
