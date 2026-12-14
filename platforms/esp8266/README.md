# ESP8266 RAM probe

For persistent installation see the [Flash guide](FLASH.md).

This experimental LX106 port executes the BVM1 subset from RAM. It uses
a small freestanding C interpreter for this target. The no_std Rust core
provides the host linker, verifier and simulator. The object VM and GC do
not run on the ESP8266.

## Reproduce

Use the [ESP8266 Arduino package index](https://arduino.esp8266.com/stable/package_esp8266com_index.json)
to install the matching xtensa-lx106-elf-gcc tools on PATH. The tested
compiler is 3.1.0-gcc10.3-e5f9fec, GCC 10.3.0. Use Python in an isolated
environment with esptool 5.7.0. Run from the repository root.

```sh
bash gradlew :examples:blink:simulate
python platforms/esp8266/ram.py examples/blink/build/Blink.bvm
```

These steps verify the guest with the Rust simulator, embed its bytes,
link the interpreter and check segment ranges. Pass `--gcc ABSOLUTE_PATH`
to use a compiler outside PATH.

**Board operation** requires a trusted application, a resettable ESP8266
board, working USB serial and GPIO2 free or connected only to the intended
LED. Running the following command interrupts the previous application.
Substitute the correct port. The script resets, detects the chip, downloads
to RAM using the ROM protocol, collects UART output in build/esp8266/uart.log
and resets again. It issues no flash erase or write commands.

```sh
python platforms/esp8266/ram.py examples/blink/build/Blink.bvm --port COM3
```

A reset does not preserve the RAM application. Only GPIO2 is enabled.
GPIO2 is sampled after each write. Time.sleep uses the ROM delay routine.
Pin state readback does not measure timing accuracy. The UART status channel
is shared with application UART output, so its messages are diagnostic only.
See the [hardware record](../../docs/HARDWARE_SUPPORT.md) and
[Espressif RAM loading guide](https://docs.espressif.com/projects/esptool/en/latest/esp8266/esptool/advanced-commands.html).
Register and ROM symbol references are the ESP8266 Arduino core
[peripheral definitions](https://github.com/esp8266/Arduino/blob/master/cores/esp8266/esp8266_peri.h)
and [ROM addresses](https://github.com/esp8266/Arduino/blob/master/tools/sdk/ld/eagle.rom.addr.v6.ld).
