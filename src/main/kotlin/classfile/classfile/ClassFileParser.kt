package ru.securitytrip.classfile.classfile

import ru.securitytrip.classfile.BinaryReader
import ru.securitytrip.classfile.constant.ConstantPool
import ru.securitytrip.classfile.constant.ConstantPoolParser
import ru.securitytrip.classfile.FieldParser
import ru.securitytrip.classfile.method.MethodParser
import ru.securitytrip.classfile.attribute.AttributeParser
import java.io.File

class ClassFileParser {

    private val fieldParser = FieldParser()
    private val methodParser = MethodParser()
    private val attributeParser = AttributeParser()

    private val constantPoolParser = ConstantPoolParser()

    fun parse(file: File): ClassFile {
        require(file.length() in 1..16_777_216L) { "Invalid class size" }
        BinaryReader(file.inputStream().buffered()).use { reader ->

            val magic = reader.readU4()

            require(magic == 0xCAFEBABEL) {
                "Invalid class file magic number"
            }

            val minorVersion = reader.readU2()
            val majorVersion = reader.readU2()
            require(majorVersion == 52 && minorVersion == 0) { "Expected class version 52.0" }
            val constantPoolCount = reader.readU2()

            val constantPool = ConstantPool(
                constantPoolParser.parse(
                    reader,
                    constantPoolCount
                )
            )

            val accessFlags = reader.readU2()
            val thisClass = reader.readU2()
            val superClass = reader.readU2()

            val interfacesCount = reader.readU2()

            val interfaces = List(interfacesCount) {
                reader.readU2()
            }

            val fieldsCount = reader.readU2()

            val fields = List(fieldsCount) {
                fieldParser.parse(reader, constantPool)
            }

            val methodsCount = reader.readU2()

            val methods = List(methodsCount) {
                methodParser.parse(reader, constantPool)
            }

            val attributes = attributeParser.parseAll(
                reader,
                constantPool
            )

            reader.requireEnd()
            return ClassFile(
                magic = magic,
                minorVersion = minorVersion,
                majorVersion = majorVersion,
                constantPoolCount = constantPoolCount,
                constantPool = constantPool,
                accessFlags = accessFlags,
                thisClass = thisClass,
                superClass = superClass,
                interfaces = interfaces,
                fields = fields,
                methods = methods,
                attributes = attributes
            )
        }
    }
}