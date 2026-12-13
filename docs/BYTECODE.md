# Java 8 object bytecode profile

Both interpreters support the following Java 8 instructions.

| Group | Instructions |
| --- | --- |
| Constants | nop, iconst_m1, iconst_0…5, bipush, sipush, ldc and ldc_w (Integer and String literals) |
| Locals | iload, istore, their _0…_3 forms, iinc (unsigned index, signed byte delta) |
| Stack | pop, dup, dup_x1, dup2, swap |
| Arithmetic | iadd, isub, imul, idiv, irem, ineg |
| Bits | ishl, ishr, iushr, iand, ior, ixor, i2b, i2c, i2s |
| Comparisons | ifeq, ifne, iflt, ifge, ifgt, ifle and all six if_icmp variants |
| Control | goto, goto_w, tableswitch, lookupswitch, athrow |
| Calls | invokestatic, invokespecial, invokevirtual, invokeinterface, ireturn, areturn, return |
| Objects | new, getfield, putfield, getstatic, putstatic, checkcast, instanceof |
| References | aconst_null, aload, astore, their _0 through _3 forms, ifnull, ifnonnull, if_acmpeq, if_acmpne |
| Arrays | newarray, arraylength, iaload, iastore, baload, bastore, caload, castore, saload, sastore |

Array stores narrow to the element type. Boolean stores keep the low bit.
Byte and short loads sign-extend. Char loads zero-extend. Only category-one
slots are supported. Expressions requiring dup_x2 remain outside this subset.

Offsets are signed, big-endian and relative to the opcode byte. The Kotlin
listing prints absolute byte destinations, decimal pool indices and the
default destination before a switch map. Both engines validate every decoded
destination before entering a method. Integer operations wrap at 32 bits.
Division by zero raises ArithmeticException. The wide prefix is unsupported.

## Minimal native library

String literals support nonzero BMP characters excluding surrogates.
String.length() returns the UTF-16 unit count. System.out.println accepts
a string (including null), an int or no argument. Rust hosts supply a
synchronous `Vm::output` callback. The CLI writes one line per call.
Kotlin uses the `output` constructor argument, defaulting to println.
Literal and stream references cannot be stored in instance fields.

## Exceptions

Both engines validate exception table boundaries and search in declaration
order, using the call instruction in the caller. A handler retains locals
and receives the throwable as its only operand. Catch-all entries work.
Uncaught faults report method locations via Kotlin diagnostics or Rust
`Vm::trace()`. An escaping class initializer failure terminates the run.

Built-ins support no-argument construction, rethrow and standard parent
types for ArithmeticException, NullPointerException, IllegalArgumentException,
ArrayIndexOutOfBoundsException, NegativeArraySizeException, ClassCastException,
StackOverflowError and OutOfMemoryError. These compact references cannot
be stored in instance fields. Messages, causes and custom subclasses are
outside the profile. Invalid bytecode and exhausted instruction budgets
remain host errors. BVM1 rejects handler tables.

Semantics follow [JVMS 8 chapter 6](https://docs.oracle.com/javase/specs/jvms/se8/html/jvms-6.html).
Descriptors follow [section 4.3](https://docs.oracle.com/javase/specs/jvms/se8/html/jvms-4.html#jvms-4.3).
