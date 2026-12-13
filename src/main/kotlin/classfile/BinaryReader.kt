package ru.securitytrip.classfile

import java.io.DataInputStream
import java.io.InputStream

class BinaryReader(input: InputStream) : AutoCloseable {

    private val stream = DataInputStream(input)

    fun readU1(): Int {
        return stream.readUnsignedByte()
    }

    fun readU2(): Int {
        return stream.readUnsignedShort()
    }

    fun readU4(): Long {
        return stream.readInt().toLong() and 0xFFFFFFFFL
    }

    fun readBytes(count: Int): ByteArray {
        val bytes = ByteArray(count)
        stream.readFully(bytes)
        return bytes
    }

    fun readInt(): Int = stream.readInt()

    fun readLong(): Long = stream.readLong()

    fun readFloat(): Float = stream.readFloat()

    fun readDouble(): Double = stream.readDouble()

    fun readUtf8(): String = stream.readUTF()

    override fun close() {
        stream.close()
    }
}