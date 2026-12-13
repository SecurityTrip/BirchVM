package ru.securitytrip.vm

/** Compact built-in throwable values. Verification failures never enter guest catch blocks. */
internal class GuestFault(val exception: Slot.Fault) : RuntimeException(exception.name) {
    constructor(name: String) : this(Slot.Fault("java/lang/$name"))
}

internal val faults = setOf("NullPointerException", "ArithmeticException", "IllegalArgumentException",
    "ArrayIndexOutOfBoundsException", "NegativeArraySizeException", "ClassCastException",
    "OutOfMemoryError", "StackOverflowError").map { "java/lang/$it" }.toSet()

internal fun Slot.Fault.matches(target: String): Boolean {
    if (name == target || target == OBJECT || target == "java/lang/Throwable") return true
    if (name.endsWith("Error")) return target == "java/lang/Error" || target == "java/lang/VirtualMachineError"
    return target == "java/lang/Exception" || target == "java/lang/RuntimeException" ||
        (name == "java/lang/ArrayIndexOutOfBoundsException" && target == "java/lang/IndexOutOfBoundsException")
}

internal fun handle(frames: ArrayDeque<JvmStackFrame>, fault: Slot.Fault): Boolean {
    for (frame in frames.asReversed()) {
        val method = checkNotNull(frame.method)
        for (handler in method.code.exceptionTable) {
            if (frame.activePc !in handler.startPc until handler.endPc) continue
            if (handler.catchType != 0 && !fault.matches(checkNotNull(method.owner).file.constantPool.getClassName(handler.catchType))) continue
            while (frames.last() !== frame) frames.removeLast()
            frame.pc = handler.handlerPc
            frame.clearOperands()
            frame.pushSlot(fault)
            return true
        }
        if (method.label.endsWith(".<clinit>()V")) break
    }
    return false
}
