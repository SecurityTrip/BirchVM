# BirchVM

BirchVM runs a small Java 8 bytecode profile in a Kotlin reference interpreter
and an allocation-free Rust core. The first target is a predictable integer
runtime for embedded applications. The desktop CLI runs compiled methods
without a JDK. Hardware APIs, firmware and a Kotlin guest runtime are future work.

## Run a method

Install stable Rust with Cargo and a JDK (21 recommended for the Gradle build).
From the repository root, compile a Java source file and run the native VM.

```sh
javac --release 8 -d build/example tests/fixtures/RecursiveFactorial.java
cargo run --release -- run build/example/RecursiveFactorial.class --method calculate --descriptor "(I)I" --arg 5
```

The result is **120**. To install the binary on your Cargo path, run
`cargo install --locked --path crates/birchvm-cli`. The installed command is
`birchvm run FILE.class --method NAME --descriptor DESC` followed by one
`--arg INT` per parameter, in declaration order. A void return prints nothing.
Errors go to stderr with a nonzero exit status.

## Compare engines

```sh
bash gradlew build
bash gradlew run
bash gradlew run --args="build/fixtures/RecursiveFactorial.class calculate (I)I --disassemble"
cargo test --workspace --locked
```

On Windows use `./gradlew.bat` instead of `bash gradlew`. The Gradle run task
defaults to the same factorial example. The tests compile fresh Java 8 classes
and use OpenJDK only to generate independent expected values.

## Try arrays

After the Gradle build, run the same method in both engines.

```sh
bash gradlew run --args="build/fixtures/ArraySum.class calculate (I)I 100"
cargo run --release -- run build/fixtures/ArraySum.class --method calculate --descriptor "(I)I" --arg 100
```

Both return **5050**. The [example](tests/fixtures/ArraySum.java) fills an
int array, then sums it with a Java enhanced for loop. One-dimensional
boolean, byte, char and short arrays are supported too. Arrays can cross
same-class method calls. The default array heap is 16 KiB per invocation.

## Scope

Windows x86-64 is locally tested. CI targets Windows, Linux and macOS.
The core cross-compiles for Cortex-M0+, with no board execution claim.
Use trusted classes with static int parameters and int or void results.
The Kotlin host implementation does not imply Kotlin guest library support.

* [Compatibility and baseline audit](docs/COMPATIBILITY.md)
* [Instruction profile](docs/BYTECODE.md)
* [Architecture](docs/ARCHITECTURE.md) and [memory](docs/MEMORY_MODEL.md)
* [Tests](docs/TESTING.md) and [roadmap](docs/ROADMAP.md)
* [Hardware status](docs/HARDWARE_SUPPORT.md) and [porting](docs/PORTING_GUIDE.md)
* [Security](SECURITY.md)

Apache-2.0 is proposed. The checkout has no project license grant yet.
