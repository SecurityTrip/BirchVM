# Character LCD SDK

The [Kotlin driver](src/main/kotlin/dev/birchvm/hardware/Lcd.kt) targets a
single HD44780-compatible display with a PCF8574 backpack. The tested board
is a 16 by 2 LCM1602 with a PCF8574T at 0x27. See the [wiring and scan guide](../../platforms/esp8266/FLASH.md#check-an-i2c-address)
before connecting a module. Never connect 5 V pull-ups directly to the ESP8266.

Edit [Lcd.kt](../../examples/blink/src/main/kotlin/lcd/Lcd.kt) and keep its package.

```kotlin
package lcd

import dev.birchvm.hardware.Lcd
import dev.birchvm.hardware.Time

fun main() {
    Lcd.init(0x27, 16, 2)
    Lcd.print("Hello, BirchVM!")
    Lcd.setCursor(0, 1)
    Lcd.print("ESP8266  I2C OK")
    Time.sleep(9000)
}
```

Run these commands from the repository root. Flash replaces the installed example.

```powershell
.\gradlew.bat preview -Papp=Lcd
.\gradlew.bat flash -Papp=Lcd -Pport=COM3
```

## API

| Kotlin call | Effect |
| --- | --- |
| `init(address, columns, rows)` | Initialize 4-bit mode, turn on the backlight and display, clear and home. Call first in main. |
| `setCursor(column, row)` | Zero-based position. Out-of-bounds requests are ignored. |
| `print("text")` | Direct printable ASCII literal, up to 80 characters per call. |
| `print("Result: $result")` | String template or variable on the 0.2.0 runtime. |
| `print(number)` | Signed decimal Int, including loop variables. |
| `write(code)` | Send the low byte to display memory or glyph memory. |
| `clear()`, `home()` | Clear the screen or move to the origin and reset scrolling. |
| `display(on)`, `cursor(on)`, `blink(on)` | Independently control visibility, cursor and blinking using Boolean arguments. |
| `backlight(on)` | Switch P3 without changing display RAM. |
| `scrollLeft()`, `scrollRight()` | Shift the visible text by one character. |
| `beginGlyph(slot)` | Select CGRAM slot 0 to 7. Write eight rows of five pixels, then use home or setCursor before printing. |

The [controls example](../../examples/blink/src/main/kotlin/controls/LcdControls.kt)
shows a heart glyph, signed output and a counter. Use `-Papp=LcdControls`
to select it. Pin mapping is RS, RW, E, backlight, D4 through D7 on P0 through P7.
The driver uses write-only transfers and fixed waits. The firmware checks
the acknowledgement of each transfer. Address range is 8 through 119.
Geometry is limited to 1 through 20 columns and 1 through 4 rows with the
usual split DDRAM layout. Invalid initialization disables writes. Use explicit
cursor positions for new lines. Text is not clipped or wrapped by the SDK.

## Build and limits

The [host linker](src/lcdTools/java/LcdLinker.java) uses ASM on JDK 21 to
inline the driver's static Kotlin methods into their callers.
Simple main-only calls use locals 11 through 15 for five driver fields.
Helpers and dynamic output use five shared slots instead.
Direct string literals are lowered to character writes with a shared loop
per literal. [Dynamic strings](../../docs/APPLICATION_IMAGE.md#profile-3-values)
use the per-invocation arena. Use printable ASCII for predictable LCD output.
The driver does not translate Unicode into the display's character ROM.
The 4096-byte code limit and 16 locals still apply after inlining. The
10-second sleep budget includes the 110 ms initialization sequence.
After main returns the Flash runtime runs it again, including initialization.

Reproduce the byte-by-byte trace checks with the unmodified examples.

```powershell
.\gradlew.bat myPack -Papp=Lcd
.\gradlew.bat myPack -Papp=LcdControls
.\gradlew.bat myPack -Papp=Calls
.\gradlew.bat myPack -Papp=Values
.\gradlew.bat myPack -Papp=Objects
.\gradlew.bat myPack -Papp=Hardware
.\gradlew.bat myPack -Papp=Loopback
python tests/check_lcd.py
```
