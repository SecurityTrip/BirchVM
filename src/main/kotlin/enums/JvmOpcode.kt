package ru.securitytrip.enums

enum class JvmOpcode(val code: Int) {

    NOP(0x00),

    ICONST_M1(0x02),
    ICONST_0(0x03),
    ICONST_1(0x04),
    ICONST_2(0x05),
    ICONST_3(0x06),
    ICONST_4(0x07),
    ICONST_5(0x08),

    BIPUSH(0x10),
    SIPUSH(0x11),

    ILOAD(0x15),
    ILOAD_0(0x1A),
    ILOAD_1(0x1B),
    ILOAD_2(0x1C),
    ILOAD_3(0x1D),

    ISTORE(0x36),
    ISTORE_0(0x3B),
    ISTORE_1(0x3C),
    ISTORE_2(0x3D),
    ISTORE_3(0x3E),

    POP(0x57),
    DUP(0x59),
    SWAP(0x5F),

    IADD(0x60),
    ISUB(0x64),
    IMUL(0x68),
    IDIV(0x6C),
    IREM(0x70),
    INEG(0x74),

    IRETURN(0xAC),
    RETURN(0xB1);

    companion object {

        private val opcodes = entries.associateBy {
            it.code
        }

        fun fromCode(code: Int): JvmOpcode {
            return opcodes[code]
                ?: error(
                    "Unsupported opcode: 0x${code.toString(16)}"
                )
        }
    }
}