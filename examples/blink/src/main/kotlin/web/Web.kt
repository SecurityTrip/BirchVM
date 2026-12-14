package web

import dev.birchvm.hardware.Lcd
import dev.birchvm.hardware.Panel
import dev.birchvm.hardware.Pwm
import dev.birchvm.hardware.Wifi

// The firmware invokes this handler at boot and on each accepted change.
fun main() {
    val event = Panel.read(Panel.EVENT)
    if (event == Panel.START) {
        Pwm.write(2, 255)
        if (Wifi.join() == 0) {
            Lcd.init(0x27, 16, 2)
            Lcd.print("WiFi offline")
            return
        }
    }
    if (event == Panel.LED) {
        val percent = Panel.read(Panel.BRIGHTNESS)
        Pwm.write(2, 255 - percent * 255 / 100)
    } else {
        Lcd.init(0x27, 16, 2)
        var i = 0
        while (i < 32) {
            if (i == 16) Lcd.setCursor(0, 1)
            Lcd.write(Panel.read(i))
            i++
        }
    }
}
