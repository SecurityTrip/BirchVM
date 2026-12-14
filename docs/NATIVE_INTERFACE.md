# Host boundary

The BVM1 linker recognizes these static methods in dev/birchvm/hardware.

| ID | Owner and signature | Operation |
| --- | --- | --- |
| 1 | Gpio.write(II)V | Configure pin and write 0 or 1 |
| 2 | Time.sleep(I)V | Advance time in milliseconds |
| 3 | Uart.write(I)V | Send one byte |
| 4 | Pwm.write(II)V | GPIO2 duty 0 through 255 |
| 5 | I2c.write(II)V | 7-bit address 8 through 119, one byte, SDA 4 and SCL 5 |
| 6 | Wifi.connect()V | Join the preconfigured station network |
| 7 | Udp.send(I)V | Send one byte to the configured IPv4 peer |
| 8 | I2c.scan()V | Probe 0x08 through 0x77 at 100 kHz and log ACKs on UART |
| 9 | Wifi.join()I | Join using USB settings or the optional saved profile, return 1 for an IPv4 lease or 0 on failure |
| 10 | Wifi.ipOctet(I)I | Return address byte 0 through 3 after a successful join |
| 11 | Panel.read(I)I | Read event (-1), brightness percentage (-2), or LCD character (0 through 31) |

The ESP8266 RAM probe supports IDs 1 through 3. The [Flash build](../platforms/esp8266/FLASH.md)
implements all eleven. Panel.read requires Wifi.join in the Flash build.
Events 0, 1 and 2 select startup, LED and LCD updates respectively.
The simulator exercises startup only. Use either the USB station profile (9 through 11) or the
embedded network profile (6 and 7) in one application. The simulator uses
192.0.2.123 for a successful simulated join.
The simulator does not touch physical devices or open network sockets.

The no_std Image executor calls an implementation of the Platform trait.
The desktop simulator logs events and advances a virtual clock. A callback
failure aborts execution. No references cross this boundary.

The full class interpreter handles System.gc() and Object construction
internally. It has no general JNI bridge. The image profile runs independently
of the full object engine.
