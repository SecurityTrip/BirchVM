import dev.birchvm.hardware.Gpio
import dev.birchvm.hardware.Time

fun main() {
    var count = 0
    while (count < 4) {
        Gpio.write(2, 0)
        Time.sleep(250)
        Gpio.write(2, 1)
        Time.sleep(250)
        count++
    }
}
