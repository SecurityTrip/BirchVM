# Hardware evidence

## 0.4.0 Hardware SDK on ESP-12E, 2026-12-15

The installer verified the 335712-byte runtime and provisioned OTA.
The [Kotlin SDK tests](../sdk/hardware-api/DEVICES.md) used the same
ESP-12E with a PCF8574T at 0x27. Results from separate OTA applications
were as follows.

| Example | Evidence |
| --- | --- |
| Console | UART0 echoed 0x5A, 0x00 and 0xFF on COM3. GPIO2 with pull-up read high. A0 returned 18, 18 and 10 without a calibrated source. |
| Loopback | With D6 wired to D7, nine UART reports indicated all four SPI modes passed at a requested 1 MHz. Each mode exchanged 00 55 AA FF and a separate 5A. |
| Store | Saved integer 42 to settings slot 15. |
| Hardware | After changing apps and cycling power, the operator confirmed Flash: 42, I2C OK and the bright, off and dim LED sequence. The LCD test wrote to the PCF8574T and requested one byte back. |

The PWM duty command was 191/255 on an active-low LED. Output timing
and ADC accuracy were not measured. SPI was tested by loopback only.
Register-addressed I²C used a simulator. A host NOR model tested torn
appends, rollover, readback and skipped duplicate settings writes.

## 0.3.0 Classes and compacting GC on ESP-12E, 2026-12-15

The USB installer verified a 332384-byte firmware. The OTA receiver
activated [Objects.kt](../examples/blink/src/main/kotlin/objects/Objects.kt)
from a 1821-byte BVM1 image. HTTP health matched ID `79e982eb33dd3eec`.
The operator confirmed `Count: 100` and `GC: 7 Live: 2` on the LCD after
a power cycle. This exercises 100 pairs of unreachable cyclic objects,
a live reference from Holder to Counter, six automatic collections and one
explicit collection. GC pause duration and long-term stability were not measured.

## 0.2.0 Strings and arrays on ESP-12E, 2026-12-15

The USB installer verified the 330608-byte OTA runtime. The station then
activated [Values.kt](../examples/blink/src/main/kotlin/values/Values.kt)
over Wi-Fi. The image was 1694 bytes, ID `932f11eec927022c`. HTTP health
matched the OTA receipt. The operator confirmed `Sum(3) = 42` and
`Byte[1] = -7` on the 16×2 display after power cycling. The host simulator
matched all 186 I²C writes. Allocation and index failures were tested on
the host only.

## 0.1.0 Kotlin function calls on ESP-12E, 2026-12-15

The USB installer verified the updated 329312-byte OTA runtime. Its built-in
profile 1 Web app started and the station accepted a profile 2 image over Wi-Fi.
The [Calls example](../examples/blink/src/main/kotlin/calls/Calls.kt)
uses cross-file recursion, two-argument helpers, Boolean and integer results,
and shared LCD state. The final image was 2124 bytes. Both the OTA receipt
and HTTP health reported `976f0edf7ba19a76`. The operator confirmed
`5! = 120`, `fib(8) = 21` and two flashes on GPIO2 after a power cycle.
The simulator verified both LCD byte sequences and predicted two 120 ms
pulses in a 2500 ms cycle. Physical timing was not measured.
The RAM probe compiled with MyBlink. The frame limit and malformed method
directories were tested on the host.

## ESP-12E Flash and cold start, 2026-12-14

The [MyBlink](../examples/blink/src/main/kotlin/mine/MyBlink.kt) example ran
from internal firmware storage on one ESP8266EX with 4 MiB SPI Flash.
The [Gradle upload](../platforms/esp8266/FLASH.md) used COM3 with CH340
3.7.2022.1, esptool 5.7.0, PlatformIO 6.1.18, espressif8266 4.2.1,
Arduino 3.1.2 and GCC 10.3.0. The host backed up and verified the original
4 MiB, wrote 278560 bytes at offset zero and verified the result.
A subsequent upload skipped writing identical data and verified it again.

The application emitted this UART sequence after reset at 115200 baud.

```text
BIRCHVM FLASH f4bf83d92f3d63ec
GPIO2=0
GPIO2=1
BIRCHVM OK
GPIO2=0
GPIO2=1
```

The operator disconnected power and observed recurring short LED pulses
after reconnecting without a host launch. Requested low and high durations
were 150 and 850 ms. Precise timing was not measured.

| File | SHA-256 |
| --- | --- |
| MyBlink.bvm | f4bf83d92f3d63ec84795ef8650718f9f3515879c8617de0d2ea01419f9c1f40 |
| firmware.bin | 402ea2849955585ef8495bc63a13fba9d844cc704d5853904ddf389e2e35f8b7 |

The separate Hardware fixture exercised PWM, byte UART, I2C, Wi-Fi station
and outbound UDP in the simulator. The network firmware compiled with dummy
configuration and was not deployed. Packet delivery remains untested.
The Flash port uses the same integer interpreter
as the RAM probe. The full Rust VM has not run on this board.

## ESP-12E PWM, 2026-12-14

The [Fade example](../examples/blink/src/main/kotlin/fade/Fade.kt) generated
171 GPIO2 PWM writes in the simulator, with a 3000 ms nominal period.
The host verified all 278752 firmware bytes on COM3. The board reported
`BIRCHVM FLASH f1adbd59fe1ce6c8` and `BIRCHVM OK` after reset. The operator
confirmed that the LED gradually brightened and dimmed. PWM frequency and
duty accuracy were not measured with an instrument.

## ESP-12E I2C and LCM1602, 2026-12-14

The operator connected one PCF8574T backpack to 3.3 V, SDA GPIO4 and
SCL GPIO5. Scan (a5f2d3eeac958446) reported one device at 0x27 twice.
The LCD demo (3e43d306170c366f) completed a cycle with BIRCHVM OK.
Each of its 84 writes checks for a successful I2C transfer. The host
test independently verified the simulated byte sequence for BirchVM.

The operator saw very faint text at the end of the contrast adjustment.
The exact visible characters, operation at rated LCD supply voltage and
the separate Backlight demo have not been independently verified.

## Kotlin LCD SDK on ESP-12E, 2026-12-14

With VCC back on 3.3 V, the SDK example at 0x27 ran from Flash.
The host verified 280656 bytes and the board reported
`BIRCHVM FLASH fde62aba04a7155e` and `BIRCHVM OK`. The operator confirmed
both lines were readable at this supply voltage after adjusting contrast.

```text
Hello, BirchVM!
ESP8266  I2C OK
```

The simulator matched 228 I2C writes for that demonstration and 260 for
the separate LcdControls program. Only the two-line example was installed
in this test. The additional controls were tested in simulation.

## ESP-12E Wi-Fi station, 2026-12-14

The [Wi-Fi example](../examples/blink/src/main/kotlin/wifi/WifiDemo.kt)
ran on a 2.4 GHz WPA2-Personal network with USB provisioning. The host
verified 284832 firmware bytes. The device reported application
`46e359a74226c7a2`, a nonzero IPv4 lease and RSSI of -69 dBm across
multiple cycles. After an initial authentication rejection, the operator
entered the network settings again and the next attempt succeeded.

Three ICMP requests from the wired PC timed out. The board continued
reporting the same address over UART. The later web panel test confirmed
direct HTTP access from the PC. Internet access remains unverified. Rerun the
[USB provisioning command](../platforms/esp8266/FLASH.md#wi-fi-station-with-lcd-on-windows)
after loss of power.

## ESP-12E RAM probe, 2026-12-14

The ROM identified ESP8266 on the user's ESP-12E board. Windows x86-64
used USB-SERIAL CH340 with driver 3.7.2022.1 and esptool 5.7.0. Versions
4.0.2026.2 and 3.9.2024.9 failed during serial configuration on this adapter.
The exact carrier revision was not recorded.

JavaBlink and BlinkKt produced identical 52-byte BVM1 applications. The
Kotlin image ran on the [experimental RAM port](../platforms/esp8266/README.md).
The ROM loaded 1192 bytes at 0x40100000 and 108 bytes at 0x3ffe9000.
Execution began at 0x40100098. The board reported the following UART transcript.
The operator also confirmed visible LED blinking. The host then reset the board.
The probe did not program Flash.

```text
BIRCHVM BVM1
GPIO2=0
GPIO2=1
GPIO2=0
GPIO2=1
GPIO2=0
GPIO2=1
GPIO2=0
GPIO2=1
BIRCHVM OK
```

| File | SHA-256 |
| --- | --- |
| Blink.bvm | 56ae05556627d6fb9d7420b55b358c058892a19008c9c4700ecb8a0e060689df |
| probe-0x00000.bin | 615b47c37f5cf9576503a099fcb684778dc598655f31900fc7fadd8ad00f6840 |

This confirms the BVM1 C port and application on one board. Timing accuracy,
other boards and the Rust object runtime on hardware
remain unverified.

## ESP-12E web panel, 2026-12-15

Verified the [Web example](../platforms/esp8266/FLASH.md#local-web-panel)
on the ESP-12E with a PCF8574T LCD at 0x27. After USB provisioning the
station reported -67 dBm. The Ethernet PC retrieved the exact HTML bytes
over HTTP, matched the application ID at /health and received HTTP 403
for an API request without a PIN. The operator confirmed brightness control
and both LCD rows from the browser. Reconnection after router loss remains
untested.

## ESP-12E standalone Web startup, 2026-12-15

The [save build](../platforms/esp8266/FLASH.md#standalone-wi-fi-startup)
verified a 323600-byte firmware and confirmed profile readback after DHCP.
Following an RTS reset with no host UART writes, the device reported
WIFI PROFILE RESTORED, an IPv4 lease, HTTP READY and BIRCHVM OK.
After a separate power cycle the operator confirmed a PIN and IP on the
LCD. The PC retrieved the expected application ID and a byte-for-byte match
of panel.html over HTTP. The forget mode was build-tested with a simulated
installer acknowledgement. The live profile was retained.

## ESP-12E Kotlin OTA, 2026-12-15

After one USB pairing, the [Gradle OTA task](../platforms/esp8266/FLASH.md#kotlin-ota-over-wi-fi)
installed MyBlink (39 bytes) over Wi-Fi. HTTP health reported
`f4bf83d92f3d63ec`. The operator confirmed blinking after a power cycle.
An identical upload returned already active. The next OTA installed
Web (2096 bytes) and health returned `e1a615014b86e54b`. Power loss during
a Flash write and fallback from a damaged slot have not been tested on hardware.

## Other targets

The Rust library cross-compiles for thumbv6m-none-eabi. Physical hardware
execution on Cortex-M0+, ESP32-S3, RP2040, RP2350 and STM32 is unverified.
The ESP32-S3 release gate remains open. See the [porting checklist](PORTING_GUIDE.md).
