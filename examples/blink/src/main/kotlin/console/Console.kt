package console

import dev.birchvm.hardware.Time
import dev.birchvm.io.*

// Binary UART0 diagnostic. "IO" + A0 high/low + GPIO2 + '?', then '!' + echo.
fun main() {
    val port = SerialPort()
    val adc = AnalogInput().read()
    val high = DigitalInput(2, true).read()
    port.write(73)
    port.write(79)
    port.write(adc / 256)
    port.write(adc and 255)
    port.write(if (high) 1 else 0)
    port.write(63)
    var ticks = 0
    while (ticks < 50 && port.available() == 0) {
        Time.sleep(20)
        ticks++
    }
    val byte = port.read()
    if (byte >= 0) {
        port.write(33)
        port.write(byte)
    }
    Time.sleep(500)
}
