package ru.securitytrip

import kotlin.test.*
import ru.securitytrip.classfile.classfile.ClassFileParser
import ru.securitytrip.vm.*

class MemoryTest {
    private val type = RuntimeClass(ClassFileParser().parse(fixture("Memory")))

    @Test fun cyclesAndRoots() {
        val vm = BytecodeInterpreter(heapWords = 48)
        assertEquals(38, vm.execute(type.method("stress", "(I)I"), intArrayOf(10000)))
        with(vm.statistics) {
            assertEquals(20001L, collected)
            assertEquals(4, reachable)
            assertEquals(15, used)
            assertTrue(cycles > 100)
        }
    }

    @Test fun allLive() {
        val vm = BytecodeInterpreter(heapWords = 48)
        val live = type.method("live", "(I)I")
        assertContains(assertFails { vm.execute(live, intArrayOf(13)) }.message!!, "OutOfMemoryError")
        assertEquals(66, vm.execute(live, intArrayOf(12)))
        assertEquals(12, vm.statistics.reachable)
    }
}
