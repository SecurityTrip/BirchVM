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

    fun getMethodRef(index: Int): ResolvedMethod {
        val entry = entry<ConstantPoolEntry.MethodRef>(index)

        val nameAndType = entry<ConstantPoolEntry.NameAndType>(entry.nameAndTypeIndex)

        return ResolvedMethod(
            className = getClassName(entry.classIndex),
            name = getUtf8(nameAndType.nameIndex),
            descriptor = getUtf8(nameAndType.descriptorIndex)
        )
    }
}