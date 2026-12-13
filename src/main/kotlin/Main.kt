package ru.securitytrip

import ru.securitytrip.classfile.classfile.ClassFileParser
import ru.securitytrip.vm.BytecodeInterpreter
import ru.securitytrip.vm.RuntimeClass
import java.io.File

/** Run a compiled static method, or print its decoded instructions with --disassemble. */
fun main(args: Array<String>) {
    val options = if (args.isEmpty()) arrayOf("build/fixtures/RecursiveFactorial.class", "calculate", "(I)I", "5") else args
    require(options.size >= 3) { "FILE METHOD DESCRIPTOR [--disassemble | INT ...]" }
    val owner = RuntimeClass(ClassFileParser().parse(File(options[0])))
    val method = owner.method(options[1], options[2])
    if (options.getOrNull(3) == "--disassemble") {
        print(method.disassemble())
    } else {
        val values = options.drop(3).map(String::toInt).toIntArray()
        println("Result: ${BytecodeInterpreter().execute(method, values)}")
    }
}
