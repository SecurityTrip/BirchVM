package ru.securitytrip.vm

import ru.securitytrip.enums.JvmOpcode
import ru.securitytrip.enums.JvmOpcode.*

private val JvmOpcode.shortBranch: Boolean
    get() = code in IFEQ.code..GOTO.code || this == IFNULL || this == IFNONNULL

internal data class Op(
    val opcode: JvmOpcode,
    val operand: Int = 0,
    val increment: Int = 0,
    val cases: Map<Int, Int> = emptyMap()
)

/** Decode once per method. Null entries mark operand bytes, including switch padding. */
internal class Bytecode(private val bytes: ByteArray, private val label: String) {
    private val ops = arrayOfNulls<Op>(bytes.size)
    private val ends = IntArray(bytes.size)
    private var cursor = 0

    operator fun get(pc: Int) = ops.getOrNull(pc) ?: error("$label invalid instruction boundary pc=$pc")

    fun next(pc: Int): Int = ends[pc]

    fun listing() = buildString {
        ops.forEachIndexed { pc, op ->
            if (op != null) {
                append("$pc: ${op.opcode.name.lowercase()}")
                if (next(pc) > pc + 1) append(" ${op.operand}")
                if (op.opcode == IINC || op.opcode == INVOKEINTERFACE) append(" ${op.increment}")
                if (op.cases.isNotEmpty()) append(" ${op.cases}")
                appendLine()
            }
        }
    }

    init {
        while (cursor < bytes.size) {
            val pc = cursor
            try {
                ops[pc] = decode(pc)
                ends[pc] = cursor
            } catch (e: RuntimeException) {
                throw IllegalArgumentException("$label pc=$pc: ${e.message}", e)
            }
        }
        for (op in ops.filterNotNull()) {
            if (op.opcode.shortBranch || op.opcode == GOTO_W ||
                op.opcode == TABLESWITCH || op.opcode == LOOKUPSWITCH) {
                get(op.operand)
                op.cases.values.forEach { get(it) }
            }
        }
    }

    private fun u1(): Int {
        require(cursor < bytes.size) { "Truncated instruction" }
        return bytes[cursor++].toInt() and 255
    }
    private fun u2() = (u1() shl 8) or u1()
    private fun s4() = (u2() shl 16) or u2()

    private fun decode(pc: Int): Op {
        val op = JvmOpcode.fromCode(u1())
        return when (op) {
            BIPUSH -> Op(op, u1().toByte().toInt())
            SIPUSH -> Op(op, u2().toShort().toInt())
            LDC, ILOAD, ISTORE, ALOAD, ASTORE, NEWARRAY -> Op(op, u1())
            LDC_W, INVOKESTATIC, INVOKESPECIAL, INVOKEVIRTUAL, NEW, INSTANCEOF, CHECKCAST,
            GETSTATIC, PUTSTATIC, GETFIELD, PUTFIELD -> Op(op, u2())
            INVOKEINTERFACE -> {
                val index = u2()
                val count = u1()
                require(count > 0 && u1() == 0) { "Invalid invokeinterface operands" }
                Op(op, index, count)
            }
            IINC -> Op(op, u1(), u1().toByte().toInt())
            GOTO_W -> Op(op, pc + s4())
            TABLESWITCH, LOOKUPSWITCH -> {
                while (cursor % 4 != 0) require(u1() == 0)
                val default = pc + s4()
                val cases = mutableMapOf<Int, Int>()
                if (op == TABLESWITCH) {
                    val low = s4()
                    val high = s4()
                    require(high.toLong() - low in 0 until ((bytes.size - cursor) / 4).toLong())
                    for (key in low..high) cases[key] = pc + s4()
                } else {
                    val count = s4()
                    require(count in 0..(bytes.size - cursor) / 8)
                    var previous = Long.MIN_VALUE
                    repeat(count) {
                        val key = s4()
                        require(key > previous)
                        previous = key.toLong()
                        cases[key] = pc + s4()
                    }
                }
                Op(op, default, cases = cases)
            }
            else -> if (op.shortBranch) Op(op, pc + u2().toShort()) else Op(op)
        }
    }
}
