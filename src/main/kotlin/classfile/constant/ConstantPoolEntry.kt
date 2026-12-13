package ru.securitytrip.classfile.constant

sealed interface ConstantPoolEntry {

    data class Utf8(val value: String) : ConstantPoolEntry

    data class Integer(val value: Int) : ConstantPoolEntry

    data class Float(val value: kotlin.Float) : ConstantPoolEntry

    data class Long(val value: kotlin.Long) : ConstantPoolEntry

    data class Double(val value: kotlin.Double) : ConstantPoolEntry

    data class Class(val nameIndex: Int) : ConstantPoolEntry

    data class StringRef(val stringIndex: Int) : ConstantPoolEntry

    data class FieldRef(
        val classIndex: Int,
        val nameAndTypeIndex: Int
    ) : ConstantPoolEntry

    data class MethodRef(
        val classIndex: Int,
        val nameAndTypeIndex: Int
    ) : ConstantPoolEntry

    data class InterfaceMethodRef(
        val classIndex: Int,
        val nameAndTypeIndex: Int
    ) : ConstantPoolEntry

    data class NameAndType(
        val nameIndex: Int,
        val descriptorIndex: Int
    ) : ConstantPoolEntry

    data class MethodHandle(
        val referenceKind: Int,
        val referenceIndex: Int
    ) : ConstantPoolEntry

    data class MethodType(
        val descriptorIndex: Int
    ) : ConstantPoolEntry

    data class InvokeDynamic(
        val bootstrapMethodAttrIndex: Int,
        val nameAndTypeIndex: Int
    ) : ConstantPoolEntry
}