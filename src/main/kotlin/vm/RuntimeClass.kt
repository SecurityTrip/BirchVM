package ru.securitytrip.vm

import ru.securitytrip.classfile.classfile.ClassFile
import ru.securitytrip.classfile.code.CodeAttribute
import ru.securitytrip.classfile.code.CodeAttributeParser

/** Single class linkage context. Only referenced static methods are decoded. */
class RuntimeClass(internal val file: ClassFile) {
    private val cache = mutableMapOf<Pair<String, String>, RuntimeMethod>()

    init {
        require(file.findMethod("<clinit>", "()V") == null) { "Class initialization unsupported" }
        require(file.superClassName == "java/lang/Object" && !file.isInterface && file.interfaces.isEmpty())
    }

    /** Resolve a static method by exact name and descriptor. */
    fun method(name: String, descriptor: String): RuntimeMethod = cache.getOrPut(name to descriptor) {
        val label = "${file.className}.$name$descriptor"
        val info = file.findMethod(name, descriptor) ?: error("Missing method $label")
        require(info.isStatic && !info.isNative && !info.isAbstract && info.accessFlags and 0x20 == 0) {
            "Expected ordinary static method $label"
        }
        val signature = DescriptorParser.method(descriptor)
        require(signature.parameterTypes.all { it.descriptor == "I" || it.descriptor in arrayTypes } &&
            (signature.returnType.descriptor in listOf("I", "V") || signature.returnType.descriptor in arrayTypes)) { "Unsupported signature $label" }
        val code = CodeAttributeParser().parse(requireNotNull(info.codeAttribute), file.constantPool)
        require(code.maxLocals >= signature.parameterSlotCount)
        RuntimeMethod(this, label, signature, code)
    }

    internal fun resolve(index: Int): RuntimeMethod {
        val ref = file.constantPool.getMethodRef(index)
        require(ref.className == file.className) { "External method $ref" }
        return method(ref.name, ref.descriptor)
    }
}

/** Executable method. A standalone Code attribute lacks linkage and signature information. */
class RuntimeMethod internal constructor(
    internal val owner: RuntimeClass?,
    val label: String,
    val signature: MethodDescriptor?,
    internal val code: CodeAttribute
) {
    init { require(code.exceptionTable.isEmpty()) { "Exception handlers unsupported: $label" } }
    internal val instructions = Bytecode(code.code, label)

    /** Byte offsets and mnemonics, with absolute branch destinations. */
    fun disassemble(): String = instructions.listing()
}
