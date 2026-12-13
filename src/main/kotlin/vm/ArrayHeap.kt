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
internal class ArrayHeap(capacity: Int, private val loader: RuntimeLoader?) {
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

    fun length(ref: Slot.Reference): Int {
        val base = offset(ref)
        check(words[base] > 0) { "Expected array" }
        return words[base + 1]
    }

    fun instance(type: RuntimeClass): Slot.Handle {
        require(!type.file.isInterface && !type.file.isAbstract)
        val count = type.fields.size
        check(count <= words.size - next - 2) { "OutOfMemoryError: object heap" }
        val base = next
        words[base] = -1 - type.id
        words[base + 1] = count
        next += count + 2
        return Slot.Handle(base)
    }

    fun actual(ref: Slot.Reference): RuntimeClass {
        val tag = words[offset(ref)]
        check(tag < 0) { "Expected instance" }
        return checkNotNull(loader).classes[-1 - tag]
    }

    fun matches(ref: Slot.Reference, name: String): Boolean {
        if (ref == Slot.Null) return false
        if (name == OBJECT) return true
        val tag = words[offset(ref)]
        if (name.startsWith('[')) return arrayTypes[name] == tag
        val type = checkNotNull(loader).load(name)
        return tag < 0 && type in actual(ref).types
    }

    private fun fieldAddress(ref: Slot.Reference, field: Field): Int {
        check(field.index >= 0 && field.owner in actual(ref).types) { "Invalid field receiver" }
        return offset(ref) + 2 + field.index
    }

    fun read(ref: Slot.Reference, field: Field): Slot {
        val word = words[fieldAddress(ref, field)]
        return if (!field.type.isReference) Slot.Integer(word)
            else if (word == 0) Slot.Null else Slot.Handle(word - 1)
    }

    fun write(ref: Slot.Reference, field: Field, value: Slot) {
        val at = fieldAddress(ref, field)
        words[at] = when (val v = checked(value, field.type)) {
            Slot.Null -> 0
            is Slot.Handle -> v.offset + 1
            is Slot.Integer -> v.value
        }
    }

    fun checked(value: Slot, type: JvmType): Slot {
        if (type.descriptor == "I") value.integer()
        else if (value != Slot.Null) {
            val name = type.descriptor.removePrefix("L").removeSuffix(";")
            check(matches(value.reference(), name)) { "Reference type mismatch" }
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
