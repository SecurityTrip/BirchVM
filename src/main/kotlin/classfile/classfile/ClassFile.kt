package ru.securitytrip.classfile.classfile

import ru.securitytrip.classfile.constant.ConstantPool
import ru.securitytrip.classfile.FieldInfo
import ru.securitytrip.classfile.method.MethodInfo
import ru.securitytrip.classfile.attribute.AttributeInfo

data class ClassFile(
    val magic: Long,
    val minorVersion: Int,
    val majorVersion: Int,
    val constantPoolCount: Int,
    val constantPool: ConstantPool,

    val accessFlags: Int,
    val thisClass: Int,
    val superClass: Int,
    val interfaces: List<Int>,

    val fields: List<FieldInfo>,
    val methods: List<MethodInfo>,
    val attributes: List<AttributeInfo>
) {

    val className: String
        get() = constantPool.getClassName(thisClass)

    val superClassName: String?
        get() = if (superClass == 0) {
            null
        } else {
            constantPool.getClassName(superClass)
        }

    val isPublic: Boolean
        get() = (accessFlags and 0x0001) != 0

    val isFinal: Boolean
        get() = (accessFlags and 0x0010) != 0

    val isInterface: Boolean
        get() = (accessFlags and 0x0200) != 0

    val isAbstract: Boolean
        get() = (accessFlags and 0x0400) != 0

    fun findMethod(
        name: String,
        descriptor: String
    ): MethodInfo? {
        return methods.firstOrNull {
            it.name == name &&
                    it.descriptor == descriptor
        }
    }
}