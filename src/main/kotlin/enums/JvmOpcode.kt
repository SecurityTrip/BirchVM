package ru.securitytrip.enums

enum class JvmOpcode(val code: Int) {

    GETSTATIC(0xB2), PUTSTATIC(0xB3), GETFIELD(0xB4), PUTFIELD(0xB5),
    INVOKEVIRTUAL(0xB6), INVOKESPECIAL(0xB7), INVOKEINTERFACE(0xB9),
    NEW(0xBB), CHECKCAST(0xC0), INSTANCEOF(0xC1), DUP_X1(0x5A),
    ATHROW(0xBF), NOP(0x00), ACONST_NULL(0x01),
    ALOAD(0x19), ALOAD_0(0x2A), ALOAD_1(0x2B), ALOAD_2(0x2C), ALOAD_3(0x2D),
    IALOAD(0x2E), BALOAD(0x33), CALOAD(0x34), SALOAD(0x35),
    ASTORE(0x3A), ASTORE_0(0x4B), ASTORE_1(0x4C), ASTORE_2(0x4D), ASTORE_3(0x4E),
    IASTORE(0x4F), BASTORE(0x54), CASTORE(0x55), SASTORE(0x56),
    DUP2(0x5C), IF_ACMPEQ(0xA5), IF_ACMPNE(0xA6), ARETURN(0xB0),
    NEWARRAY(0xBC), ARRAYLENGTH(0xBE), IFNULL(0xC6), IFNONNULL(0xC7),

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

    LDC(0x12), LDC_W(0x13),
    ISHL(0x78), ISHR(0x7A), IUSHR(0x7C),
    IAND(0x7E), IOR(0x80), IXOR(0x82),
    IINC(0x84),
    I2B(0x91), I2C(0x92), I2S(0x93),
    IFEQ(0x99), IFNE(0x9A), IFLT(0x9B), IFGE(0x9C), IFGT(0x9D), IFLE(0x9E),
    IF_ICMPEQ(0x9F), IF_ICMPNE(0xA0), IF_ICMPLT(0xA1),
    IF_ICMPGE(0xA2), IF_ICMPGT(0xA3), IF_ICMPLE(0xA4),
    GOTO(0xA7), TABLESWITCH(0xAA), LOOKUPSWITCH(0xAB),
    INVOKESTATIC(0xB8), GOTO_W(0xC8),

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