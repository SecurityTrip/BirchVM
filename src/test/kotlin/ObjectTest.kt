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
            assertEquals(11, vm.execute(objectDemo.method("inheritedField", "()I")))
            assertEquals(144, vm.execute(objectDemo.method("defaults", "(I)I"), intArrayOf(3)))
            assertEquals(1025, vm.execute(objectDemo.method("once", "()I")))
            assertEquals(32, vm.execute(objectDemo.method("cycle", "()I")))
            assertEquals(110, vm.execute(objectDemo.method("calculate", "(I)I"), intArrayOf(10)))
            assertEquals(32, vm.execute(objectDemo.method("evaluate", "(I)I"), intArrayOf(3)))
            assertEquals(-18, vm.execute(objectDemo.method("evaluate", "(I)I"), intArrayOf(-3)))
        }
    }

    @Test fun linkageErrors() {
        val file = ClassFileParser().parse(fixture("Plus"))
        assertContains(assertFails { RuntimeLoader(listOf(file.copy(superClass = file.thisClass))) }.message!!,
            "Circular hierarchy")
        val dispatch = objectDemo.method("dispatch", "(LOperation;I)I").code
        val invoke = dispatch.code.indexOf(0xb9.toByte())
        assertTrue(invoke >= 0)
        val invalid = dispatch.code.copyOf().apply { this[invoke + 4] = 1 }
        assertContains(assertFails { BytecodeInterpreter().execute(dispatch.copy(code = invalid)) }.message!!,
            "Invalid invokeinterface")
        assertContains(assertFails {
            BytecodeInterpreter(maxFrames = 1).execute(objectDemo.method("once", "()I"))
        }.message!!, "StackOverflowError")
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
