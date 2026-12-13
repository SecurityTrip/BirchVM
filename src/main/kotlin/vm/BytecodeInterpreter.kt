package ru.securitytrip.vm

import ru.securitytrip.classfile.code.CodeAttribute
import ru.securitytrip.classfile.constant.ConstantPoolEntry
import ru.securitytrip.enums.JvmOpcode
import ru.securitytrip.enums.JvmOpcode.*

/** Bounded, iterative Java call stack. The instruction budget covers the whole invocation. */
class BytecodeInterpreter(private val maxFrames: Int = 128, private val maxSteps: Int = 1_000_000) {
    init { require(maxFrames > 0 && maxSteps > 0) }

    /** Compatibility entry point for code that needs no constant pool. */
    fun execute(codeAttribute: CodeAttribute, arguments: IntArray = intArrayOf()): Int? =
        execute(RuntimeMethod(null, "<code>", null, codeAttribute), arguments)

    /** Execute a linked static method, returning null for void. */
    fun execute(method: RuntimeMethod, arguments: IntArray = intArrayOf()): Int? {
        require(method.signature == null || arguments.size == method.signature.parameterCount)
        require(arguments.size <= method.code.maxLocals)
        val frames = ArrayDeque<JvmStackFrame>()
        frames.addLast(JvmStackFrame(method.code, method))
        arguments.copyInto(frames.last().locals)
        var remaining = maxSteps
        while (true) {
            val f = frames.last()
            val current = checkNotNull(f.method)
            val pc = f.pc
            try {
                check(remaining-- > 0) { "Instruction limit exceeded" }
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
                        f.push(pool.entry<ConstantPoolEntry.Integer>(arg).value)
                    }
                    ILOAD -> f.push(f.local(arg))
                    ILOAD_0, ILOAD_1, ILOAD_2, ILOAD_3 -> f.push(f.local(op.code - ILOAD_0.code))
                    ISTORE -> f.store(arg, f.pop())
                    ISTORE_0, ISTORE_1, ISTORE_2, ISTORE_3 -> f.store(op.code - ISTORE_0.code, f.pop())
                    IINC -> f.store(arg, f.local(arg) + instruction.increment)
                    POP -> f.pop()
                    DUP -> f.push(f.peek())
                    SWAP -> {
                        val top = f.pop()
                        val below = f.pop()
                        f.push(top)
                        f.push(below)
                    }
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
                    INVOKESTATIC -> {
                        check(frames.size < maxFrames) { "StackOverflowError: frame limit $maxFrames" }
                        val target = requireNotNull(current.owner).resolve(arg)
                        val callee = JvmStackFrame(target.code, target)
                        for (i in checkNotNull(target.signature).parameterTypes.indices.reversed()) {
                            callee.store(i, f.pop())
                        }
                        frames.addLast(callee)
                    }
                    IRETURN, RETURN -> {
                        val result = if (op == IRETURN) f.pop() else null
                        current.signature?.let {
                            check((it.returnType.descriptor == "V") == (result == null)) { "Wrong return opcode" }
                        }
                        frames.removeLast()
                        if (frames.isEmpty()) return result
                        if (result != null) frames.last().push(result)
                    }
                }
            } catch (e: RuntimeException) {
                throw IllegalStateException("${current.label} pc=$pc: ${e.message}", e)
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
        IDIV -> a / b
        IREM -> a % b
        ISHL -> a shl b
        ISHR -> a shr b
        IUSHR -> a ushr b
        IAND -> a and b
        IOR -> a or b
        IXOR -> a xor b
        else -> error("Invalid operation $op")
    }
}
