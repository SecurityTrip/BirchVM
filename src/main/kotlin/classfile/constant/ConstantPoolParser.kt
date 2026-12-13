package ru.securitytrip.classfile.constant

import ru.securitytrip.classfile.BinaryReader

class ConstantPoolParser {

    fun parse(
        reader: BinaryReader,
        count: Int
    ): List<ConstantPoolEntry?> {

        require(count > 0)

        val entries = MutableList<ConstantPoolEntry?>(count) {
            null
        }

        var index = 1

        while (index < count) {
            val tag = reader.readU1()

            val entry = when (tag) {
                1 -> ConstantPoolEntry.Utf8(
                    reader.readUtf8()
                )

                3 -> ConstantPoolEntry.Integer(
                    reader.readInt()
                )

                4 -> ConstantPoolEntry.Float(
                    reader.readFloat()
                )

                5 -> ConstantPoolEntry.Long(
                    reader.readLong()
                )

                6 -> ConstantPoolEntry.Double(
                    reader.readDouble()
                )

                7 -> ConstantPoolEntry.Class(
                    reader.readU2()
                )

                8 -> ConstantPoolEntry.StringRef(
                    reader.readU2()
                )

                9 -> ConstantPoolEntry.FieldRef(
                    reader.readU2(),
                    reader.readU2()
                )

                10 -> ConstantPoolEntry.MethodRef(
                    reader.readU2(),
                    reader.readU2()
                )

                11 -> ConstantPoolEntry.InterfaceMethodRef(
                    reader.readU2(),
                    reader.readU2()
                )

                12 -> ConstantPoolEntry.NameAndType(
                    reader.readU2(),
                    reader.readU2()
                )

                15 -> ConstantPoolEntry.MethodHandle(
                    reader.readU1(),
                    reader.readU2()
                )

                16 -> ConstantPoolEntry.MethodType(
                    reader.readU2()
                )

                18 -> ConstantPoolEntry.InvokeDynamic(
                    reader.readU2(),
                    reader.readU2()
                )

                else -> error(
                    "Unsupported constant pool tag: $tag"
                )
            }

            entries[index] = entry

            if (tag == 5 || tag == 6) {
                require(index + 1 < count)
                index += 2
            } else {
                index++
            }
        }

        return entries
    }
}