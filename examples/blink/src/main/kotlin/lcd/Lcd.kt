package lcd

import dev.birchvm.hardware.I2c
import dev.birchvm.hardware.Time

// Verify the 7-bit address with Scan before using this example.
private const val ADDRESS = 0x27

// PCF8574T P0=RS, P1=RW, P2=E, P3=backlight, P4..P7=D4..D7.
@Suppress("NOTHING_TO_INLINE")
private inline fun pulse(base: Int) {
    I2c.write(ADDRESS, base)
    I2c.write(ADDRESS, base + 4)
    I2c.write(ADDRESS, base)
}

fun main() {
    Time.sleep(100)
    pulse(0x38)
    Time.sleep(5)
    pulse(0x38)
    Time.sleep(1)
    pulse(0x38)
    Time.sleep(1)
    pulse(0x28)

    // Send commands followed by ASCII data, high nibble first.
    var index = 0
    while (index < 12) {
        var value = if (index < 1) 0x28 // 4-bit interface, two rows
            else if (index < 2) 0x08 // display off
            else if (index < 3) 0x01 // clear
            else if (index < 4) 0x06 // advance cursor
            else if (index < 5) 0x0C // display on
            else if (index < 6) 'B'.code
            else if (index < 7) 'i'.code
            else if (index < 8) 'r'.code
            else if (index < 9) 'c'.code
            else if (index < 10) 'h'.code
            else if (index < 11) 'V'.code
            else 'M'.code
        var high = 0
        while (value >= 16) {
            high += 16
            value -= 16
        }
        high += if (index < 5) 8 else 9
        value = value * 16 + if (index < 5) 8 else 9
        I2c.write(ADDRESS, high)
        I2c.write(ADDRESS, high + 4)
        I2c.write(ADDRESS, high)
        I2c.write(ADDRESS, value)
        I2c.write(ADDRESS, value + 4)
        I2c.write(ADDRESS, value)
        if (index == 2) Time.sleep(3)
        index++
    }
    Time.sleep(5000)
}
