package wifi

import dev.birchvm.hardware.Lcd
import dev.birchvm.hardware.Time
import dev.birchvm.hardware.Wifi

fun main() {
    Lcd.init(0x27, 16, 2)
    Lcd.print("WiFi connecting")
    val connected = Wifi.join()
    Lcd.clear()
    if (connected == 1) {
        Lcd.print("WiFi connected")
        Lcd.setCursor(0, 1)
        var i = 0
        while (i < 4) {
            if (i > 0) Lcd.write(46)
            Lcd.print(Wifi.ipOctet(i))
            i++
        }
    } else {
        Lcd.print("WiFi offline")
    }
    Time.sleep(5000)
}
