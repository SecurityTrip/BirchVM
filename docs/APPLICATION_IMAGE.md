# BVM1 embedded integer profile

`birchvm build FILE.class --method main --output Blink.bvm` starts with a
static Java 8 method with descriptor ()V and follows reachable static calls
within that class. The Rust linker accepts integer arguments and integer
or void results. It replaces invokestatic pool indices with import or method
IDs and preserves intra-method code offsets. There is no runtime class loading.

The [Gradle frontend](../sdk/hardware-api/src/lcdTools/java/GuestMethods.java)
first collects Kotlin functions across files in the compiled application.
It resolves overloads by original owner, name and descriptor, then lowers
Boolean, Byte and Char to integer slots. String, IntArray and ByteArray
use checked handles. The entry is always method zero. Recursion does
not duplicate bytecode. General class instances are outside this profile.

The [Kotlin LCD SDK](../sdk/hardware-api/LCD.md) uses a Gradle preprocessing
step before linking. Its host tool inlines LCD calls and specializes literal
strings. The device executes the resulting integer code and I2C operations.
Earlier firmware may reject code above 1024 bytes or newer instructions.
Rebuild the interpreter with the application when updating.

All multibyte values use big-endian byte order.

| Bytes | Meaning |
| --- | --- |
| 0..3 | ASCII BVM1 |
| 4, 5 | format version 1, runtime profile 1, 2 or 3 |
| 6, 7 | Profile 1 local count and stack capacity, otherwise method count and zero |
| 8..9 | payload length N, 1 through 4096 |
| 10 | Import bits for IDs 1 through 8, least significant bit first |
| 11 | Import bits for IDs 9 through 11, remaining five bits zero |
| 12..11+N | profile 1 bytecode or a method directory and bytecode |
| 12+N..15+N | CRC-32/ISO-HDLC over header and payload |

Profiles 2 and 3 start with 1 to 32 six-byte records followed by concatenated
method bodies. Each record contains a 16-bit exclusive end relative to
the first byte of code, then one byte each for locals, stack capacity,
argument count and result count (0 or 1). Ends strictly increase and the
last end consumes the remaining payload. Method zero takes and returns
no values. An invokestatic operand of 0x8000 plus the method index calls
guest code. Low IDs remain native imports across all profiles.

Each of 16 frames including main holds up to 16 locals and 16 stack slots.
Arguments populate locals in declaration order. The caller retains the
operand prefix and resumes after the call with the optional result pushed.
Stack overflow stops execution. Step and sleep budgets cover the whole tree.

Supported instructions are nop, iconst_m1 through iconst_5, bipush, sipush,
iload and istore (indexed and compact forms), iinc, iadd, isub, imul, idiv,
irem, ineg, iand, pop, integer comparisons, goto, invokestatic for guest
functions or [platform calls](NATIVE_INTERFACE.md), ireturn and return.
Profiles 2 and 3 also support getstatic and putstatic for five LCD driver fields
(address, light, control, width, height). These slots reset on each entry.
The verifier checks branch boundaries, stack depth at control-flow merges,
definite assignment, import masks, sizes and checksum. CRC detects corruption
and provides no authenticity. Only run trusted programs.

Run `birchvm simulate Blink.bvm` or `birchvm run Blink.bvm`. The desktop host
allows GPIO2 only, nonnegative delays, 10 seconds total virtual sleep per invocation,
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

The arena resets on entry. There is no mid-cycle collection. Invalid handles,
wrong kinds, negative lengths, invalid indices and exhausted budgets stop
the invocation. The simulator reports the error before OTA for the path
it executes. Nullable references, generic arrays and arbitrary standard
library methods are unsupported.
