# Compatibility

## Baseline audit (ed087e5)

Gradle build succeeded on Windows with the JDK 21 toolchain. No test sources.
The checked-in Main.class is version 52.0. Its calculate(II)I exercises
locals, multiplication, addition and division. The original interpreter also
handles nop, iconst_m1 through iconst_5, bipush, sipush, indexed and compact
iload/istore, pop, dup, swap, isub, irem, ineg, ireturn and return.
It has one frame, unchecked operand reads and local indices, no pool access,
branches or calls. The parser reads big-endian class structures, modified UTF
via DataInputStream, Java 8 pool tags including two-slot constants, raw
attributes and separately parsed Code. It did not enforce version, exact
consumption or a practical attribute size limit.

The separate educational VirtualMachine uses Instruction, Opcode and StackFrame.
It has PUSH, ADD, SUB, MUL, DIV, PRINT, HALT, DUP, POP, SWAP, STORE, LOAD,
JUMP, JZ, CALL and RETURN (no JNZ). Its absolute jumps and guest calling
convention do not apply to class files. It is not used by JVM tests.
