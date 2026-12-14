package loopback

import dev.birchvm.hardware.Time
import dev.birchvm.io.*

// Test fixture only. Disconnect other SPI devices and jumper GPIO13 to GPIO12.
fun main() {
    val lcd = Lcd1602(0x27)
    var passed = 0
    var mode = 0
    while (mode < 4) {
        val spi = SpiDevice(1000000, mode)
        val data = byteArrayOf(0, 85, -86, -1)
        spi.transfer(data)
        if (data[0].toInt() == 0 && data[1].toInt() == 85 &&
            data[2].toInt() == -86 && data[3].toInt() == -1 && spi.transfer(90) == 90) {
            passed++
        }
        mode++
    }
    lcd.print("SPI loopback")
    lcd.setCursor(0, 1)
    lcd.print("Modes: $passed/4")
    val port = SerialPort()
    port.write(83)
    port.write(80)
    port.write(73)
    port.write(48 + passed)
    port.write(10)
    Time.sleep(1500)
}
