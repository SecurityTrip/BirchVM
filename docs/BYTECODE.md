# Integer bytecode profile

Both interpreters support the following Java 8 instructions.

| Group | Instructions |
| --- | --- |
| Constants | nop, iconst_m1, iconst_0…5, bipush, sipush, ldc and ldc_w (Integer) |
| Locals | iload, istore, their _0…_3 forms, iinc (unsigned index, signed byte delta) |
| Stack | pop, dup, swap |
| Arithmetic | iadd, isub, imul, idiv, irem, ineg |
| Bits | ishl, ishr, iushr, iand, ior, ixor, i2b, i2c, i2s |
| Comparisons | ifeq, ifne, iflt, ifge, ifgt, ifle and all six if_icmp variants |
| Control | goto, goto_w, tableswitch, lookupswitch |
| Calls | invokestatic via Methodref in the current class, ireturn, return |

Offsets are signed, big-endian and relative to the opcode byte. The Kotlin
listing prints absolute byte destinations, decimal pool indices and the
default destination before a switch map. Both engines validate every decoded
destination before entering a method. Integer operations wrap at 32 bits.
Division by zero stops execution. The wide prefix is unsupported.

Semantics follow [JVMS 8 chapter 6](https://docs.oracle.com/javase/specs/jvms/se8/html/jvms-6.html).
Descriptors follow [section 4.3](https://docs.oracle.com/javase/specs/jvms/se8/html/jvms-4.html#jvms-4.3).
