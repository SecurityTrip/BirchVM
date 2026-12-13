package ru.securitytrip.vm

import ru.securitytrip.classfile.code.CodeAttribute
import ru.securitytrip.classfile.constant.ConstantPoolEntry
import ru.securitytrip.enums.JvmOpcode
import ru.securitytrip.enums.JvmOpcode.*

/** Bounded, iterative Java call stack. The instruction budget covers the whole invocation. */
class BytecodeInterpreter(
    private val maxFrames: Int = 128,
    private val maxSteps: Int = 1_000_000,
    private val heapWords: Int = 4096,
    private val gcEnabled: Boolean = true,
    private val output: (String) -> Unit = ::println
) {
    /** Counters for the last invocation, including failed allocations. */
    var statistics = HeapStatistics(heapWords)
        private set

    init { require(maxFrames > 0 && maxSteps > 0 && heapWords >= 0) }

    /** Compatibility entry point for code that needs no constant pool. */
    fun execute(codeAttribute: CodeAttribute, arguments: IntArray = intArrayOf()): Int? =
        execute(RuntimeMethod(null, "<code>", null, codeAttribute), arguments)

    /** Execute a linked static method, returning null for void. */
    fun execute(method: RuntimeMethod, arguments: IntArray = intArrayOf()): Int? {
        require(method.signature == null || arguments.size == method.signature.parameterCount)
        require(arguments.size <= method.code.maxLocals)
        val frames = ArrayDeque<JvmStackFrame>()
        frames.addLast(JvmStackFrame(method.code, method))
        require(method.signature?.parameterTypes?.all { it.descriptor == "I" } != false &&
            method.signature?.returnType?.isReference != true) { "Integer entry points only" }
        arguments.forEachIndexed { index, value -> frames.last().store(index, value) }
        statistics = HeapStatistics(heapWords)
        val heap = ArrayHeap(heapWords, method.owner?.loader, statistics, gcEnabled)
        val execution = Execution(frames, heap, maxFrames, output)
        method.owner?.let { execution.initialize(it) }
        var remaining = maxSteps
        while (true) {
            val f = frames.last()
            val current = checkNotNull(f.method)
            val pc = f.pc
            try {
                if (execution.resumeInitialization(f)) continue
                check(remaining-- > 0) { "Instruction limit exceeded" }
                f.activePc = pc
                val instruction = current.instructions[pc]
                val op = instruction.opcode
                val arg = instruction.operand
                f.pc = current.instructions.next(pc)
                when (op) {
                    NOP -> Unit
                    ICONST_M1, ICONST_0, ICONST_1, ICONST_2, ICONST_3, ICONST_4, ICONST_5 ->
                        f.push(op.code - ICONST_0.code)
                    BIPUSH, SIPUSH -> f.push(arg)
                    LDC, LDC_W -> {
                        val pool = requireNotNull(current.owner).file.constantPool
                        when (val entry = pool[arg]) {
                            is ConstantPoolEntry.Integer -> f.push(entry.value)
                            is ConstantPoolEntry.StringRef -> {
                                val text = pool.getUtf8(entry.stringIndex)
                                require(text.none { it.code == 0 || it.isSurrogate() })
                                f.pushSlot(Slot.Text(text))
                            }
                            else -> error("Unsupported ldc constant")
                        }
                    }
                    ILOAD -> f.push(f.local(arg))
                    ILOAD_0, ILOAD_1, ILOAD_2, ILOAD_3 -> f.push(f.local(op.code - ILOAD_0.code))
                    ISTORE -> f.store(arg, f.pop())
                    ISTORE_0, ISTORE_1, ISTORE_2, ISTORE_3 -> f.store(op.code - ISTORE_0.code, f.pop())
                    IINC -> f.store(arg, f.local(arg) + instruction.increment)
                    POP -> f.popSlot()
                    DUP -> f.pushSlot(f.top())
                    DUP2, SWAP -> {
                        val top = f.popSlot()
                        val below = f.popSlot()
                        if (op == DUP2) {
                            f.pushSlot(below)
                            f.pushSlot(top)
                            f.pushSlot(below)
                            f.pushSlot(top)
                        } else {
                            f.pushSlot(top)
                            f.pushSlot(below)
                        }
                    }
                    ACONST_NULL -> f.pushSlot(Slot.Null)
                    ALOAD, ALOAD_0, ALOAD_1, ALOAD_2, ALOAD_3 ->
                        f.pushSlot(f.slot(if (op == ALOAD) arg else op.code - ALOAD_0.code).reference())
                    ASTORE, ASTORE_0, ASTORE_1, ASTORE_2, ASTORE_3 ->
                        f.storeSlot(if (op == ASTORE) arg else op.code - ASTORE_0.code, f.popRef())
                    NEWARRAY -> f.pushSlot(heap.allocate(arg, f.pop()))
                    ARRAYLENGTH -> f.push(heap.length(f.popRef()))
                    IALOAD, BALOAD, CALOAD, SALOAD -> {
                        val index = f.pop()
                        f.push(heap.load(f.popRef(), index, op))
                    }
                    IASTORE, BASTORE, CASTORE, SASTORE -> {
                        val value = f.pop()
                        val index = f.pop()
                        heap.store(f.popRef(), index, op, value)
                    }
                    IFNULL, IFNONNULL -> if ((f.popRef() == Slot.Null) == (op == IFNULL)) f.pc = arg
                    IF_ACMPEQ, IF_ACMPNE -> if ((f.popRef() == f.popRef()) == (op == IF_ACMPEQ)) f.pc = arg
                    INEG -> f.push(-f.pop())
                    I2B -> f.push(f.pop().toByte().toInt())
                    I2C -> f.push(f.pop() and 65535)
                    I2S -> f.push(f.pop().toShort().toInt())
                    IADD, ISUB, IMUL, IDIV, IREM, ISHL, ISHR, IUSHR, IAND, IOR, IXOR -> {
                        val b = f.pop()
                        f.push(binary(op, f.pop(), b))
                    }
                    IFEQ, IFNE, IFLT, IFGE, IFGT, IFLE,
                    IF_ICMPEQ, IF_ICMPNE, IF_ICMPLT, IF_ICMPGE, IF_ICMPGT, IF_ICMPLE -> {
                        val b = if (op.code >= IF_ICMPEQ.code) f.pop() else 0
                        if (compare(op, f.pop(), b)) f.pc = arg
                    }
                    GOTO, GOTO_W -> f.pc = arg
                    TABLESWITCH, LOOKUPSWITCH -> f.pc = instruction.cases[f.pop()] ?: arg
                    NEW -> {
                        val owner = requireNotNull(current.owner)
                        val name = owner.file.constantPool.getClassName(arg)
                        if (name in faults) {
                            f.pushSlot(Slot.Fault(name))
                            continue
                        }
                        val type = checkNotNull(owner.loader).load(name)
                        if (execution.initialize(type)) f.pc = pc else f.pushSlot(heap.instance(type))
                    }
                    INSTANCEOF, CHECKCAST -> {
                        val name = requireNotNull(current.owner).file.constantPool.getClassName(arg)
                        val ref = f.popRef()
                        val matches = heap.matches(ref, name)
                        if (op == INSTANCEOF) f.push(if (matches) 1 else 0)
                        else {
                            if (ref != Slot.Null && !matches) throw GuestFault("ClassCastException")
                            f.pushSlot(ref)
                        }
                    }
                    DUP_X1 -> {
                        val top = f.popSlot()
                        val below = f.popSlot()
                        f.pushSlot(top)
                        f.pushSlot(below)
                        f.pushSlot(top)
                    }
                    GETSTATIC, PUTSTATIC, GETFIELD, PUTFIELD ->
                        execution.field(f, requireNotNull(current.owner), instruction, pc)
                    INVOKESTATIC, INVOKESPECIAL, INVOKEVIRTUAL, INVOKEINTERFACE ->
                        execution.invoke(f, requireNotNull(current.owner), instruction, pc)
                    ATHROW -> when (val ref = f.popRef()) {
                        Slot.Null -> throw GuestFault("NullPointerException")
                        is Slot.Fault -> throw GuestFault(ref)
                        else -> error("Expected Throwable")
                    }
                    ARETURN -> {
                        val type = checkNotNull(current.signature).returnType
                        check(type.isReference && frames.size > 1) { "Wrong return opcode" }
                        val ref = heap.checked(f.popRef(), type)
                        frames.removeLast()
                        frames.last().pushSlot(ref)
                    }
                    IRETURN, RETURN -> {
                        val result = if (op == IRETURN) f.pop() else null
                        current.signature?.let {
                            check(it.returnType.descriptor == (if (result == null) "V" else "I")) { "Wrong return opcode" }
                        }
                        frames.removeLast()
                        if (frames.isEmpty()) return result
                        if (result != null) frames.last().push(result)
                    }
                }
            } catch (e: RuntimeException) {
                if (e is GuestFault && handle(frames, e.exception)) continue
                val trace = frames.asReversed().joinToString("\n    at ") {
                    "${it.method?.label} pc=${it.activePc}"
                }
                throw IllegalStateException("$trace: ${e.message}", e)
            }
        }
    }

    private fun compare(op: JvmOpcode, a: Int, b: Int) = when (op) {
        IFEQ, IF_ICMPEQ -> a == b
        IFNE, IF_ICMPNE -> a != b
        IFLT, IF_ICMPLT -> a < b
        IFGE, IF_ICMPGE -> a >= b
        IFGT, IF_ICMPGT -> a > b
        IFLE, IF_ICMPLE -> a <= b
        else -> error("Invalid comparison $op")
    }

    private fun binary(op: JvmOpcode, a: Int, b: Int) = when (op) {
        IADD -> a + b
        ISUB -> a - b
        IMUL -> a * b
        IDIV -> if (b == 0) throw GuestFault("ArithmeticException") else a / b
        IREM -> if (b == 0) throw GuestFault("ArithmeticException") else a % b
        ISHL -> a shl b
        ISHR -> a shr b
        IUSHR -> a ushr b
        IAND -> a and b
        IOR -> a or b
        IXOR -> a xor b
        else -> error("Invalid operation $op")
    }
}
