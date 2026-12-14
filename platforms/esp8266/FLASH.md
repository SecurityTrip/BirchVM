# Kotlin on ESP-12E Flash

The Flash build packages one verified BVM1 application with a C interpreter
and the ESP8266 Arduino core. The flash task installs firmware at offset zero.
The ota task updates a separate application slot.
This experimental port targets the [NodeMCU 1.0 ESP-12E configuration](https://docs.platformio.org/en/latest/boards/espressif8266/nodemcuv2.html)
with 4 MiB Flash and automatic serial reset. The original RAM probe remains
available separately. Neither target runs the desktop object interpreter.

## First blinker

Edit [MyBlink.kt](../../examples/blink/src/main/kotlin/mine/MyBlink.kt).
Keep the file name, package and parameterless main. GPIO2 is active low
on the tested LED. A 150 ms low pulse and an 850 ms high pause give one
flash per second. Try changing both waits to 500. For a double flash,
write four alternating levels with waits of 100, 100, 100 and 700 ms.

The firmware calls main again after it returns, with fresh locals.
Use one finite cycle. The minimum cycle duration is 100 ms. Delays must be
nonnegative and total at most 10000 ms per cycle. A single 2000 ms sleep is valid. The limit per cycle is
100000 instructions. Use small integer constants, local variables and
while loops. Use top-level helper functions. Avoid collections and Kotlin library calls.
See [supported bytecodes](../../docs/APPLICATION_IMAGE.md).

Run from the root in PowerShell with JDK 21, Rust and Cargo.

```powershell
.\gradlew.bat preview
```

Preview simulates a single cycle and needs no board. For firmware builds
install PlatformIO 6.1.18 and esptool 5.7.0 in separate Python environments.
The Windows tasks detect the following local environments automatically.
Skip setup if these environments already exist. A root Gradle clean removes
tools under build. Backups and the PlatformIO cache live in .birchvm.

```powershell
python -m venv build/pio-env
.\build\pio-env\Scripts\python.exe -m pip install platformio==6.1.18
python -m venv build/esp-env
.\build\esp-env\Scripts\python.exe -m pip install esptool==5.7.0
.\gradlew.bat firmware
```

On other systems put pio on PATH and pass -Ppython with the path to the
Python interpreter containing esptool. The first build downloads the SDK.

## Upload and check

Close serial monitors. Check the port and ensure GPIO2 is free or connected
only to the intended LED. Keep the board powered throughout the upload.

```powershell
.\gradlew.bat flash -Pport=COM3
```

The command compiles Kotlin, links and simulates the image, builds firmware,
checks the chip and Flash size, then saves and verifies the original 4 MiB
before the first write. The board MAC is pinned in .birchvm/board.txt.
A different board requires intentional removal of this pin after checking
the port. The installer preserves .birchvm/backups/<MAC>.bin and checks
its SHA-256 on subsequent uploads. Keep a private copy outside the checkout.
These files can contain credentials. Never commit or share them.

The installer skips an identical write. In either case esptool verifies the firmware. A reset starts the application.
Check build/esp8266/flash/boot.log for the application ID and BIRCHVM OK.
The serial speed is 115200 baud. Disconnect power, wait, reconnect and
observe the repeated pattern without launching a host process.
If BIRCHVM ERROR appears, the firmware stops repeating the cycle until reset.
UART writes share the diagnostic channel.

To restore the original firmware, first match the MAC and backup checksum.
Use the matching full backup path in place of BACKUP.bin. This operation
overwrites the whole Flash including subsequent changes.

```powershell
.\build\esp-env\Scripts\python.exe -m esptool --chip esp8266 --port COM3 write-flash 0 BACKUP.bin
```

## Fade the onboard LED

[Fade.kt](../../examples/blink/src/main/kotlin/fade/Fade.kt) uses GPIO2 PWM.
On the active-low LED, duty 255 turns it off and duty 0 sets full brightness.
The program changes duty by 3 every 15 ms, reverses direction after 1275 ms
and pauses in the dark for 450 ms. The nominal cycle lasts 3000 ms.

```powershell
.\gradlew.bat preview -Papp=Fade
.\gradlew.bat flash -Papp=Fade -Pport=COM3
```

The app selection applies to one command. To return to MyBlink, run
` .\gradlew.bat flash -Pport=COM3 `. Only the selected image goes into Flash.

## Check an I2C address

Use [Scan.kt](../../examples/blink/src/main/kotlin/scan/Scan.kt) with a single
compatible peripheral. Disconnect power before wiring. Connect SDA to GPIO4
(D2 on NodeMCU), SCL to GPIO5 (D1) and use a common ground. Keep both lines
at 3.3 V on the ESP side. A backpack pulling up to 5 V needs a bidirectional
I2C level shifter. See [Espressif GPIO limits](https://docs.espressif.com/projects/esp-faq/en/latest/esp-faq-en-master.pdf#page=268).

```powershell
.\gradlew.bat flash -Papp=Scan -Pport=COM3
```

The scanner sends only address phases and STOP, with no data bytes.
It prints each responding address as `I2C ACK 0xNN` and the count every
two seconds plus scan time. A count of zero means no acknowledgements.
`BIRCHVM OK` confirms program completion even on an empty bus. An ACK
alone does not identify a device or confirm that an LCD can display text.
Preview reports a simulated scan without inventing detected addresses.

## LCM1602 with a PCF8574T backpack

The following examples expect a single device at 0x27 and the common
[PCF8574 pin mapping](https://docs.wokwi.com/parts/wokwi-lcd1602).
Confirm the address using Scan first. Keep 5 V pull-ups isolated from
the ESP8266. The expander can answer at 3.3 V even if the LCD glass
has insufficient contrast at that supply voltage.

* [Backlight.kt](../../examples/blink/src/main/kotlin/backlight/Backlight.kt)
  switches P3 twice per four-second cycle. Watch for two brief dark intervals.
* [Lcd.kt](../../examples/blink/src/main/kotlin/lcd/Lcd.kt) sends the
  [HD44780 4-bit initialization sequence](https://cdn-shop.adafruit.com/datasheets/HD44780.pdf#page=46)
  and writes two rows via the [SDK](../../sdk/hardware-api/LCD.md).
  The firmware repeats the sequence after a nine-second pause.
* [LcdControls.kt](../../examples/blink/src/main/kotlin/controls/LcdControls.kt)
  exercises backlight, cursor, scroll, a custom glyph and numeric output.

```powershell
.\gradlew.bat preview -Papp=Lcd
.\gradlew.bat myPack -Papp=LcdControls
python tests/check_lcd.py
.\gradlew.bat flash -Papp=Backlight -Pport=COM3
.\gradlew.bat flash -Papp=Lcd -Pport=COM3
```

Each flash command replaces the previous demo. The offline test verifies
all 228 LCD and 260 control demo writes, including the enable pulses and delay positions.

## Wi-Fi station with LCD on Windows

[WifiDemo.kt](../../examples/blink/src/main/kotlin/wifi/WifiDemo.kt) joins a
2.4 GHz network and displays the IPv4 lease. Use a known, trusted board
with the same USB connection and LCD as above. Upload a non-network demo
first to pin the board MAC. In PowerShell from the repository root run

```powershell
powershell.exe -NoProfile -File .\platforms\esp8266\wifi.ps1
.\gradlew.bat preview -Papp=Wifi
.\gradlew.bat flash -Papp=Wifi -Pport=COM3
```

The prompt asks for the password twice. It saves the SSID and a Windows-protected password under
.birchvm/wifi.xml for the current account. The password is sent in plaintext
over the physical serial link after the boot banner and configuration request.
Use trusted hardware only. The board identifier and application ID are
consistency checks, not cryptographic authentication. By default the firmware keeps
the station credentials in RAM and disables SDK configuration writes.
After power loss rerun the flash command to provision again. Identical
firmware skips the write. Delete wifi.xml to remove the saved local profile.

The preview uses a simulated address. On the board look for WIFI CONNECTED
with an IP address and signal strength in build/esp8266/flash/boot.log.
An authentication rejection stops further connection attempts until reset.
Run wifi.ps1 again to update the profile, then repeat the flash command.
A DHCP lease alone does not establish internet connectivity.
The Wi-Fi example opens no network services and sends no application packets.

## Standalone Wi-Fi startup

After setting up the Windows profile, opt in to persistence for Web or Wifi.

```powershell
.\gradlew.bat flash -Papp=Web -Pport=COM3 -Pwifi=save
```

The board stores one **unencrypted** SSID and password in the Arduino EEPROM
sector after obtaining an IPv4 lease. Anyone with Flash access can recover
them. Keep the board and any subsequent full Flash dumps private. The
installer expects WIFI PROFILE SAVED after readback. Unchanged records
skip the sector rewrite. Change networks by running wifi.ps1 and repeating
the save command. A failed join leaves the previous record intact.

On power-up the board waits two seconds for USB configuration. Without it,
the save build checks the profile version and CRC, logs WIFI PROFILE RESTORED,
then joins the network. Web shows a fresh PIN and current IP on the LCD.
If the router is still booting, Web retries after a connection timeout.
If power fails during a sector update, repeat the save command over USB.

To erase the board profile and leave Web offline, use

```powershell
.\gradlew.bat flash -Papp=Web -Pport=COM3 -Pwifi=forget
```

Wait for WIFI PROFILE ERASED. This command needs no local password file.
Deleting wifi.xml only removes the PC copy. Flashing the default RAM build
ignores any saved record and leaves it in place.

## Kotlin OTA over Wi-Fi

Use the USB-pinned 4 MiB NodeMCU target, working LCD and Windows Wi-Fi
profile described above. Install the receiver **once over USB**.

```powershell
.\gradlew.bat flash -Papp=Web -Pport=COM3 -Pwifi=ota
```

Wait for OTA READY and a successful Gradle build. Keep the board powered.
Once paired, edit [MyBlink.kt](../../examples/blink/src/main/kotlin/mine/MyBlink.kt)
and run any of the following from the repository root without a serial port.

```powershell
.\gradlew.bat ota -Papp=MyBlink
.\gradlew.bat ota -Papp=Fade
.\gradlew.bat ota -Papp=Web
```

MyBlink is the default. Gradle compiles Kotlin, links a BVM1 image and runs
the simulator before connecting. The last paired IPv4 address is in
`.birchvm/ota.host`. If DHCP changes it, append `-Phost=192.168.1.42` with
the board's current address. Use the router's lease list if the active app
does not display the IP. GET /health shows the active application ID. Web
controls are available only while a panel application is running. On
returning to Web use the new PIN on the LCD.

The receiver runs between Kotlin invocations. It needs Wi-Fi at startup,
even for Blink, and a long cycle may delay an upload. Use the local network
only. TCP 8267 uses a random per-pairing 32-byte key, fresh challenges
from both ends and HMAC-SHA256 for board proof, image authentication
and acknowledgement. Transport is unencrypted. Keep secrets out of
application images. Protect `.birchvm/ota.key`, any interrupted pairing
file `.birchvm/ota.pending`, and the board's unencrypted Flash. The LCD
PIN does not authorize OTA. Repeat USB pairing if the key is lost or
compromised. Pairing rotates the key and starts the bundled Web app.
Flashing a non-OTA runtime disables the receiver. The forget command
above clears the board profile including the pairing key.

Only BVM1 apps up to 4112 bytes are accepted. Embedded network imports 6
and 7 are unavailable. Runtime updates still use USB. Reserve two 8 KiB
slots at offsets 0x100000 and 0x102000 in the nodemcuv2 4m1m layout.
The board skips identical images. It runs one trial invocation before
writing the inactive slot and checks the signed record after writing.
Trial hardware effects can be visible. On boot the newest authenticated
slot runs first, followed on failure by the previous slot and finally
the bundled Web app. This covers interpreter failures during startup,
not arbitrary later hardware faults. If the receipt is lost, rerun the
same Gradle command to check activation.

## Kotlin function calls

Upgrade a pre-0.1.0 receiver once with the USB pairing command above.
If already upgraded, use only the following commands.

```powershell
.\gradlew.bat preview -Papp=Calls
.\gradlew.bat ota -Papp=Calls
```

[Calls.kt](../../examples/blink/src/main/kotlin/calls/Calls.kt) initializes
the LCD and passes values to a display helper. [Math.kt](../../examples/blink/src/main/kotlin/calls/Math.kt)
implements factorial, Fibonacci and a Boolean check. Expect `5! = 120` and
`fib(8) = 21`, with two 120 ms pulses per successful cycle. The example
uses GPIO2 and the same 0x27 LCD as Web. Run `.\gradlew.bat ota -Papp=Web`
to restore browser controls.

For your own application, put top-level functions in the Kotlin source
set and call them from MyBlink.kt. The [image limits](../../docs/APPLICATION_IMAGE.md)
include 32 methods and 16 simultaneous calls counting main.

## Strings and arrays

Use the USB pairing command once if your receiver predates 0.2.0.
With the updated receiver and an LCD at 0x27 run

```powershell
.\gradlew.bat preview -Papp=Values
.\gradlew.bat ota -Papp=Values
```

[Values.kt](../../examples/blink/src/main/kotlin/values/Values.kt) computes
`Sum(3) = 42` from an IntArray and `Byte[1] = -7` from a signed ByteArray.
It exercises indexing, size, string equality, interpolation and function
arguments. Use printable ASCII for the LCD. See [profile 3 limits](../../docs/APPLICATION_IMAGE.md#profile-3-values)
before creating strings in loops.

## Classes and heap

Upgrade a receiver older than 0.3.0 once using the USB pairing command
above. With the new interpreter and the 0x27 LCD, run

```powershell
.\gradlew.bat preview -Papp=Objects
.\gradlew.bat ota -Papp=Objects
```

[Objects.kt](../../examples/blink/src/main/kotlin/objects/Objects.kt)
creates a Holder referencing a Counter. Each step creates two nodes that
reference each other, increments the counter and returns. The pair becomes
unreachable. After 100 steps an explicit collection reclaims the remaining
garbage. Expect `Count: 100` and `GC: 7 Live: 2` with the supplied example.
The seven collections include the explicit one. Counts are sampled before
building the display strings. See the [heap limits](../../docs/GARBAGE_COLLECTOR.md#embedded-bvm1-heap).
Run `.\gradlew.bat ota -Papp=Web` to restore the control panel.

## Hardware SDK 0.4.0

Use the [device guide](../../sdk/hardware-api/DEVICES.md) for pin assignments,
UART diagnostics, ADC, SPI loopback, I²C, GPIO, PWM and settings. A receiver
older than 0.4.0 requires one USB upgrade. In addition to the application
slots, reserve 0x104000 through 0x105FFF for the persistent settings journal.

## Local web panel

Use the LCD wiring and Windows station profile above. The
[Web handler](../../examples/blink/src/main/kotlin/web/Web.kt) runs at boot
and on each accepted LED or display change.

```powershell
.\gradlew.bat preview -Papp=Web
.\gradlew.bat flash -Papp=Web -Pport=COM3
```

Open the HTTP address printed after HTTP READY or shown on the second LCD row.
Enter the six-digit PIN from the first row in the browser. Move the slider
to set GPIO2 LED brightness or submit two rows of up to 16 printable ASCII
characters each. Select **PIN и IP** to restore the connection details before
closing the page. To get a new PIN reset the standalone build or repeat the
flash command for the default USB build.

Use only a trusted LAN. HTTP sends the PIN and text in cleartext. Keep port 80
off the public internet. GET /health returns the application ID. POST /api
requires the X-Birch-Pin header and a text/plain body containing state,
led:0 through led:100, info, or lcd: followed by two space-padded 16-byte rows.
The response contains brightness, RSSI and the concatenated user rows separated
by newlines. While connection details are displayed, the rows field is empty.

## Optional peripherals

Use the [Java bindings](../../sdk/hardware-api/src/main/java/dev/birchvm/hardware)
from Kotlin. Pwm.write(2, 128) selects approximately half duty.
Uart.write(65) emits ASCII A. I2c.write(60, 42) sends one byte to a device
at address 0x3c on GPIO4 (SDA) and GPIO5 (SCL). Only use this with appropriate
hardware and bus pull-ups. A missing acknowledgement stops the cycle.

Wifi.connect() joins a station network with a ten-second timeout.
Udp.send(65) sends a single byte to one configured IPv4 endpoint.
The simulator only logs these calls. To enable them in firmware, create
.birchvm/network.json locally with the following fields.

```json
{"ssid":"test-network","key":"example-only","ip":"192.168.1.10","port":9000}
```

Use a dedicated test network. Network applications embed credentials in
the generated header, firmware and board Flash. Treat all these as private.
UDP is unencrypted and has no delivery acknowledgement. With neither network
call present the build skips this file and the firmware keeps Wi-Fi off.
