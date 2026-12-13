package ru.securitytrip.classfile.code

import ru.securitytrip.classfile.ExceptionTableEntry
import ru.securitytrip.classfile.attribute.AttributeInfo

data class CodeAttribute(
    val maxStack: Int,
    val maxLocals: Int,
    val code: ByteArray,
    val exceptionTable: List<ExceptionTableEntry>,
    val attributes: List<AttributeInfo>
)