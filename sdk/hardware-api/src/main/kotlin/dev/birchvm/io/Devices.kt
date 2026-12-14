package dev.birchvm.io

import dev.birchvm.hardware.*

class DigitalOutput(private val pin: Int, private val activeLow: Boolean) {
    constructor(pin: Int) : this(pin, false)
    fun write(on: Boolean) = Gpio.write(pin, if (on == activeLow) 0 else 1)
    fun on() = write(true)
    fun off() = write(false)
}

class DigitalInput(private val pin: Int, private val pullUp: Boolean) {
    constructor(pin: Int) : this(pin, false)
    fun read(): Boolean = Board.input(pin, if (pullUp) 1 else 0) != 0
}

class PwmOutput(private val pin: Int) {
    /** All PWM channels share the frequency. */
    fun frequency(hz: Int) = Board.frequency(hz)
    fun duty(value: Int) = Pwm.write(pin, value)
}

class AnalogInput {
    fun read(): Int = Board.analog()
}

/** UART0 shares the USB serial console at 115200 baud. */
class SerialPort {
    fun available(): Int = Board.available()
    fun read(): Int = Board.receive()
    fun write(value: Int) = Uart.write(value)
    fun write(data: ByteArray) {
        for (byte in data) write(byte.toInt() and 255)
    }
}

class I2cDevice(private val address: Int) {
    fun write(value: Int) = I2c.write(address, value)
    fun read(): Int = Board.readI2c(address, -1)
    fun readRegister(register: Int): Int {
        if (register < 0) return -1
        return Board.readI2c(address, register)
    }
    fun writeRegister(register: Int, value: Int) = Board.writeRegister(address, register, value)
}

/** HSPI, MSB first. GPIO16 is active-low chip select. */
class SpiDevice(private val hz: Int, private val mode: Int) {
    fun transfer(value: Int): Int {
        Board.beginSpi(hz, mode)
        val result = Board.exchange(value)
        Board.endSpi()
        return result
    }

    /** Replace the outgoing bytes with received bytes under one chip-select pulse. */
    fun transfer(data: ByteArray) {
        if (data.size == 0) return
        Board.beginSpi(hz, mode)
        var i = 0
        while (i < data.size) {
            data[i] = Board.exchange(data[i].toInt() and 255).toByte()
            i++
        }
        Board.endSpi()
    }
}

/** Sixteen board-wide signed integer settings, retained across OTA updates. */
class Settings {
    fun read(slot: Int, fallback: Int): Int = Board.setting(slot, fallback)
    fun write(slot: Int, value: Int) = Board.save(slot, value)
    fun remove(slot: Int) = Board.remove(slot)
}

/** One shared LCD controller per invocation. */
class Lcd1602(address: Int) {
    init { Lcd.init(address, 16, 2) }
    fun print(text: String) = Lcd.print(text)
    fun print(value: Int) = Lcd.print(value)
    fun setCursor(column: Int, row: Int) = Lcd.setCursor(column, row)
    fun clear() = Lcd.clear()
    fun backlight(on: Boolean) = Lcd.backlight(on)
}
