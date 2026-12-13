package ru.securitytrip

import ru.securitytrip.classfile.classfile.ClassFileParser
import ru.securitytrip.vm.BytecodeInterpreter
import ru.securitytrip.vm.RuntimeLoader
import java.io.File

/** Run a compiled static method, or print its decoded instructions with --disassemble. */
fun main(args: Array<String>) {
    val options = if (args.isEmpty()) arrayOf("build/fixtures/RecursiveFactorial.class", "calculate", "(I)I", "5") else args
    require(options.size >= 3) { "FILE METHOD DESCRIPTOR [--class FILE | --classpath DIR] [--disassemble | INT ...]" }
    val parser = ClassFileParser()
    val entry = File(options[0]).canonicalFile
    val paths = mutableListOf(entry)
    val values = mutableListOf<Int>()
    val argsLeft = options.drop(3).iterator()
    var listing = false
    while (argsLeft.hasNext()) {
        when (val arg = argsLeft.next()) {
            "--disassemble" -> listing = true
            "--class" -> paths.add(File(argsLeft.next()))
            "--classpath" -> {
                val dir = File(argsLeft.next())
                require(dir.isDirectory)
                for (file in dir.walkTopDown().maxDepth(33)
                    .onEnter { !java.nio.file.Files.isSymbolicLink(it.toPath()) }
                    .filter { it.isFile && it.extension == "class" && !java.nio.file.Files.isSymbolicLink(it.toPath()) }) {
                    if (file.canonicalFile != entry) paths.add(file)
                    require(paths.size <= 32)
                }
            }
            else -> values.add(arg.toInt())
        }
        require(paths.size <= 32)
    }
    require(paths.sumOf { it.length() } <= 16L * 1024 * 1024) { "Class set exceeds 16 MiB" }
    val files = paths.map(parser::parse)
    val owner = RuntimeLoader(files).load(files.first().className)
    val method = owner.method(options[1], options[2])
    if (listing) {
        print(method.disassemble())
    } else {
        println("Result: ${BytecodeInterpreter().execute(method, values.toIntArray())}")
    }
}
