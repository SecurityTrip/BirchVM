# Unreleased

* Added Java 8 control flow, static calls, recursion, disassembly and descriptor parsing to the Kotlin reference.
* Added the Rust no_std integer interpreter, native run command, common fixtures and CI.
* ClassFileParser now enforces 52.0, complete consumption and a 16 MiB limit.
  Recompile guest sources with javac --release 8. The Kotlin entry point
  now defaults to a generated recursive factorial fixture.
