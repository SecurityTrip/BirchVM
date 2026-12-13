package ru.securitytrip.vm

import ru.securitytrip.enums.JvmOpcode
import ru.securitytrip.enums.JvmOpcode.*

internal sealed interface Slot {
    data class Integer(val value: Int) : Slot
    sealed interface Reference : Slot
    data object Null : Reference
    data class Handle(val offset: Int) : Reference
}

internal fun Slot.integer() = (this as? Slot.Integer)?.value ?: error("Expected int")
internal fun Slot.reference() = this as? Slot.Reference ?: error("Expected reference")

// JVM newarray atype codes.
internal val arrayTypes = mapOf("[Z" to 4, "[C" to 5, "[B" to 8, "[S" to 9, "[I" to 10)

/** Per-invocation arena. Each array has a kind word and a length word. */
internal class ArrayHeap(capacity: Int) {
    private val words = IntArray(capacity)
    private var next = 0

    fun allocate(kind: Int, length: Int): Slot.Handle {
        require(kind in arrayTypes.values) { "Unsupported array type $kind" }
        require(length >= 0) { "NegativeArraySizeException" }
        check(length <= words.size - next - 2) { "OutOfMemoryError: array heap" }
        val offset = next
        words[offset] = kind
        words[offset + 1] = length
        next += length + 2
        return Slot.Handle(offset)
    }

    private fun offset(ref: Slot.Reference) = (ref as? Slot.Handle)?.offset ?: error("NullPointerException")

    fun length(ref: Slot.Reference) = words[offset(ref) + 1]

    fun checked(value: Slot, type: JvmType): Slot {
        if (type.descriptor == "I") value.integer()
        else if (value != Slot.Null) {
            check(words[offset(value.reference())] == arrayTypes[type.descriptor]) { "Array type mismatch" }
        }
        return value
    }

    private fun address(ref: Slot.Reference, index: Int, op: JvmOpcode): Int {
        val base = offset(ref)
        check(index in 0 until words[base + 1]) { "ArrayIndexOutOfBoundsException: $index" }
        val kind = words[base]
        check(when (op) {
            IALOAD, IASTORE -> kind == 10
            BALOAD, BASTORE -> kind == 4 || kind == 8
            CALOAD, CASTORE -> kind == 5
            SALOAD, SASTORE -> kind == 9
            else -> false
        }) { "Array type mismatch" }
        return base + 2 + index
    }

    fun load(ref: Slot.Reference, index: Int, op: JvmOpcode) = words[address(ref, index, op)]

    fun store(ref: Slot.Reference, index: Int, op: JvmOpcode, value: Int) {
        val at = address(ref, index, op)
        words[at] = when (words[offset(ref)]) {
            4 -> value and 1
            5 -> value and 65535
            8 -> value.toByte().toInt()
            9 -> value.toShort().toInt()
            else -> value
        }
    }
}
