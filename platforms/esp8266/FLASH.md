# Kotlin on ESP-12E Flash

The Flash build packages one verified BVM1 application with a C interpreter
and the ESP8266 Arduino core. Each upload replaces the firmware at offset zero.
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
while loops. Avoid helper methods, collections and Kotlin library calls.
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
