package hardware

import dev.birchvm.hardware.Time
import dev.birchvm.io.*

fun main() {
    val led = DigitalOutput(2, true)
    val pwm = PwmOutput(2)
    val lcd = Lcd1602(0x27)
    val value = Settings().read(15, -1)
    val reply = I2cDevice(0x27).read()
    lcd.print("Flash: $value")
    lcd.setCursor(0, 1)
    if (reply >= 0) lcd.print("I2C OK  PWM 25%") else lcd.print("I2C read failed")
    led.on()
    Time.sleep(350)
    led.off()
    Time.sleep(350)
    pwm.frequency(1000)
    pwm.duty(191)
    Time.sleep(2500)
    pwm.duty(255)
    Time.sleep(800)
}
