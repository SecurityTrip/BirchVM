package ru.securitytrip.data

import ru.securitytrip.enums.Opcode

data class Instruction(
    val opcode: Opcode,
    val operand: Int = 0,
    val argumentCount: Int = 0
)
