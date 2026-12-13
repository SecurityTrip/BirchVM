# Class loading

Input is one 52.0 class. Both engines require a direct Object superclass,
no implemented interfaces and no class initializer. Resolution uses owner,
name and exact descriptor. There is no class path, inheritance search,
interface dispatch or dynamic loading. Synchronized, abstract and native
methods and Code with exception handlers are excluded.

Kotlin uses DataInputStream.readUTF for modified UTF-8. Its descriptor parser
handles fields, arrays, references, all primitives and void results, including
the two-slot rule. Execution accepts only I parameters and I or V results.
Rust compares raw modified UTF-8 bytes against the integer profile and skips
unneeded pool payloads. Use ASCII identifiers for portable CLI calls.

Unknown attributes are length-delimited. Unused references, stack maps,
definite assignment, access rules and full type flow are not verified.
An unused method can contain unsupported instructions. A requested method
must decode in full, including unreachable code.
