package ru.securitytrip.vm

import ru.securitytrip.classfile.code.CodeAttribute

class JvmStackFrame(
    val codeAttribute: CodeAttribute,
    internal val method: RuntimeMethod? = null
) {

    var pc: Int = 0

    val locals = IntArray(codeAttribute.maxLocals)

    private val stack = IntArray(codeAttribute.maxStack)

    private var sp = 0

    fun push(value: Int) {
        check(sp < stack.size) {
            "Operand stack overflow"
        }

        stack[sp++] = value
    }

    fun pop(): Int {
        check(sp > 0) {
            "Operand stack underflow"
        }

        return stack[--sp]
    }

    fun peek(): Int {
        check(sp > 0) {
            "Operand stack is empty"
        }

        return stack[sp - 1]
    }

    internal fun local(index: Int): Int {
        require(index in locals.indices) { "Invalid local $index" }
        return locals[index]
    }

    internal fun store(index: Int, value: Int) {
        require(index in locals.indices) { "Invalid local $index" }
        locals[index] = value
    }

    fun readU1(): Int {
        check(pc in codeAttribute.code.indices)
        return codeAttribute.code[pc++].toInt() and 0xFF
    }

    fun readS1(): Int {
        return readU1().toByte().toInt()
    }

    fun readS2(): Int {
        val high = readU1()
        val low = readU1()

        return ((high shl 8) or low).toShort().toInt()
    }

    fun stackSnapshot(): List<Int> {
        return stack.take(sp)
    }
}