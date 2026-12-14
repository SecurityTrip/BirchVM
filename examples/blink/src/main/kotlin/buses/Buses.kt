package buses

import dev.birchvm.io.*

// Simulator exercise. Review all pin assignments and the peripheral protocol before hardware use.
fun main() {
    val port = SerialPort()
    val adc = AnalogInput()
    val input = DigitalInput(12, true)
    if (input.read()) port.write(adc.read() and 255)
    if (port.available() > 0) port.write(port.read())
    val sensor = I2cDevice(0x48)
    sensor.writeRegister(1, 123)
    val value = sensor.readRegister(1)
    if (value >= 0) port.write(value)
    val spi = SpiDevice(1000000, 0)
    val data = byteArrayOf(1, 2, -1)
    spi.transfer(data)
    port.write(data)
    port.write(spi.transfer(90))
}
