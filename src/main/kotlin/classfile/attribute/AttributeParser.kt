package ru.securitytrip.classfile.attribute

import ru.securitytrip.classfile.BinaryReader
import ru.securitytrip.classfile.constant.ConstantPool

class AttributeParser {

    fun parse(
        reader: BinaryReader,
        constantPool: ConstantPool
    ): AttributeInfo {
        val nameIndex = reader.readU2()
        val length = reader.readU4()

        require(length <= Int.MAX_VALUE.toLong()) {
            "Attribute is too large"
        }

        return AttributeInfo(
            nameIndex = nameIndex,
            name = constantPool.getUtf8(nameIndex),
            length = length.toInt(),
            info = reader.readBytes(length.toInt())
        )
    }

    fun parseAll(
        reader: BinaryReader,
        constantPool: ConstantPool
    ): List<AttributeInfo> {
        val count = reader.readU2()

        return List(count) {
            parse(reader, constantPool)
        }
    }
}