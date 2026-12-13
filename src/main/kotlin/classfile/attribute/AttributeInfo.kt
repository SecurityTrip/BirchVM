package ru.securitytrip.classfile.attribute

data class AttributeInfo(
    val nameIndex: Int,
    val name: String,
    val length: Int,
    val info: ByteArray
)