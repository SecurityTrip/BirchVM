package ru.securitytrip.vm

import ru.securitytrip.classfile.code.CodeAttribute

class JvmStackFrame(
    val codeAttribute: CodeAttribute,
    internal val method: RuntimeMethod? = null
) {

    var pc: Int = 0
    internal var activePc = 0
    internal fun clearOperands() {
        stack.fill(null, 0, sp)
        sp = 0
    }
    internal var initializers: ArrayDeque<RuntimeClass>? = null

    private val locals = arrayOfNulls<Slot>(codeAttribute.maxLocals)
    private val stack = arrayOfNulls<Slot>(codeAttribute.maxStack)
    private var sp = 0

    internal fun visitRoots(mark: (Int) -> Unit) {
        for (cell in locals) if (cell is Slot.Handle) mark(cell.offset)
        for (i in 0 until sp) (stack[i] as? Slot.Handle)?.let { mark(it.offset) }
    }

    fun push(value: Int) = pushSlot(Slot.Integer(value))
    fun pop(): Int = popSlot().integer()
    fun peek(): Int = top().integer()

    internal fun pushSlot(value: Slot) {
        check(sp < stack.size) { "Operand stack overflow" }
        stack[sp++] = value
    }

    internal fun popSlot(): Slot {
        val value = top()
        stack[--sp] = null
        return value
    }

    internal fun receiver(arguments: Int): Slot.Reference {
        check(sp > arguments) { "Missing receiver" }
        return checkNotNull(stack[sp - 1 - arguments]).reference()
    }

    internal fun top(): Slot {
        check(sp > 0) { "Operand stack underflow" }
        return checkNotNull(stack[sp - 1])
    }

    internal fun popRef() = popSlot().reference()

    internal fun slot(index: Int): Slot {
        require(index in locals.indices) { "Invalid local $index" }
        return checkNotNull(locals[index]) { "Uninitialized local $index" }
    }

    internal fun local(index: Int) = slot(index).integer()
    internal fun store(index: Int, value: Int) = storeSlot(index, Slot.Integer(value))

    internal fun storeSlot(index: Int, value: Slot) {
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
        return stack.take(sp).map { checkNotNull(it).integer() }
    }
}