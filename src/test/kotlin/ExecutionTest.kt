package ru.securitytrip

import ru.securitytrip.classfile.classfile.ClassFileParser
import ru.securitytrip.vm.*
import kotlin.test.*

class ExecutionTest {
    private val vm = BytecodeInterpreter()
    private fun load(name: String) = RuntimeClass(ClassFileParser().parse(fixture(name)))
    private val profile = load("Profile")

    @Test fun examples() {
        for ((name, examples) in mapOf(
            "Factorial" to mapOf(0 to 1, 5 to 120, 10 to 3628800),
            "Fibonacci" to mapOf(0 to 0, 1 to 1, 10 to 55),
            "RecursiveFactorial" to mapOf(0 to 1, 5 to 120)
        )) {
            val method = load(name).method("calculate", "(I)I")
            for ((n, expected) in examples) assertEquals(expected, vm.execute(method, intArrayOf(n)))
        }
        val max = load("Conditions").method("max", "(II)I")
        assertEquals(20, vm.execute(max, intArrayOf(10, 20)))
        assertEquals(-10, vm.execute(max, intArrayOf(-10, -20)))
    }

    @Test fun wideOperands() {
        val method = load("Wide").method("calculate", "(I)I")
        val text = method.disassemble()
        for (opcode in listOf("ldc ", "ldc_w ", "goto_w ")) assertContains(text, ": $opcode")
        for (n in 0..2) assertEquals(30044850 + n * 11000, vm.execute(method, intArrayOf(n)))
    }

    @Test fun descriptors() {
        val m = DescriptorParser.method("(BCDFIJSZ[[I[Ljava/lang/String;)V")
        assertEquals(10, m.parameterCount)
        assertEquals(12, m.parameterSlotCount)
        assertEquals(0, m.returnType.slots)
        assertEquals(1, DescriptorParser.field("[J").slots)
        for (bad in listOf("", "(I", "(V)V", "(L;)I", "([V)V", "()II", "(La//b;)I",
            "(${"J".repeat(128)})V", "(${"[".repeat(256)}I)V")) {
            assertFailsWith<IllegalArgumentException> { DescriptorParser.method(bad) }
        }
    }

    @Test fun callsAndFailures() {
        assertNull(vm.execute(profile.method("noop", "(I)V"), intArrayOf(1)))
        assertEquals(32, vm.execute(profile.method("nested", "(I)I"), intArrayOf(7)))
        val rec = load("RecursiveFactorial").method("calculate", "(I)I")
        assertFailsWith<IllegalArgumentException> { vm.execute(rec) }
        assertContains(assertFails { BytecodeInterpreter(4).execute(rec, intArrayOf(5)) }.message!!, "StackOverflowError")
        assertContains(assertFails { BytecodeInterpreter(maxSteps = 8).execute(profile.method("spin", "()I")) }.message!!, "limit")
        assertContains(assertFails { vm.execute(profile.method("unsupported", "(I)I"), intArrayOf(1)) }.message!!, "External")
        assertEquals(7, vm.execute(profile.method("array", "(I)I"), intArrayOf(7)))
        assertContains(assertFails { load("ArraySum").method("unsupported", "(I)I") }.message!!, "0xbd")
        val div = profile.method("div", "(II)I")
        assertContains(assertFails { vm.execute(div, intArrayOf(1, 0)) }.message!!, "Profile.div(II)I pc=2")
        assertEquals(Int.MIN_VALUE, vm.execute(div, intArrayOf(Int.MIN_VALUE, -1)))
    }

    @Test fun malformedBytecode() {
        val file = ClassFileParser().parse(fixture("Factorial"))
        val attribute = file.findMethod("calculate", "(I)I")!!.codeAttribute!!
        val code = ru.securitytrip.classfile.code.CodeAttributeParser().parse(attribute, file.constantPool)
        val jump = code.code.indexOf(0xa7.toByte())
        assertTrue(jump >= 0)
        val badTarget = code.code.copyOf().apply {
            this[jump + 1] = 0
            this[jump + 2] = 1
        }
        assertContains(assertFails { vm.execute(code.copy(code = badTarget)) }.message!!, "boundary")
        val truncated = code.code.copyOf(jump + 2)
        assertContains(assertFails { vm.execute(code.copy(code = truncated)) }.message!!, "Truncated")
        assertContains(assertFails { vm.execute(code.copy(maxLocals = 1), intArrayOf(5)) }.message!!, "Invalid local")
    }

    @Test fun helloWorld() {
        val lines = mutableListOf<String>()
        val interpreter = BytecodeInterpreter(output = { lines.add(it) })
        assertNull(interpreter.execute(load("HelloWorld").method("main", "()V")))
        assertEquals(listOf("Hello, BirchVM!", "15", "-42", ""), lines)
    }

    @Test fun uncaughtTrace() {
        val message = assertFails {
            vm.execute(load("Faults").method("uncaught", "(I)I"), intArrayOf(0))
        }.message!!
        assertContains(message, "Faults.divide(I)I pc=3")
        assertContains(message, "Faults.uncaught(I)I pc=1")
    }

    @Test fun differential() {
        val lines = java.io.File(System.getProperty("oracle")).readLines()
        assertTrue(lines.size >= 441)
        for (line in lines) {
            val parts = line.split(" ")
            val owner = if (parts[0] == "ObjectDemo") objectDemo else load(parts[0])
            val method = owner.method(parts[1], parts[2])
            val args = parts.drop(4).map(String::toInt).toIntArray()
            assertEquals(parts[3].toInt(), vm.execute(method, args), line)
        }
    }
}
