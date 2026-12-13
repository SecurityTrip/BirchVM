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

    fun getUtf8(index: Int): String {
        val entry = this[index] as ConstantPoolEntry.Utf8

        return entry.value
    }

    fun getClassName(index: Int): String {
        val entry = this[index] as ConstantPoolEntry.Class

        return getUtf8(entry.nameIndex)
    }

    fun getMethodRef(index: Int): ResolvedMethod {
        val entry = this[index] as ConstantPoolEntry.MethodRef

        val nameAndType = this[entry.nameAndTypeIndex]
                as ConstantPoolEntry.NameAndType

        return ResolvedMethod(
            className = getClassName(entry.classIndex),
            name = getUtf8(nameAndType.nameIndex),
            descriptor = getUtf8(nameAndType.descriptorIndex)
        )
    }
}