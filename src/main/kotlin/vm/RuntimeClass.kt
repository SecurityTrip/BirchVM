package ru.securitytrip.vm

import ru.securitytrip.classfile.classfile.ClassFile
import ru.securitytrip.classfile.code.CodeAttribute
import ru.securitytrip.classfile.code.CodeAttributeParser

internal const val OBJECT = "java/lang/Object"
internal val JvmType.isReference get() = descriptor.startsWith('L') || descriptor in arrayTypes

/** Closed class set, indexed by internal JVM name. Metadata may be reused across runs. */
class RuntimeLoader(files: List<ClassFile>) {
    internal val classes: List<RuntimeClass>
    private val byName: Map<String, RuntimeClass>

    init {
        require(files.size in 1..32 && files.sumOf { it.fields.size } <= 256) { "Class or field limit" }
        classes = files.mapIndexed { id, file -> RuntimeClass(file, this, id) }
        byName = classes.associateBy { it.file.className }
        require(byName.size == files.size && OBJECT !in byName) { "Duplicate or reserved class" }
        val visiting = mutableSetOf<RuntimeClass>()
        fun link(c: RuntimeClass) {
            if (c in c.types) return
            check(visiting.add(c)) { "Circular hierarchy" }
            c.fieldOrder.add(c)
            val file = c.file
            require(file.interfaces.size <= 32) { "Interface limit" }
            val superName = requireNotNull(file.superClassName)
            if (superName != OBJECT) {
                val parent = load(superName)
                require(!file.isInterface && !parent.file.isInterface && !parent.file.isFinal)
                link(parent)
                c.parent = parent
                c.types.addAll(parent.types)
                c.fields.addAll(parent.fields)
            }
            for (index in file.interfaces) {
                val iface = load(file.constantPool.getClassName(index))
                require(iface.file.isInterface)
                link(iface)
                c.types.addAll(iface.types)
                c.fieldOrder.addAll(iface.fieldOrder)
            }
            c.parent?.let { c.fieldOrder.addAll(it.fieldOrder) }
            c.types.add(c)
            for (field in file.fields) {
                val type = DescriptorParser.field(field.descriptor)
                require(type.isReference || type.descriptor == "I") { "Unsupported field type" }
                val record = Field(c, field.name, type, if (field.isStatic) -1 else c.fields.size)
                c.declared.add(record)
                if (!field.isStatic) c.fields.add(record)
            }
            visiting.remove(c)
        }
        classes.forEach { link(it) }
    }

    /** Resolve an internal class name such as demo/Main. */
    fun load(name: String): RuntimeClass = byName[name] ?: error("External class missing: $name")
}

internal data class Field(val owner: RuntimeClass, val name: String, val type: JvmType, val index: Int)

/** Linked class. The single-file constructor is retained for standalone programs. */
class RuntimeClass internal constructor(internal val file: ClassFile, internal val loader: RuntimeLoader?, internal val id: Int) {
    constructor(file: ClassFile) : this(file, null, 0)
    private val linked by lazy { RuntimeLoader(listOf(file)).classes.single() }
    private val cache = mutableMapOf<Pair<String, String>, RuntimeMethod>()
    internal var parent: RuntimeClass? = null
    internal val fieldOrder = linkedSetOf<RuntimeClass>()
    internal val types = linkedSetOf<RuntimeClass>()
    internal val fields = mutableListOf<Field>()
    internal val declared = mutableListOf<Field>()
    internal val hierarchy get() = generateSequence(this) { it.parent }

    internal fun field(name: String, descriptor: String): Field =
        fieldOrder.asSequence().flatMap { it.declared }.firstOrNull { it.name == name && it.type.descriptor == descriptor }
            ?: error("Missing field $name $descriptor")

    /** Resolve a static entry method by exact name and descriptor. */
    fun method(name: String, descriptor: String): RuntimeMethod {
        require(!name.startsWith('<'))
        return (if (loader == null) linked else this).resolve(name, descriptor, true)
    }

    // A concrete class method wins. Otherwise only declarations without a
    // more specific declaring subinterface can supply a default body.
    internal fun declaration(name: String, descriptor: String): RuntimeClass? {
        if (name.startsWith('<')) return this
        hierarchy.firstOrNull { it.file.findMethod(name, descriptor) != null }?.let { return it }
        val candidates = types.filter {
            it.file.isInterface && it.file.findMethod(name, descriptor)?.isStatic == false
        }
        val maximal = candidates.filter { c -> candidates.none { it != c && c in it.types } }
        val defaults = maximal.filter { it.file.findMethod(name, descriptor)?.isAbstract == false }
        check(defaults.size <= 1) { "Ambiguous default method" }
        return defaults.firstOrNull() ?: maximal.firstOrNull()
    }

    internal fun resolve(name: String, descriptor: String, static: Boolean): RuntimeMethod {
        val owner = declaration(name, descriptor) ?: error("Missing method $name$descriptor")
        val info = owner.file.findMethod(name, descriptor) ?: error("Missing method $name$descriptor")
        require(info.isStatic == static && !info.isNative && !info.isAbstract && info.accessFlags and 0x20 == 0) {
            "Invalid invocation $name$descriptor"
        }
        return owner.cache.getOrPut(name to descriptor) {
            val label = "${owner.file.className}.$name$descriptor"
            val signature = DescriptorParser.method(descriptor)
            require(signature.parameterTypes.all { it.descriptor == "I" || it.isReference } &&
                (signature.returnType.descriptor in listOf("I", "V") || signature.returnType.isReference)) {
                "Unsupported signature $label"
            }
            val code = CodeAttributeParser().parse(requireNotNull(info.codeAttribute), owner.file.constantPool)
            require(code.maxLocals >= signature.parameterSlotCount + if (static) 0 else 1)
            RuntimeMethod(owner, label, signature, code)
        }
    }
}

/** Executable method. A standalone Code attribute lacks linkage and signature information. */
class RuntimeMethod internal constructor(
    internal val owner: RuntimeClass?,
    val label: String,
    val signature: MethodDescriptor?,
    internal val code: CodeAttribute
) {
    internal val instructions = Bytecode(code.code, label)
    init {
        for (entry in code.exceptionTable) {
            require(entry.startPc < entry.endPc && entry.endPc <= code.code.size && code.maxStack > 0)
            instructions[entry.startPc]
            if (entry.endPc != code.code.size) instructions[entry.endPc]
            instructions[entry.handlerPc]
            if (entry.catchType != 0) checkNotNull(owner).file.constantPool.getClassName(entry.catchType)
        }
    }

    /** Byte offsets and mnemonics, with absolute branch destinations. */
    fun disassemble(): String = instructions.listing()
}
