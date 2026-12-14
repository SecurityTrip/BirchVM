package calls

import dev.birchvm.hardware.Gpio
import dev.birchvm.hardware.Lcd
import dev.birchvm.hardware.Time

private fun pulse(pin: Int, duration: Int) {
    Gpio.write(pin, 0)
    Time.sleep(duration)
    Gpio.write(pin, 1)
}

private fun show(product: Int, sum: Int) {
    Lcd.print("5! = ")
    Lcd.print(product)
    Lcd.setCursor(0, 1)
    Lcd.print("fib(8) = ")
    Lcd.print(sum)
}

fun main() {
    val product = factorial(5)
    val sum = fibonacci(8)
    Lcd.init(0x27, 16, 2)
    show(product, sum)
    if (correct(product, sum)) {
        pulse(2, product)
        Time.sleep(150)
        pulse(2, product)
    }
    Time.sleep(2000)
}
