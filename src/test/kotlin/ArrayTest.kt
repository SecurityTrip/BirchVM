package ru.securitytrip

import ru.securitytrip.classfile.classfile.ClassFileParser
import ru.securitytrip.vm.BytecodeInterpreter
import ru.securitytrip.vm.RuntimeClass
import kotlin.test.*

class ArrayTest {
    private val owner = RuntimeClass(ClassFileParser().parse(fixture("ArraySum")))
    private val vm = BytecodeInterpreter(heapWords = 102)
    private fun run(name: String, n: Int) = vm.execute(owner.method(name, "(I)I"), intArrayOf(n))

    @Test fun boundedHeap() {
        assertEquals(5050, run("calculate", 100))
        for (n in listOf(101, Int.MAX_VALUE)) {
            assertContains(assertFails { run("calculate", n) }.message!!, "OutOfMemoryError")
        }
        assertEquals(0, run("empty", 51))
        assertEquals(0, run("empty", 52))
        assertEquals(51L, vm.statistics.collected)
        assertContains(assertFails {
            BytecodeInterpreter(heapWords = 102, gcEnabled = false).execute(owner.method("empty", "(I)I"), intArrayOf(52))
        }.message!!, "OutOfMemoryError")
        assertContains(assertFails { run("calculate", -1) }.message!!, "NegativeArraySizeException")
        assertEquals(0, run("read", 0))
        assertEquals(9, run("write", 0))
        assertEquals(0, run("read", 0))
    }

    @Test fun malformedArrayOperands() {
        val code = owner.method("read", "(I)I").code
        for ((at, byte) in listOf(4 to 0x1a, 4 to 0x1b, 6 to 0x33)) {
            val changed = code.code.copyOf().apply { this[at] = byte.toByte() }
            val failure = assertFailsWith<IllegalStateException> {
                vm.execute(code.copy(code = changed), intArrayOf(0))
            }
            assertContains(failure.message!!, "pc=${if (byte == 0x1b) 4 else 6}")
        }
    }

    @Test fun referenceChecks() {
        for (method in listOf("read", "write")) for (index in listOf(-1, 1, Int.MAX_VALUE)) {
            assertContains(assertFails { run(method, index) }.message!!, "ArrayIndexOutOfBoundsException")
        }
        assertContains(assertFails { vm.execute(owner.method("missing", "()I")) }.message!!, "NullPointerException")
        assertFailsWith<IllegalArgumentException> {
            vm.execute(owner.method("update", "([II)[I"), intArrayOf(0, 1))
        }
        assertEquals(42, run("alias", 42))
    }
}
