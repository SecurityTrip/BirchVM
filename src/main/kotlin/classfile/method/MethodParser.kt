package ru.securitytrip.classfile.method

import ru.securitytrip.classfile.BinaryReader
import ru.securitytrip.classfile.attribute.AttributeParser
import ru.securitytrip.classfile.constant.ConstantPool

class MethodParser {

    private val attributeParser = AttributeParser()

    fun parse(
        reader: BinaryReader,
        constantPool: ConstantPool
    ): MethodInfo {
        val accessFlags = reader.readU2()
        val nameIndex = reader.readU2()
        val descriptorIndex = reader.readU2()

        val attributes = attributeParser.parseAll(
            reader,
            constantPool
        )

        return MethodInfo(
            accessFlags = accessFlags,
            name = constantPool.getUtf8(nameIndex),
            descriptor = constantPool.getUtf8(descriptorIndex),
            attributes = attributes
        )
    }
}