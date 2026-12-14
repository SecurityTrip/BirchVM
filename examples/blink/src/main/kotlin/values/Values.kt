package values

import dev.birchvm.hardware.Lcd
import dev.birchvm.hardware.Time

private fun sum(numbers: IntArray): Int {
    var total = 0
    for (number in numbers) total += number
    return total
}

private fun label(bytes: ByteArray): String {
    val prefix = "Byte"
    return "$prefix[1] = ${bytes[1]}"
}

private fun display(line1: String, line2: String) {
    Lcd.init(0x27, 16, 2)
    Lcd.print(line1)
    Lcd.setCursor(0, 1)
    Lcd.print(line2)
}

fun main() {
    val numbers = intArrayOf(10, 20, 0)
    numbers[2] = numbers[0] + 2
    val bytes = ByteArray(3)
    bytes[1] = (numbers[1] - 27).toByte()
    val first = "Sum(${numbers.size}) = ${sum(numbers)}"
    val second = label(bytes)
    if (first.length == 11 && first[0] == 'S' && second == "Byte[1] = -7") {
        display(first, second)
    }
    Time.sleep(4000)
}
