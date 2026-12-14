import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Label;

import static org.objectweb.asm.Opcodes.*;

/** Translate supported JVM value operations into checked BVM1 intrinsics. */
final class ValueLowering extends MethodVisitor {
    ValueLowering(MethodVisitor out) { super(ASM9, out); }

    private void value(String name, String desc) {
        mv.visitMethodInsn(INVOKESTATIC, "dev/birchvm/runtime/Values", name, desc, false);
    }

    @Override public void visitVarInsn(int op, int slot) {
        mv.visitVarInsn(op == ALOAD ? ILOAD : op == ASTORE ? ISTORE : op, slot);
    }

    @Override public void visitIntInsn(int op, int arg) {
        if (op == NEWARRAY && arg == T_INT) value("ints", "(I)I");
        else if (op == NEWARRAY && arg == T_BYTE) value("bytes", "(I)I");
        else mv.visitIntInsn(op, arg);
    }

    @Override public void visitInsn(int op) {
        switch (op) {
            case ACONST_NULL -> mv.visitInsn(ICONST_0);
            case ARETURN -> mv.visitInsn(IRETURN);
            case ARRAYLENGTH -> value("size", "(I)I");
            case IALOAD -> value("getInt", "(II)I");
            case BALOAD -> value("getByte", "(II)I");
            case IASTORE -> value("putInt", "(III)V");
            case BASTORE -> value("putByte", "(III)V");
            default -> mv.visitInsn(op);
        }
    }

    @Override public void visitJumpInsn(int op, Label target) {
        mv.visitJumpInsn(switch (op) {
            case IFNULL -> IFEQ;
            case IFNONNULL -> IFNE;
            case IF_ACMPEQ -> IF_ICMPEQ;
            case IF_ACMPNE -> IF_ICMPNE;
            default -> op;
        }, target);
    }

    @Override public void visitLdcInsn(Object literal) {
        if (literal instanceof String text) {
            value("builder", "()I");
            for (int i = 0; i < text.length(); ++i) {
                mv.visitIntInsn(SIPUSH, (short)text.charAt(i));
                value("appendChar", "(II)I");
            }
            value("finish", "(I)I");
        } else if (literal instanceof Integer n) {
            mv.visitIntInsn(SIPUSH, n >> 16);
            for (int shift : new int[]{8, 0}) {
                mv.visitIntInsn(SIPUSH, 256);
                mv.visitInsn(IMUL);
                mv.visitIntInsn(SIPUSH, (n >>> shift) & 255);
                mv.visitInsn(IADD);
            }
        } else throw new IllegalArgumentException("Unsupported BVM1 literal");
    }

    @Override public void visitTypeInsn(int op, String type) {
        if (op == NEW && type.equals("java/lang/StringBuilder")) value("builder", "()I");
        else mv.visitTypeInsn(op, type);
    }

    @Override public void visitMethodInsn(int op, String owner, String name, String desc, boolean itf) {
        String method = owner + "." + name + desc;
        switch (method) {
            case "dev/birchvm/hardware/Heap.collect()V" -> value("collect", "()V");
            case "dev/birchvm/hardware/Heap.collections()I" -> value("collections", "()I");
            case "dev/birchvm/hardware/Heap.objects()I" -> value("objects", "()I");
            case "dev/birchvm/hardware/Heap.freeCells()I" -> value("freeCells", "()I");
            case "java/lang/StringBuilder.<init>()V" -> mv.visitInsn(POP);
            case "java/lang/StringBuilder.append(I)Ljava/lang/StringBuilder;" -> value("appendInt", "(II)I");
            case "java/lang/StringBuilder.append(Z)Ljava/lang/StringBuilder;" -> value("appendBool", "(II)I");
            case "java/lang/StringBuilder.append(C)Ljava/lang/StringBuilder;" -> value("appendChar", "(II)I");
            case "java/lang/StringBuilder.append(Ljava/lang/String;)Ljava/lang/StringBuilder;" ->
                value("appendString", "(II)I");
            case "java/lang/StringBuilder.toString()Ljava/lang/String;" -> value("finish", "(I)I");
            case "java/lang/String.length()I" -> value("length", "(I)I");
            case "java/lang/String.charAt(I)C" -> value("charAt", "(II)I");
            case "java/lang/String.valueOf(I)Ljava/lang/String;",
                 "java/lang/String.valueOf(C)Ljava/lang/String;",
                 "java/lang/String.valueOf(Z)Ljava/lang/String;" -> {
                value("builder", "()I");
                mv.visitInsn(SWAP);
                value(switch (desc.charAt(1)) {
                    case 'C' -> "appendChar";
                    case 'Z' -> "appendBool";
                    default -> "appendInt";
                }, "(II)I");
                value("finish", "(I)I");
            }
            case "java/lang/String.equals(Ljava/lang/Object;)Z",
                 "kotlin/jvm/internal/Intrinsics.areEqual(Ljava/lang/Object;Ljava/lang/Object;)Z" ->
                value("equal", "(II)I");
            case "kotlin/jvm/internal/Intrinsics.checkNotNullParameter(Ljava/lang/Object;Ljava/lang/String;)V" -> {
                // BVM1 has no nullable values. Both arguments have already been evaluated.
                mv.visitInsn(POP);
                mv.visitInsn(POP);
            }
            default -> mv.visitMethodInsn(op, owner, name, desc, itf);
        }
    }
}
