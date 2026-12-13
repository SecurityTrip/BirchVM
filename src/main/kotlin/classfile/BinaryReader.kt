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
        require(count in 0..16_777_216) { "Invalid block size: $count" }
        return stream.readNBytes(count).also { require(it.size == count) { "Truncated block" } }
    }

    /** Reject trailing bytes in a complete structure. */
    fun requireEnd() = require(stream.read() == -1) { "Trailing bytes" }

    fun readInt(): Int = stream.readInt()

    fun readLong(): Long = stream.readLong()

    fun readFloat(): Float = stream.readFloat()

    fun readDouble(): Double = stream.readDouble()

    fun readUtf8(): String = stream.readUTF()

    override fun close() {
        stream.close()
    }
}