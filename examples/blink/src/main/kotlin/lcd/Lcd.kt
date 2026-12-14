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
