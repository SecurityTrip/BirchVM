package backlight

import dev.birchvm.hardware.I2c
import dev.birchvm.hardware.Time

// PCF8574T P3 drives the backlight on common LCD backpacks.
// Keep E, RS and RW low throughout the test.
fun main() {
    var count = 0
    while (count < 2) {
        I2c.write(0x27, 0x00)
        Time.sleep(350)
        I2c.write(0x27, 0x08)
        Time.sleep(350)
        count++
    }
    Time.sleep(2600)
}
