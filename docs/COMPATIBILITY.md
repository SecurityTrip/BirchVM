# Compatibility

## Current development build

The Kotlin reference and Rust core implement the [Java 8 object profile](BYTECODE.md)
for 52.0 classes and [multi-class execution](CLASS_LOADING.md). Both match
OpenJDK on the 441 vectors in [the test suite](TESTING.md). The Arithmetic
fixture exercises the original calculation. No JDK is used by the native CLI.

| Target | Local evidence |
| --- | --- |
| Windows x86-64 | Gradle and Cargo tests, native release CLI |
| Linux x86-64, macOS ARM64, wasm32-unknown-unknown | Rust core cross-build only |
| thumbv6m-none-eabi | Rust core release cross-build only |
| ESP-12E (ESP8266) | BVM1 RAM and Flash, cold boot, LED blink, PWM fade, UART readback and I2C transfers to PCF8574T |
| ESP32-S3, RP2040, RP2350, STM32 | No board port or physical tests |

See [hardware evidence](HARDWARE_SUPPORT.md) for the distinction between the two engines.

Supported arrays are one-dimensional int, byte, boolean, char and short arrays.
Class instances, int and reference fields, constructors, abstract classes,
inheritance, virtual calls and interface defaults are supported.
Built-in exceptions support [ordered handlers and rethrow](BYTECODE.md).
No reference arrays, custom throwable classes,
JARs or complete Java/Kotlin libraries. The [BVM1](APPLICATION_IMAGE.md)
Blink profile provides GPIO2, timers, UART, PWM, I2C and outbound UDP
through a [separate SDK](NATIVE_INTERFACE.md).
See [resource limits](MEMORY_MODEL.md). CI is configured and awaits remote execution.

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
