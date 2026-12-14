package dev.birchvm.hardware

/** Single HD44780 display. PCF8574 P0=RS, P1=RW, P2=E, P3=light, P4..7=data. */
object Lcd {
    private var address = 0
    private var light = 0
    private var control = 0
    private var width = 0
    private var height = 0

    /** Call once at the start of each application cycle. Coordinates are zero based. */
    @JvmStatic fun init(i2cAddress: Int, columns: Int, rows: Int) {
        address = 0
        if (i2cAddress < 8 || i2cAddress > 119 || columns < 1 || columns > 20 ||
            rows < 1 || rows > 4) return
        address = i2cAddress
        width = columns
        height = rows
        light = 8
        control = 12
        Time.sleep(100)
        pulse(0x30)
        Time.sleep(5)
        pulse(0x30)
        Time.sleep(1)
        pulse(0x30)
        Time.sleep(1)
        pulse(0x20)
        command(if (rows == 1) 0x20 else 0x28)
        command(8)
        clear()
        command(6)
        command(control)
    }

    @JvmStatic private fun pulse(bits: Int) {
        val base = bits + light
        I2c.write(address, base)
        I2c.write(address, base + 4)
        I2c.write(address, base)
    }

    @JvmStatic private fun send(value: Int, rs: Int) {
        if (address == 0) return
        pulse((value and 0xF0) + rs)
        pulse((value and 15) * 16 + rs)
    }

    @JvmStatic private fun command(value: Int) = send(value, 0)
    @JvmStatic fun clear() { command(1); Time.sleep(3) }
    @JvmStatic fun home() { command(2); Time.sleep(3) }

    @JvmStatic fun setCursor(column: Int, row: Int) {
        if (column < 0 || column >= width || row < 0 || row >= height) return
        var position = column
        if ((row and 1) != 0) position += 64
        if (row >= 2) position += width
        command(128 + position)
    }

    @JvmStatic fun backlight(on: Boolean) {
        light = if (on) 8 else 0
        if (address != 0) I2c.write(address, light)
    }

    @JvmStatic fun display(on: Boolean) {
        control = (control and 11) + if (on) 4 else 0
        command(control)
    }
    @JvmStatic fun cursor(on: Boolean) {
        control = (control and 13) + if (on) 2 else 0
        command(control)
    }
    @JvmStatic fun blink(on: Boolean) {
        control = (control and 14) + if (on) 1 else 0
        command(control)
    }
    @JvmStatic fun scrollLeft() = command(0x18)
    @JvmStatic fun scrollRight() = command(0x1C)

    /** Write one character ROM code or custom glyph index. */
    @JvmStatic fun write(code: Int) = send(code, 1)

    /** Print a literal or runtime string. Use printable ASCII for the LCD ROM. */
    @JvmStatic fun print(text: String) {
        for (c in text) write(c.code)
    }

    /** Negative accumulation keeps Int.MIN_VALUE representable. */
    @JvmStatic fun print(value: Int) {
        if (value < 0) write(45)
        var rest = if (value > 0) 0 - value else value
        var divisor = 1
        while (rest / divisor <= -10) divisor *= 10
        while (divisor > 0) {
            val digit = rest / divisor
            write(48 - digit)
            rest -= digit * divisor
            divisor /= 10
        }
    }

    /** Select one of eight CGRAM slots. Write eight 5-bit rows, then setCursor. */
    @JvmStatic fun beginGlyph(slot: Int) {
        if (slot >= 0 && slot < 8) command(64 + slot * 8)
    }
}
