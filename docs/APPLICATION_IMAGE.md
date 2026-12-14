# BVM1 embedded integer profile

`birchvm build FILE.class --method main --output Blink.bvm` extracts one static
Java 8 method with descriptor ()V. The linker resolves imports by exact owner,
method name and descriptor. It replaces invokestatic pool indices with import
IDs and preserves code offsets. There is no runtime class loading in this
profile. The richer object interpreter still takes class files.

The [Kotlin LCD SDK](../sdk/hardware-api/LCD.md) uses a Gradle preprocessing
step before linking. Its host tool inlines LCD calls and specializes literal
strings. The device executes the resulting integer code and I2C operations.
Earlier firmware may reject code above 1024 bytes or newer instructions.
Rebuild the interpreter with the application when updating.

All multibyte values use big-endian byte order.

| Bytes | Meaning |
| --- | --- |
| 0..3 | ASCII BVM1 |
| 4, 5 | format version 1, runtime profile 1 |
| 6, 7 | local count, stack capacity (each at most 16) |
| 8..9 | code length N, 1 through 4096 |
| 10 | Import bits for IDs 1 through 8, least significant bit first |
| 11 | Import bits for IDs 9 through 11, remaining five bits zero |
| 12..11+N | linked Java bytecode |
| 12+N..15+N | CRC-32/ISO-HDLC over header and code |

Supported instructions are nop, iconst_m1 through iconst_5, bipush, sipush,
iload and istore (indexed and compact forms), iinc, iadd, isub, imul, idiv,
iand, integer comparisons, goto,
invokestatic for the [platform calls](NATIVE_INTERFACE.md) and return.
The verifier checks branch boundaries, stack depth at control-flow merges,
definite assignment, import masks, sizes and checksum. CRC detects corruption
and provides no authenticity. Only run trusted programs.

Run `birchvm simulate Blink.bvm` or `birchvm run Blink.bvm`. The desktop host
allows GPIO2 only, nonnegative delays, 10 seconds total virtual sleep per invocation,
byte UART output and 100000 instructions. Host policies can be stricter than
the image's import requests. There is no JAR linker, general class container
or independent application partition. The ESP8266 Flash build embeds the
image and replaces the firmware on each upload.
