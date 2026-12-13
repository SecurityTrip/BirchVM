package ru.securitytrip.vm

class StackFrame(
    val returnAddress: Int
) {
    val stack = ArrayDeque<Int>()
    val locals = IntArray(256)
}