package ru.securitytrip.classfile.constant

import ru.securitytrip.classfile.ResolvedMethod

class ConstantPool(
    val entries: List<ConstantPoolEntry?>
) {

    operator fun get(index: Int): ConstantPoolEntry {
        require(index in 1 until entries.size) {
            "Invalid constant pool index: $index"
        }

        return entries[index]
            ?: error("Empty constant pool entry: $index")
    }

    internal inline fun <reified T : ConstantPoolEntry> entry(index: Int): T =
        this[index] as? T ?: error("Expected ${T::class.simpleName} at #$index")

    fun getUtf8(index: Int): String {
        val entry = entry<ConstantPoolEntry.Utf8>(index)

        return entry.value
    }

    fun getClassName(index: Int): String {
        val entry = entry<ConstantPoolEntry.Class>(index)

        return getUtf8(entry.nameIndex)
    }

    internal fun member(index: Int, tag: Int): ResolvedMethod {
        val (owner, pair) = when (val item = this[index]) {
            is ConstantPoolEntry.FieldRef -> { require(tag == 9); item.classIndex to item.nameAndTypeIndex }
            is ConstantPoolEntry.MethodRef -> { require(tag == 10); item.classIndex to item.nameAndTypeIndex }
            is ConstantPoolEntry.InterfaceMethodRef -> { require(tag == 11); item.classIndex to item.nameAndTypeIndex }
            else -> error("Invalid member #$index")
        }
        val type = entry<ConstantPoolEntry.NameAndType>(pair)
        return ResolvedMethod(getClassName(owner), getUtf8(type.nameIndex), getUtf8(type.descriptorIndex))
    }

    fun getMethodRef(index: Int): ResolvedMethod = member(index, 10)
}
