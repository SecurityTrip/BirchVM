package ru.securitytrip.vm

/** A JVM type in descriptor notation. Arrays occupy one reference slot. */
@JvmInline
value class JvmType internal constructor(val descriptor: String) {
    val slots: Int get() = when (descriptor) {
        "V" -> 0
        "J", "D" -> 2
        else -> 1
    }
}

/** Parsed method signature with JVM local slot accounting. */
data class MethodDescriptor(val parameterTypes: List<JvmType>, val returnType: JvmType) {
    val parameterCount = parameterTypes.size
    val parameterSlotCount = parameterTypes.sumOf { it.slots }
}

/** Strict field and method descriptor reader (JVMS 4.3). */
object DescriptorParser {
    fun field(text: String): JvmType = Reader(text).run { type().also { end() } }

    fun method(text: String): MethodDescriptor = Reader(text).run {
        require(take('('))
        val parameters = mutableListOf<JvmType>()
        var slots = 0
        while (!take(')')) {
            val parameter = type()
            slots += parameter.slots
            require(slots <= 255)
            parameters.add(parameter)
        }
        val result = if (take('V')) JvmType("V") else type()
        end()
        MethodDescriptor(parameters, result)
    }

    private class Reader(val text: String) {
        var index = 0
        fun end() = require(index == text.length) { "Trailing descriptor data" }
        fun take(c: Char): Boolean {
            if (text.getOrNull(index) != c) return false
            index++
            return true
        }

        fun type(): JvmType {
            val start = index
            while (take('[')) require(index - start <= 255)
            if (take('L')) {
                val end = text.indexOf(';', index)
                require(end > index)
                val name = text.substring(index, end)
                require(name.none { it == '.' || it == '[' } && name.split('/').none { it.isEmpty() })
                index = end + 1
            } else {
                require(index < text.length && text[index++] in "BCDFIJSZ") { "Invalid descriptor: $text" }
            }
            return JvmType(text.substring(start, index))
        }
    }
}
