package ru.securitytrip.vm

import ru.securitytrip.classfile.code.CodeAttribute

class JvmStackFrame(
    val codeAttribute: CodeAttribute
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

    fun readU1(): Int {
        return codeAttribute.code[pc++].toInt() and 0xFF
    }

    fun readS1(): Int {
        return codeAttribute.code[pc++].toInt()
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