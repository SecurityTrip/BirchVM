package controls

import dev.birchvm.hardware.Lcd
import dev.birchvm.hardware.Time

fun main() {
    Lcd.init(0x27, 16, 2)
    Lcd.backlight(false)
    Lcd.backlight(true)
    Lcd.display(false)
    Lcd.display(true)
    Lcd.cursor(true)
    Lcd.blink(true)
    Lcd.print(Int.MIN_VALUE)
    Time.sleep(500)
    Lcd.blink(false)
    Lcd.cursor(false)
    Lcd.scrollLeft()
    Time.sleep(300)
    Lcd.scrollRight()
    Lcd.clear()
    Lcd.beginGlyph(0)
    Lcd.write(0)
    Lcd.write(10)
    Lcd.write(31)
    Lcd.write(31)
    Lcd.write(14)
    Lcd.write(4)
    Lcd.write(0)
    Lcd.write(0)
    Lcd.home()
    Lcd.write(0)
    Lcd.setCursor(0, 1)
    var count = 0
    while (count < 4) {
        Lcd.print(count)
        Time.sleep(500)
        count++
    }
}
