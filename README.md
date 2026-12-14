# BirchVM

BirchVM runs a small Java 8 bytecode profile in a Kotlin reference interpreter
and an allocation-free Rust core. The first target is a predictable
runtime for embedded applications. The desktop CLI runs compiled methods
without a JDK. The separate [BVM1 profile](docs/APPLICATION_IMAGE.md) runs a Kotlin
or Java Blink application in a simulator and on one tested ESP8266 board.

## Write your first blinker

Edit [MyBlink.kt](examples/blink/src/main/kotlin/mine/MyBlink.kt). The ESP8266
Flash runtime repeats one invocation of main per cycle. Preview with
`gradlew.bat preview` on Windows. See the [Flash guide](platforms/esp8266/FLASH.md)
before writing a board.

After [one-time OTA pairing](platforms/esp8266/FLASH.md#kotlin-ota-over-wi-fi),
run `gradlew.bat ota -Papp=MyBlink` to install your edits over the LAN.
Use `gradlew.bat ota -Papp=Web` to return to the LCD and LED control panel.

## Kotlin functions on ESP8266

BirchVM 0.1.0 adds bounded static calls to the embedded interpreter.
[Calls.kt](examples/blink/src/main/kotlin/calls/Calls.kt) calls recursive
functions from [Math.kt](examples/blink/src/main/kotlin/calls/Math.kt),
prints their results and pulses GPIO2 twice. Run `gradlew.bat preview -Papp=Calls`
or [install over Wi-Fi](platforms/esp8266/FLASH.md#kotlin-function-calls).

## Hardware SDK

The [0.4.0 Kotlin device guide](sdk/hardware-api/DEVICES.md) covers GPIO,
PWM, A0, UART, I²C, SPI, LCD and persistent integer settings. After pairing
an ESP-12E with the updated receiver and an LCD, use
`gradlew.bat ota -Papp=Store` to write the demo value to slot 15, followed
by `gradlew.bat ota -Papp=Hardware` to read it.

## Write to a character LCD

The [Kotlin LCD SDK](sdk/hardware-api/LCD.md) drives a PCF8574T backpack
over I2C. Preview the two-line example with `gradlew.bat preview -Papp=Lcd`.

## Strings and arrays on ESP8266

BirchVM 0.2.0 supports Kotlin string templates, IntArray and ByteArray in
the embedded profile. [Values.kt](examples/blink/src/main/kotlin/values/Values.kt)
passes arrays and strings between functions and prints two calculated lines.
Use `gradlew.bat preview -Papp=Values` or
[upload over Wi-Fi](platforms/esp8266/FLASH.md#strings-and-arrays).

## Classes and garbage collection on ESP8266

BirchVM 0.3.0 runs constructors, properties and methods on final Kotlin
classes. [Objects.kt](examples/blink/src/main/kotlin/objects/Objects.kt)
creates 100 pairs of cyclically linked nodes on a 32-object heap, keeps a
counter alive through a holder and prints the collection statistics.
Run `gradlew.bat preview -Papp=Objects` or
[upload over Wi-Fi](platforms/esp8266/FLASH.md#classes-and-heap).

## Run Kotlin Blink

```sh
bash gradlew :examples:blink:simulate
```

This compiles [Blink.kt](examples/blink/src/main/kotlin/Blink.kt), links
examples/blink/build/Blink.bvm and simulates four GPIO2 cycles. The
[ESP8266 RAM probe](platforms/esp8266/README.md) runs the same bytes
on the device. Read the hardware requirements before resetting a board.

## Hello World

After `bash gradlew build`, run the [Java example](tests/fixtures/HelloWorld.java)
with the native desktop CLI.

```sh
cargo run --release -- run build/fixtures/HelloWorld.class --method main --descriptor "()V"
```

This prints `Hello, BirchVM!`, its length (15), -42 and a blank line.
BirchVM calls the no-argument overload. OpenJDK can run the same example
with `java -cp build/fixtures HelloWorld` through the String[] wrapper.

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
method and class boundaries. Arrays and instances share a 16 KiB heap by default.

## Run a multi-class application

The [object example](tests/fixtures/ObjectDemo.java) compiles into multiple
class files. From the repository root, run these after the Gradle build.

```sh
bash gradlew run --args="build/fixtures/ObjectDemo.class evaluate (I)I 3 --classpath build/fixtures"
cargo run --release -- run build/fixtures/ObjectDemo.class --classpath build/fixtures --method evaluate --descriptor "(I)I" --arg 3
```

Both return **32**. Change 3 to -3 for **-18**. The sign selects one of two
implementations of Operation. The example exercises superclass construction,
field hiding, virtual dispatch, a cast and an interface call. Method
`defaults(I)I` returns **144** for 3 and tests interface initialization.

Use repeated `--class FILE` arguments for explicit dependencies. The optional
`--classpath DIR` loads all class files under a directory. Keep that directory
dedicated to the application. See [class loading](docs/CLASS_LOADING.md).

## Scope

Windows x86-64 is locally tested. CI targets Windows, Linux and macOS.
The core cross-compiles for Cortex-M0+, with no Cortex-M board execution claim.
Use trusted classes with static int parameters and int or void results.
The Kotlin host implementation does not imply Kotlin guest library support.

* [Compatibility and baseline audit](docs/COMPATIBILITY.md)
* [Instruction profile](docs/BYTECODE.md)
* [Architecture](docs/ARCHITECTURE.md) and [memory](docs/MEMORY_MODEL.md)
* [Tests](docs/TESTING.md) and [roadmap](docs/ROADMAP.md)
* [Hardware status](docs/HARDWARE_SUPPORT.md) and [porting](docs/PORTING_GUIDE.md)
* [Security](SECURITY.md)

Apache-2.0 is proposed. The checkout has no project license grant yet.
