package objects

import dev.birchvm.hardware.Heap
import dev.birchvm.hardware.Lcd
import dev.birchvm.hardware.Time

class Counter(var value: Int) {
    fun increment() { value++ }
}

class Holder(val counter: Counter)

private class Node(var next: Node?)

private fun step(holder: Holder) {
    val first = Node(null)
    val second = Node(first)
    first.next = second
    if (second.next === first) holder.counter.increment()
    // The pair is unreachable once this frame returns.
}

fun main() {
    val holder = Holder(Counter(0))
    var i = 0
    while (i < 100) {
        step(holder)
        i++
    }
    Heap.collect()
    val live = Heap.objects()
    val runs = Heap.collections()
    Lcd.init(0x27, 16, 2)
    Lcd.print("Count: ${holder.counter.value}")
    Lcd.setCursor(0, 1)
    Lcd.print("GC: $runs Live: $live")
    Time.sleep(4000)
}
