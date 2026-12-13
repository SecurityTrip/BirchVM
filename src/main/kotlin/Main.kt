package ru.securitytrip

import ru.securitytrip.classfile.classfile.ClassFileParser
import ru.securitytrip.classfile.code.CodeAttributeParser
import ru.securitytrip.vm.BytecodeInterpreter
import java.io.File

fun main() {

    val classParser = ClassFileParser()
    val codeParser = CodeAttributeParser()
    val interpreter = BytecodeInterpreter()

    val classFile = classParser.parse(
        File("samples/Main.class")
    )

    val method = classFile.findMethod(
        "calculate",
        "(II)I"
    ) ?: error("Method not found")

    val attribute = method.codeAttribute
        ?: error("Code attribute not found")

    val code = codeParser.parse(
        attribute,
        classFile.constantPool
    )

    val result = interpreter.execute(
        code,
        intArrayOf(10, 20)
    )

    println("Result: $result")
}