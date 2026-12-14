package scan

import dev.birchvm.hardware.I2c
import dev.birchvm.hardware.Time

fun main() {
    Time.sleep(100)
    I2c.scan()
    Time.sleep(1900)
}
