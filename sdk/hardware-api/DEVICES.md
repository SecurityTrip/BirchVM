# Kotlin hardware SDK 0.4.0

Use the [device classes](src/main/kotlin/dev/birchvm/io/Devices.kt) on the
ESP-12E Flash runtime. An older receiver needs a one-time
[USB upgrade](../../platforms/esp8266/FLASH.md#kotlin-ota-over-wi-fi).
Use GPIO numbers in Kotlin. The D labels below refer to the tested NodeMCU
layout. Verify the actual board before wiring. See the ESP8266 Arduino core
[pin reference](https://arduino-esp8266.readthedocs.io/en/3.1.2/reference.html)
and [bus libraries](https://arduino-esp8266.readthedocs.io/en/3.1.2/libraries.html).

```kotlin
package mine

import dev.birchvm.hardware.Time
import dev.birchvm.io.*

fun main() {
    val led = DigitalOutput(2, true)
    val lcd = Lcd1602(0x27)
    val interval = Settings().read(0, 500)
    lcd.print("Delay: $interval")
    led.on()
    Time.sleep(interval)
    led.off()
    Time.sleep(interval)
}
```

Save this as [MyBlink.kt](../../examples/blink/src/main/kotlin/mine/MyBlink.kt)
with the LCD connected, then run `gradlew.bat ota -Papp=MyBlink`.
The runtime calls main again after it returns. Settings are shared by all
apps. Validate any configurable delays against the 10000 ms cycle budget.

## Devices

| Class | Operations and limits |
| --- | --- |
| DigitalOutput(pin) | Active high by default. Pass true as the second argument for the active-low GPIO2 LED. Use on(), off() or write(Boolean). |
| DigitalInput(pin) | read() returns Boolean. Pass true for internal pull-up, except on GPIO16. |
| PwmOutput(pin) | duty(0..255) sets high time. frequency(100..40000) sets Hz for all PWM channels. |
| AnalogInput() | read() returns raw A0 samples. The input voltage range depends on the board's divider. |
| SerialPort() | UART0 on GPIO1/3 at 115200 baud. available(), nonblocking read() returning -1 when empty, write(Int) for 0..255 or write(ByteArray). Boot and runtime diagnostics share the port. |
| I2cDevice(address) | 7-bit addresses 8..119. read(), write(byte), readRegister(reg) and writeRegister(reg, byte). Registers and data are 0..255. Reads return -1 for no response. Register reads use a repeated start. Failed writes stop the cycle. |
| Lcd1602(address) | Initializes one shared 16×2 display. print(String), print(Int), setCursor(column, row), clear(), backlight(Boolean). See [LCD wiring](LCD.md). |
| SpiDevice(hz, mode) | 10000..8000000 Hz, modes 0..3, MSB first. transfer(Int) exchanges one unsigned byte. transfer(ByteArray) replaces the buffer in place with one active-low chip select pulse. |
| Settings() | read(slot, fallback), write(slot, value), remove(slot). Slots 0..15 store signed 32-bit integers. |

GPIO and PWM allow GPIO2, 12, 13, 14 and 16. I²C uses D2/GPIO4 for SDA
and D1/GPIO5 for SCL at 100 kHz. Keep both lines at 3.3 V logic levels.
HSPI uses D5/GPIO14 clock, D6/GPIO12 MISO, D7/GPIO13 MOSI and D0/GPIO16
chip select. Reserve those pins for SPI while using the bus. Disconnect
the loopback jumper before assigning them to other outputs.

## Checks on a paired board

- Run `gradlew.bat ota -Papp=Store` once to write 42 to slot 15, then
  `gradlew.bat ota -Papp=Hardware` to read it without writing. Expect
  `Flash: 42` and `I2C OK  PWM 25%` with the LCD at 0x27. The LED
  pulses brightly, goes dark, then lights at about quarter duty.
- For a UART test, upload Console and run
  `build\esp-env\Scripts\python.exe platforms/esp8266/check_console.py --port COM3`
  with the serial console closed. The script waits for a diagnostic frame
  before sending each test byte.
- For Loopback use only a board with free SPI pins. With power removed,
  connect D6 to D7 and leave external SPI devices disconnected. Restore
  power and upload Loopback. Expect `Modes: 4/4` on the LCD. Change to
  Hardware before powering down and removing the jumper.
- Use `gradlew.bat preview -Papp=Buses` for the simulated register device
  at 0x48. The example writes a register. Review the protocol and pin
  usage before adapting it to actual hardware.

The simulator starts fresh for each run. A0 returns 512, SPI echoes
transmitted data, UART RX starts empty and I²C stores written register
bytes in memory. An unwritten register reads as 255. Hardware starts
with `Flash: -1` in preview because no settings persist between runs.

## Persistent settings

The 4 MiB target reserves sectors at 0x104000 and 0x105000 after the OTA
slots. Each sector fits 51 checksummed snapshots. Writes skip unchanged
values, append a new snapshot and verify readback. Rollover erases the
sector without the latest valid snapshot. Changes take effect during
an OTA trial and survive an application rollback. Removing a key only
changes the logical snapshot. Keep secrets out of settings and avoid
high-frequency writes such as sensor samples.
