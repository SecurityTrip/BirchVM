package ru.securitytrip.vm

import ru.securitytrip.classfile.code.CodeAttribute
import ru.securitytrip.enums.JvmOpcode

class BytecodeInterpreter {

    fun execute(
        codeAttribute: CodeAttribute,
        arguments: IntArray = intArrayOf()
    ): Int? {

        val frame = JvmStackFrame(codeAttribute)

        require(arguments.size <= frame.locals.size)

        arguments.copyInto(frame.locals)

        while (frame.pc < codeAttribute.code.size) {

            val opcode = JvmOpcode.fromCode(
                frame.readU1()
            )

            when (opcode) {

                JvmOpcode.NOP -> Unit

                JvmOpcode.ICONST_M1 -> frame.push(-1)
                JvmOpcode.ICONST_0 -> frame.push(0)
                JvmOpcode.ICONST_1 -> frame.push(1)
                JvmOpcode.ICONST_2 -> frame.push(2)
                JvmOpcode.ICONST_3 -> frame.push(3)
                JvmOpcode.ICONST_4 -> frame.push(4)
                JvmOpcode.ICONST_5 -> frame.push(5)

                JvmOpcode.BIPUSH -> {
                    frame.push(frame.readS1())
                }

                JvmOpcode.SIPUSH -> {
                    frame.push(frame.readS2())
                }

                JvmOpcode.ILOAD -> {
                    val index = frame.readU1()
                    frame.push(frame.locals[index])
                }

                JvmOpcode.ILOAD_0 -> frame.push(frame.locals[0])
                JvmOpcode.ILOAD_1 -> frame.push(frame.locals[1])
                JvmOpcode.ILOAD_2 -> frame.push(frame.locals[2])
                JvmOpcode.ILOAD_3 -> frame.push(frame.locals[3])

                JvmOpcode.ISTORE -> {
                    val index = frame.readU1()
                    frame.locals[index] = frame.pop()
                }

                JvmOpcode.ISTORE_0 -> frame.locals[0] = frame.pop()
                JvmOpcode.ISTORE_1 -> frame.locals[1] = frame.pop()
                JvmOpcode.ISTORE_2 -> frame.locals[2] = frame.pop()
                JvmOpcode.ISTORE_3 -> frame.locals[3] = frame.pop()

                JvmOpcode.POP -> {
                    frame.pop()
                }

                JvmOpcode.DUP -> {
                    frame.push(frame.peek())
                }

                JvmOpcode.SWAP -> {
                    val b = frame.pop()
                    val a = frame.pop()

                    frame.push(b)
                    frame.push(a)
                }

                JvmOpcode.IADD -> {
                    val b = frame.pop()
                    val a = frame.pop()

                    frame.push(a + b)
                }

                JvmOpcode.ISUB -> {
                    val b = frame.pop()
                    val a = frame.pop()

                    frame.push(a - b)
                }

                JvmOpcode.IMUL -> {
                    val b = frame.pop()
                    val a = frame.pop()

                    frame.push(a * b)
                }

                JvmOpcode.IDIV -> {
                    val b = frame.pop()
                    val a = frame.pop()

                    frame.push(a / b)
                }

                JvmOpcode.IREM -> {
                    val b = frame.pop()
                    val a = frame.pop()

                    frame.push(a % b)
                }

                JvmOpcode.INEG -> {
                    frame.push(-frame.pop())
                }

                JvmOpcode.IRETURN -> {
                    return frame.pop()
                }

                JvmOpcode.RETURN -> {
                    return null
                }
            }
        }

        error("Method finished without return instruction")
    }
}