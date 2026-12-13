package ru.securitytrip.classfile.code

import ru.securitytrip.classfile.BinaryReader
import ru.securitytrip.classfile.ExceptionTableEntry
import ru.securitytrip.classfile.attribute.AttributeInfo
import ru.securitytrip.classfile.attribute.AttributeParser
import ru.securitytrip.classfile.constant.ConstantPool

class CodeAttributeParser {

    private val attributeParser = AttributeParser()

    fun parse(
        attribute: AttributeInfo,
        constantPool: ConstantPool
    ): CodeAttribute {

        require(attribute.name == "Code")

        BinaryReader(attribute.info.inputStream()).use { reader ->

            val maxStack = reader.readU2()
            val maxLocals = reader.readU2()

            val codeLength = reader.readU4()

            require(codeLength in 1L..65535L)

            val code = reader.readBytes(
                codeLength.toInt()
            )

            val exceptionTableLength = reader.readU2()

            val exceptionTable = List(exceptionTableLength) {
                ExceptionTableEntry(
                    startPc = reader.readU2(),
                    endPc = reader.readU2(),
                    handlerPc = reader.readU2(),
                    catchType = reader.readU2()
                )
            }

            val attributes = attributeParser.parseAll(
                reader,
                constantPool
            )

            reader.requireEnd()
            return CodeAttribute(
                maxStack = maxStack,
                maxLocals = maxLocals,
                code = code,
                exceptionTable = exceptionTable,
                attributes = attributes
            )
        }
    }
}