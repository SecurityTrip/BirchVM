package ru.securitytrip.vm

import ru.securitytrip.enums.JvmOpcode
import ru.securitytrip.enums.JvmOpcode.*

internal sealed interface Slot {
    data class Integer(val value: Int) : Slot
    sealed interface Reference : Slot
    data class Text(val value: String) : Reference
    data object Output : Reference
    class Fault(val name: String) : Reference
    data object Null : Reference
    data class Handle(val offset: Int) : Reference
}

internal fun Slot.integer() = (this as? Slot.Integer)?.value ?: error("Expected int")
internal fun Slot.reference() = this as? Slot.Reference ?: error("Expected reference")

// JVM newarray atype codes.
internal val arrayTypes = mapOf("[Z" to 4, "[C" to 5, "[B" to 8, "[S" to 9, "[I" to 10)

/** Heap sizes are 32-bit words. Reachability is sampled at the last sweep. */
class HeapStatistics internal constructor(val capacity: Int) {
    var used = 0
        internal set
    val free get() = capacity - used
    var allocations = 0L
        internal set
    var reachable = 0
        internal set
    var collected = 0L
        internal set
    var cycles = 0L
        internal set
    var lastPauseNs = 0L
        internal set
    var maxPauseNs = 0L
        internal set
}

/** Nonmoving, first-fit heap. Zero at a block boundary denotes one free word. */
internal class ArrayHeap(
    capacity: Int,
    private val loader: RuntimeLoader?,
    private val stats: HeapStatistics,
    private val gcEnabled: Boolean
) {
    private val words = IntArray(capacity)
    private val marks = ByteArray(capacity)
    private var cursor = 0
    lateinit var roots: ((Int) -> Unit) -> Unit

    private fun reserve(count: Int): Int? {
        var i = cursor
        while (i <= words.size - count) {
            val start = i
            while (i - start < count && words[i] == 0) i++
            if (i - start == count) {
                cursor = i
                stats.used += count
                stats.allocations++
                return start
            }
            i += words[i + 1] + 2
        }
        return null
    }

    private fun block(tag: Int, length: Int): Slot.Handle {
        if (length > words.size - 2) throw GuestFault("OutOfMemoryError")
        val count = length + 2
        val base = reserve(count) ?: run {
            collect()
            reserve(count) ?: throw GuestFault("OutOfMemoryError")
        }
        words[base] = tag
        words[base + 1] = length
        return Slot.Handle(base)
    }

    fun collect() {
        if (!gcEnabled) return
        val start = System.nanoTime()
        fun mark(index: Int) { if (marks[index].toInt() == 0) marks[index] = 1 }
        roots(::mark)
        var changed: Boolean
        var live = 0
        do {
            changed = false
            for (i in marks.indices) if (marks[i].toInt() == 1) {
                marks[i] = 2
                live++
                if (words[i] < 0) {
                    val type = checkNotNull(loader).classes[words[i].inv()]
                    for (field in type.fields) if (field.type.isReference) {
                        val handle = words[i + 2 + field.index]
                        if (handle != 0) mark(handle - 1)
                    }
                    changed = true
                }
            }
        } while (changed)
        var base = 0
        while (base < words.size) {
            if (words[base] == 0) {
                base++
                continue
            }
            val count = words[base + 1] + 2
            if (marks[base].toInt() == 0) {
                words.fill(0, base, base + count)
                stats.used -= count
                stats.collected++
            }
            marks[base] = 0
            base += count
        }
        cursor = 0
        stats.reachable = live
        stats.cycles++
        stats.lastPauseNs = System.nanoTime() - start
        stats.maxPauseNs = maxOf(stats.lastPauseNs, stats.maxPauseNs)
    }

    fun allocate(kind: Int, length: Int): Slot.Handle {
        require(kind in arrayTypes.values) { "Unsupported array type $kind" }
        if (length < 0) throw GuestFault("NegativeArraySizeException")
        return block(kind, length)
    }

    private fun offset(ref: Slot.Reference) = when (ref) {
        Slot.Null -> throw GuestFault("NullPointerException")
        is Slot.Handle -> ref.offset
        else -> error("Expected heap reference")
    }

    fun length(ref: Slot.Reference): Int {
        val base = offset(ref)
        check(words[base] > 0) { "Expected array" }
        return words[base + 1]
    }

    fun instance(type: RuntimeClass): Slot.Handle {
        require(!type.file.isInterface && !type.file.isAbstract)
        return block(-1 - type.id, type.fields.size)
    }

    fun actual(ref: Slot.Reference): RuntimeClass {
        val tag = words[offset(ref)]
        check(tag < 0) { "Expected instance" }
        return checkNotNull(loader).classes[-1 - tag]
    }

    fun matches(ref: Slot.Reference, name: String): Boolean {
        if (ref == Slot.Null) return false
        if (ref is Slot.Fault) return ref.matches(name)
        if (name == OBJECT) return true
        if (ref is Slot.Text) return name == "java/lang/String"
        if (ref == Slot.Output) return name == "java/io/PrintStream"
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
            Slot.Output, is Slot.Text, is Slot.Fault -> error("Native references in instance fields unsupported")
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
        if (index !in 0 until words[base + 1]) throw GuestFault("ArrayIndexOutOfBoundsException")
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
