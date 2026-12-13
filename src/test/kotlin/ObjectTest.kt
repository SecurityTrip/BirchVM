package ru.securitytrip

import kotlin.test.*
import ru.securitytrip.classfile.classfile.ClassFileParser
import ru.securitytrip.vm.*

internal val objectDemo by lazy {
    val names = "ObjectDemo MathUtils CycleA CycleB Base Plus Times Link Operation NamedOperation Order First Second DefaultImpl"
    RuntimeLoader(names.split(' ').map { ClassFileParser().parse(fixture(it)) }).load("ObjectDemo")
}

class ObjectTest {
    @Test fun staticInitializationAndDispatch() {
        val vm = BytecodeInterpreter()
        repeat(2) {
            assertEquals(144, vm.execute(objectDemo.method("defaults", "(I)I"), intArrayOf(3)))
            assertEquals(1025, vm.execute(objectDemo.method("once", "()I")))
            assertEquals(32, vm.execute(objectDemo.method("cycle", "()I")))
            assertEquals(110, vm.execute(objectDemo.method("calculate", "(I)I"), intArrayOf(10)))
            assertEquals(32, vm.execute(objectDemo.method("evaluate", "(I)I"), intArrayOf(3)))
            assertEquals(-18, vm.execute(objectDemo.method("evaluate", "(I)I"), intArrayOf(-3)))
        }
    }

    @Test fun failures() {
        val vm = BytecodeInterpreter()
        assertContains(assertFails { vm.execute(objectDemo.method("badCast", "()I")) }.message!!, "ClassCastException")
        assertContains(assertFails { vm.execute(objectDemo.method("missing", "()I")) }.message!!, "NullPointerException")
        assertContains(assertFails { BytecodeInterpreter(heapWords = 3).execute(objectDemo.method("once", "()I")) }.message!!, "OutOfMemoryError")
        val file = ClassFileParser().parse(fixture("ObjectDemo"))
        assertFails { RuntimeLoader(listOf(file, file)) }
        assertContains(assertFails { vm.execute(RuntimeClass(file).method("cycle", "()I")) }.message!!, "MathUtils")
    }
}
