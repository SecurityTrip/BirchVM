package ru.securitytrip

import ru.securitytrip.classfile.classfile.ClassFileParser
import ru.securitytrip.classfile.code.CodeAttributeParser
import ru.securitytrip.vm.BytecodeInterpreter
import java.io.File
import kotlin.test.*

internal fun fixture(name: String) = File(System.getProperty("fixtures"), "$name.class")

class ParserTest {
    @Test fun originalSample() {
        val file = ClassFileParser().parse(fixture("Arithmetic"))
        assertEquals("Arithmetic", file.className)
        assertEquals("java/lang/Object", file.superClassName)
        val method = file.findMethod("calculate", "(II)I")!!
        val code = CodeAttributeParser().parse(method.codeAttribute!!, file.constantPool)
        assertEquals(150, BytecodeInterpreter().execute(code, intArrayOf(10, 20)))
    }

    @Test fun malformedClasses() {
        val bytes = fixture("Factorial").readBytes()
        val tmp = File.createTempFile("invalid", ".class")
        try {
            for (bad in listOf(bytes.copyOf().apply { this[0] = 0 },
                bytes.copyOf().apply { this[7] = 53 }, bytes + 0.toByte(), bytes.copyOf(bytes.size - 1))) {
                tmp.writeBytes(bad)
                assertFailsWith<IllegalArgumentException> { ClassFileParser().parse(tmp) }
            }
        } finally {
            tmp.delete()
        }
    }
}
