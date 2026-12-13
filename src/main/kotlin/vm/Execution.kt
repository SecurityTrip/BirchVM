package ru.securitytrip.vm

import ru.securitytrip.classfile.constant.ConstantPoolEntry
import ru.securitytrip.enums.JvmOpcode.*

/** Per-run static storage, active initialization chain and member dispatch. */
internal class Execution(
    private val frames: ArrayDeque<JvmStackFrame>,
    private val heap: ArrayHeap,
    private val maxFrames: Int,
    private val output: (String) -> Unit
) {
    private val started = mutableSetOf<RuntimeClass>()
    private val statics = mutableMapOf<Field, Slot>()

    init {
        heap.roots = { mark ->
            frames.forEach { it.visitRoots(mark) }
            for (value in statics.values) if (value is Slot.Handle) mark(value.offset)
        }
    }

    private fun enter(method: RuntimeMethod): JvmStackFrame {
        if (frames.size >= maxFrames) throw GuestFault("StackOverflowError")
        return JvmStackFrame(method.code, method).also { frames.addLast(it) }
    }

    // Class initialization is reentrant on the guest thread. Reserve the
    // superclass chain now, but start each default interface only at its turn.
    fun initialize(type: RuntimeClass): Boolean {
        if (type in started) return false
        val order = ArrayDeque<RuntimeClass>()
        if (type.file.isInterface) order.add(type)
        else for (c in type.types) {
            if (c in started) continue
            if (c.file.isInterface) {
                if (c.file.methods.none { !it.isStatic && !it.isAbstract }) continue
            } else started.add(c)
            order.add(c)
        }
        frames.last().initializers = order
        return true
    }

    fun resumeInitialization(f: JvmStackFrame): Boolean {
        val order = f.initializers ?: return false
        while (order.isNotEmpty()) {
            val c = order.removeFirst()
            if (c.file.isInterface && !started.add(c)) continue
            for (field in c.declared.filter { it.index < 0 }) {
                val info = c.file.fields.first { it.name == field.name && it.descriptor == field.type.descriptor }
                val attr = info.attributes.singleOrNull { it.name == "ConstantValue" }
                if (attr != null) {
                    require(attr.info.size == 2 && !field.type.isReference)
                    val index = (attr.info[0].toUByte().toInt() shl 8) or attr.info[1].toUByte().toInt()
                    statics[field] = Slot.Integer(c.file.constantPool.entry<ConstantPoolEntry.Integer>(index).value)
                }
            }
            if (c.file.findMethod("<clinit>", "()V") != null) {
                enter(c.resolve("<clinit>", "()V", true))
                return true
            }
        }
        f.initializers = null
        return false
    }

    fun field(f: JvmStackFrame, c: RuntimeClass, op: Op, pc: Int) {
        val ref = c.file.constantPool.member(op.operand, 9)
        if (op.opcode == GETSTATIC && ref.className == "java/lang/System" &&
            ref.name == "out" && ref.descriptor == "Ljava/io/PrintStream;") {
            f.pushSlot(Slot.Output)
            return
        }
        val field = checkNotNull(c.loader).load(ref.className).field(ref.name, ref.descriptor)
        val static = op.opcode == GETSTATIC || op.opcode == PUTSTATIC
        require(static == (field.index < 0))
        if (static && initialize(field.owner)) {
            f.pc = pc
            return
        }
        when (op.opcode) {
            GETSTATIC -> f.pushSlot(statics[field] ?: if (field.type.isReference) Slot.Null else Slot.Integer(0))
            PUTSTATIC -> statics[field] = heap.checked(f.popSlot(), field.type)
            GETFIELD -> f.pushSlot(heap.read(f.popRef(), field))
            PUTFIELD -> {
                val value = f.popSlot()
                heap.write(f.popRef(), field, value)
            }
            else -> error("Expected field opcode")
        }
    }

    fun invoke(f: JvmStackFrame, c: RuntimeClass, op: Op, pc: Int) {
        val static = op.opcode == INVOKESTATIC
        val pool = c.file.constantPool
        val iface = op.opcode == INVOKEINTERFACE ||
            ((static || op.opcode == INVOKESPECIAL) && pool[op.operand] is ConstantPoolEntry.InterfaceMethodRef)
        val ref = pool.member(op.operand, if (iface) 11 else 10)
        if (op.opcode == INVOKEVIRTUAL && ref.className == "java/lang/String" &&
            ref.name == "length" && ref.descriptor == "()I") {
            val text = f.popRef()
            if (text == Slot.Null) throw GuestFault("NullPointerException")
            f.push((text as Slot.Text).value.length)
            return
        }
        if (op.opcode == INVOKEVIRTUAL && ref.className == "java/io/PrintStream" && ref.name == "println") {
            val line = when (ref.descriptor) {
                "()V" -> ""
                "(I)V" -> f.pop().toString()
                "(Ljava/lang/String;)V" -> when (val value = f.popRef()) {
                    Slot.Null -> "null"
                    is Slot.Text -> value.value
                    else -> error("Expected string")
                }
                else -> error("Unsupported println signature")
            }
            val receiver = f.popRef()
            if (receiver == Slot.Null) throw GuestFault("NullPointerException")
            require(receiver == Slot.Output)
            output(line)
            return
        }
        if (static && ref.className == "java/lang/System" && ref.name == "gc" && ref.descriptor == "()V") {
            heap.collect()
            return
        }
        if (op.opcode == INVOKESPECIAL && ref.className in faults && ref.name == "<init>" && ref.descriptor == "()V") {
            require((f.popRef() as? Slot.Fault)?.name == ref.className)
            return
        }
        if (op.opcode == INVOKESPECIAL && ref.className == OBJECT && ref.name == "<init>" && ref.descriptor == "()V") {
            heap.actual(f.popRef())
            return
        }
        require(!ref.name.startsWith('<') || (op.opcode == INVOKESPECIAL && ref.name == "<init>" && ref.descriptor.endsWith(")V")))
        val declared = checkNotNull(c.loader).load(ref.className)
        require(declared.file.isInterface == iface)
        val count = DescriptorParser.method(ref.descriptor).parameterCount
        if (op.opcode == INVOKEINTERFACE) require(op.increment == count + 1)
        val targetClass = if (static) declared else {
            val actual = heap.actual(f.receiver(count))
            require(declared in actual.types) { "Incompatible receiver" }
            val source = declared.declaration(ref.name, ref.descriptor)
            require(source?.file?.findMethod(ref.name, ref.descriptor)?.isStatic == false) {
                "Missing instance method $ref"
            }
            if (op.opcode == INVOKESPECIAL) declared else actual
        }
        val target = targetClass.resolve(ref.name, ref.descriptor, static)
        if (static && initialize(checkNotNull(target.owner))) {
            f.pc = pc
            return
        }
        val callee = enter(target)
        val params = checkNotNull(target.signature).parameterTypes
        for (i in params.indices.reversed()) {
            callee.storeSlot(i + if (static) 0 else 1, heap.checked(f.popSlot(), params[i]))
        }
        if (!static) callee.storeSlot(0, f.popRef())
    }
}
