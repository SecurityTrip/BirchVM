package mine

import dev.birchvm.hardware.Gpio
import dev.birchvm.hardware.Time

// Write one cycle here. The ESP8266 repeats it after main returns.
fun main() {
    Gpio.write(2, 0)
    Time.sleep(150)
    Gpio.write(2, 1)
    Time.sleep(850)
}
