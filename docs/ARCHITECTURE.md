# Execution path

1. Gradle compiles Java fixtures with javac --release 8. The separate Oracle
   program writes host results. Neither interpreter calls Oracle.
2. Kotlin ClassFileParser reads pool entries and raw attributes. RuntimeClass
   belongs to a RuntimeLoader class set and caches resolved methods.
   Bytecode supplies both the disassembler and interpreter.
3. Rust Class borrows the caller's bytes and indexes pool and method offsets.
   The same decoder validates instruction boundaries and executes operands.
   Runtime links the supplied class slice, computes field offsets and
   ancestry masks, and owns per-run static storage. The CLI owns file I/O
   and argument parsing.
4. An invocation creates a bounded guest stack. The caller advances past
   a call before yielding. Active uses that trigger class initialization
   retry their instruction after the guest initializer returns. On return the callee contributes zero or one
   value. The host call stack does not grow with guest recursion.

The educational VirtualMachine retains its own Instruction and StackFrame
types. Its synthetic instructions never enter either class-file interpreter.

See [class loading](CLASS_LOADING.md), [memory model](MEMORY_MODEL.md) and
[ADR 3](adr/0003-linked-classes.md).
