package fade

import dev.birchvm.hardware.Pwm
import dev.birchvm.hardware.Time

// GPIO2 drives the onboard LED low. Duty 255 is dark, 0 is fully lit.
fun main() {
    var duty = 255
    while (duty > 0) {
        Pwm.write(2, duty)
        Time.sleep(15)
        duty -= 3
    }
    while (duty < 255) {
        Pwm.write(2, duty)
        Time.sleep(15)
        duty += 3
    }
    Pwm.write(2, 255)
    Time.sleep(450)
}
