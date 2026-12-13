package ru.securitytrip.vm

import ru.securitytrip.data.Instruction
import ru.securitytrip.enums.Opcode

class VirtualMachine {

    private val frames = ArrayDeque<StackFrame>()

    fun execute(program: List<Instruction>) {
        frames.clear()
        frames.addLast(StackFrame(-1))

        var pc = 0

        while (pc in program.indices) {
            val instruction = program[pc]

            when (instruction.opcode) {
                Opcode.PUSH -> {
                    stack.addLast(instruction.operand)
                }

                Opcode.ADD -> {
                    val b = stack.removeLast()
                    val a = stack.removeLast()
                    stack.addLast(a + b)
                }

                Opcode.SUB -> {
                    val b = stack.removeLast()
                    val a = stack.removeLast()
                    stack.addLast(a - b)
                }

                Opcode.PRINT -> {
                    println(stack.removeLast())
                }

                Opcode.HALT -> return

                Opcode.MUL -> {
                    val b = stack.removeLast()
                    val a = stack.removeLast()
                    stack.addLast(a * b)
                }

                Opcode.DIV -> {
                    val b = stack.removeLast()
                    val a = stack.removeLast()
                    stack.addLast(a / b)
                }

                Opcode.DUP -> {
                    stack.addLast(stack.last())
                }

                Opcode.POP -> {
                    stack.removeLast()
                }

                Opcode.SWAP -> {
                    val b = stack.removeLast()
                    val a = stack.removeLast()
                    stack.addLast(b)
                    stack.addLast(a)
                }

                Opcode.STORE -> {
                    locals[instruction.operand] = stack.removeLast()
                }

                Opcode.LOAD -> {
                    stack.addLast(locals[instruction.operand])
                }

                Opcode.JUMP -> {
                    pc = instruction.operand
                    continue
                }

                Opcode.JZ -> {
                    val value = stack.removeLast()

                    if (value == 0) {
                        pc = instruction.operand
                        continue
                    }
                }

                Opcode.CALL -> {
                    val frame = StackFrame(pc + 1)

                    for (i in instruction.argumentCount - 1 downTo 0) {
                        frame.locals[i] = stack.removeLast()
                    }

                    frames.addLast(frame)

                    pc = instruction.operand
                    continue
                }

                Opcode.RETURN -> {
                    val result = stack.removeLast()
                    val frame = frames.removeLast()

                    stack.addLast(result)

                    pc = frame.returnAddress
                    continue
                }
            }
            pc++
        }
    }

    private val currentFrame: StackFrame
        get() = frames.last()

    private val stack: ArrayDeque<Int>
        get() = currentFrame.stack

    private val locals: IntArray
        get() = currentFrame.locals
}