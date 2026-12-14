# BVM1 embedded integer profile

`birchvm build FILE.class --method main --output Blink.bvm` starts with a
static Java 8 method with descriptor ()V and follows reachable static calls
within that class. The Rust linker accepts integer arguments and integer
or void results. It replaces invokestatic pool indices with import or method
IDs and preserves intra-method code offsets. There is no runtime class loading.

The [Gradle frontend](../sdk/hardware-api/src/lcdTools/java/GuestMethods.java)
first collects Kotlin functions across files in the compiled application.
It resolves overloads by original owner, name and descriptor, then lowers
Boolean to integer slots. The entry is always method zero. Recursion does
not duplicate bytecode. Instance methods and object parameters are outside
the embedded profile.

The [Kotlin LCD SDK](../sdk/hardware-api/LCD.md) uses a Gradle preprocessing
step before linking. Its host tool inlines LCD calls and specializes literal
strings. The device executes the resulting integer code and I2C operations.
Earlier firmware may reject code above 1024 bytes or newer instructions.
Rebuild the interpreter with the application when updating.

All multibyte values use big-endian byte order.

| Bytes | Meaning |
| --- | --- |
| 0..3 | ASCII BVM1 |
| 4, 5 | format version 1, runtime profile 1 or 2 |
| 6, 7 | Profile 1 local count and stack capacity, or profile 2 method count and zero |
| 8..9 | payload length N, 1 through 4096 |
| 10 | Import bits for IDs 1 through 8, least significant bit first |
| 11 | Import bits for IDs 9 through 11, remaining five bits zero |
| 12..11+N | profile 1 bytecode or profile 2 directory and bytecode |
| 12+N..15+N | CRC-32/ISO-HDLC over header and payload |

Profile 2 starts with 1 to 32 six-byte records followed by concatenated
method bodies. Each record contains a 16-bit exclusive end relative to
the first byte of code, then one byte each for locals, stack capacity,
argument count and result count (0 or 1). Ends strictly increase and the
last end consumes the remaining payload. Method zero takes and returns
no values. An invokestatic operand of 0x8000 plus the method index calls
guest code. Low IDs remain native imports across both profiles.

Each of 16 frames including main holds up to 16 locals and 16 stack slots.
Arguments populate locals in declaration order. The caller retains the
operand prefix and resumes after the call with the optional result pushed.
Stack overflow stops execution. Step and sleep budgets cover the whole tree.

Supported instructions are nop, iconst_m1 through iconst_5, bipush, sipush,
iload and istore (indexed and compact forms), iinc, iadd, isub, imul, idiv,
irem, ineg, iand, pop, integer comparisons, goto, invokestatic for guest
functions or [platform calls](NATIVE_INTERFACE.md), ireturn and return.
Profile 2 also supports getstatic and putstatic for five LCD driver fields
(address, light, control, width, height). These slots reset on each entry.
The verifier checks branch boundaries, stack depth at control-flow merges,
definite assignment, import masks, sizes and checksum. CRC detects corruption
and provides no authenticity. Only run trusted programs.

Run `birchvm simulate Blink.bvm` or `birchvm run Blink.bvm`. The desktop host
allows GPIO2 only, nonnegative delays, 10 seconds total virtual sleep per invocation,
byte UART output and 100000 instructions. Host policies can be stricter than
the image's import requests. The [OTA receiver](../platforms/esp8266/FLASH.md#kotlin-ota-over-wi-fi)
stores two application slots alongside the built-in image.
