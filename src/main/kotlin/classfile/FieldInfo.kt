package ru.securitytrip.classfile

import ru.securitytrip.classfile.attribute.AttributeInfo

data class FieldInfo(
    val accessFlags: Int,
    val name: String,
    val descriptor: String,
    val attributes: List<AttributeInfo>
) {
    val isStatic: Boolean
        get() = (accessFlags and 0x0008) != 0

    val isFinal: Boolean
        get() = (accessFlags and 0x0010) != 0
}