# BVM1 embedded integer profile

`birchvm build FILE.class --method main --output Blink.bvm` starts with a
static Java 8 method with descriptor ()V and follows reachable static calls
within that class. The Rust linker accepts integer arguments and integer
or void results. It replaces invokestatic pool indices with import or method
IDs and preserves intra-method code offsets. There is no runtime class loading.

The [Gradle frontend](../sdk/hardware-api/src/lcdTools/java/GuestMethods.java)
first collects Kotlin functions across files in the compiled application.
It resolves overloads by original owner, name and descriptor, then lowers
Boolean, Byte and Char to integer slots. Strings, primitive arrays and
supported class instances use checked handles. The entry is always method
zero. Recursion does not duplicate bytecode.

The [Kotlin LCD SDK](../sdk/hardware-api/LCD.md) uses a Gradle preprocessing
step before linking. Its host tool inlines LCD calls and specializes literal
strings. The device executes the resulting integer code and I2C operations.
Earlier firmware may reject code above 1024 bytes or newer instructions.
Rebuild the interpreter with the application when updating.

All multibyte values use big-endian byte order.

| Bytes | Meaning |
| --- | --- |
| 0..3 | ASCII BVM1 |
| 4, 5 | format version 1, runtime profile 1 through 4 |
| 6, 7 | Profile 1 local count and stack capacity, otherwise method count and zero |
| 8..9 | payload length N, 1 through 4096 |
| 10 | Import bits for IDs 1 through 8, least significant bit first |
| 11 | Import bits for IDs 9 through 11 and the board extension at bit 3, high four bits zero |
| 12..11+N | profile 1 bytecode or a method directory and bytecode |
| 12+N..15+N | CRC-32/ISO-HDLC over header and payload |

Profiles 2 through 4 start with 1 to 32 six-byte records followed by concatenated
method bodies. Each record contains a 16-bit exclusive end relative to
the first byte of code, then one byte each for locals, stack capacity,
argument count and result count (0 or 1). Ends strictly increase and the
last end consumes the remaining payload. Method zero takes and returns
no values. An invokestatic operand of 0x8000 plus the method index calls
guest code. Low IDs remain native imports across all profiles. The
[board extension](NATIVE_INTERFACE.md#board-extension) uses 0x3000 through
0x300C and requires import mask 0x0800.

Each of 16 frames including main holds up to 16 locals and 16 stack slots.
Arguments populate locals in declaration order. The caller retains the
operand prefix and resumes after the call with the optional result pushed.
Stack overflow stops execution. Step and sleep budgets cover the whole tree.

Supported instructions are nop, iconst_m1 through iconst_5, bipush, sipush,
iload and istore (indexed and compact forms), iinc, iadd, isub, imul, idiv,
irem, ineg, iand, pop, integer comparisons, goto, invokestatic for guest
functions or [platform calls](NATIVE_INTERFACE.md), ireturn and return.
Profiles 2 through 4 also support getstatic and putstatic for five LCD driver fields
(address, light, control, width, height). These slots reset on each entry.
The verifier checks branch boundaries, stack depth at control-flow merges,
definite assignment, import masks, sizes and checksum. CRC detects corruption
and provides no authenticity. Only run trusted programs.

Run `birchvm simulate Blink.bvm` or `birchvm run Blink.bvm`. The desktop host
allows GPIO2, 12, 13, 14 and 16, nonnegative delays, 10 seconds total virtual sleep per invocation,
byte UART output and 100000 instructions. Host policies can be stricter than
the image's import requests. The [OTA receiver](../platforms/esp8266/FLASH.md#kotlin-ota-over-wi-fi)
stores two application slots alongside the built-in image.

## Profile 3 values

The [Gradle adapter](../sdk/hardware-api/src/lcdTools/java/ValueLowering.java)
lowers supported operations before the Rust linker. Use Gradle for Kotlin
classes with arrays or strings. Profile 3 adds dup, dup2, swap, i2b, i2c and
the following invokestatic operands. They are internal operations and do
not consume hardware import bits.

| IDs (hex) | Operations in order |
| --- | --- |
| 4000–4002 | Allocate IntArray, allocate ByteArray, array size |
| 4003–4006 | Read int, read signed byte, store int, store low eight bits |
| 4007–400B | Create builder, append Char, Int, Boolean, String |
| 400C–400F | Finish string, UTF-16 length, code unit at index, equality |

Each invocation shares a fixed arena across calls. It holds up to 32 objects
and 512 cells in total. Each array element or UTF-16 code unit consumes one
32-bit cell, including bytes. Empty arrays consume an object. Literals,
intermediate strings and compiler-generated builders count toward the budget.
Finishing a builder freezes its contents. Handles remain valid as other
builders grow. Strings compare by content and arrays by identity.

The arena resets on entry. From 0.3.0, allocation pressure can trigger
[collection](GARBAGE_COLLECTOR.md#embedded-bvm1-heap) during execution. Invalid handles,
wrong kinds, negative lengths, invalid indices and exhausted budgets stop
the invocation. The simulator reports the error before OTA for the path
it executes. Generic arrays and arbitrary standard library methods are unsupported.

## Profile 4 instances

The Gradle frontend resolves final classes from the Kotlin source set.
Each must directly extend java.lang.Object and have no static initializer.
The frontend assigns class numbers 1 through 127. Each class can declare
up to 16 instance fields. Instance calls use the existing bounded method
table with the receiver in local zero. Constructors run as guest code
after a zero-filled allocation. Method entry and field access check the
receiver's class. Handle zero represents null. Null tests and reference
identity comparisons lower to integer branches.

| IDs (hex) | Operations in order |
| --- | --- |
| 4010 | Allocate instance using (class number << 5) plus field count |
| 4011–4014 | Read and write scalar fields, read and write reference fields |
| 4015–4018 | Collect, collection count, allocated object count, free cells |
| 4019 | Check receiver against class number |

Field operands use (class number << 5) plus the zero-based field index.
The compiler emits the reference or scalar operation from the declared
field descriptor. Use Int, Byte, Char, Boolean, String, IntArray, ByteArray
and references to supported application classes. Inheritance, interface
dispatch, Kotlin singleton initialization, arbitrary casts, exception
handling and reflection are outside this embedded profile.
