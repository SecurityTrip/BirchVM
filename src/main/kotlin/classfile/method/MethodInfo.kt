package ru.securitytrip.classfile.method

import ru.securitytrip.classfile.attribute.AttributeInfo

data class MethodInfo(
    val accessFlags: Int,
    val name: String,
    val descriptor: String,
    val attributes: List<AttributeInfo>
) {
    val isStatic: Boolean
        get() = (accessFlags and 0x0008) != 0

    val isNative: Boolean
        get() = (accessFlags and 0x0100) != 0

    val isAbstract: Boolean
        get() = (accessFlags and 0x0400) != 0

    val codeAttribute: AttributeInfo?
        get() = attributes.firstOrNull {
            it.name == "Code"
        }
}