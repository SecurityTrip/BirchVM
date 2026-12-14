import org.objectweb.asm.*;
import org.objectweb.asm.tree.*;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import static org.objectweb.asm.Opcodes.*;

/**
 * Specialize the SDK's Kotlin LCD driver into BVM1 guest methods.
 * No application code is executed on the build host. The Rust linker still
 * validates every instruction, local, branch and native call.
 */
public final class LcdLinker {
    private static final String LCD = "dev/birchvm/hardware/Lcd";
    private static final List<String> FIELDS = List.of("address", "light", "control", "width", "height");
    private static final int FIELD_BASE = 16 - FIELDS.size();
    private final ClassNode driver;
    private final MethodVisitor out;
    private final boolean shared;

    private LcdLinker(ClassNode driver, MethodVisitor out, boolean shared) {
        this.driver = driver;
        this.out = out;
        this.shared = shared;
    }

    private static ClassNode read(byte[] bytes) {
        var node = new ClassNode();
        new ClassReader(bytes).accept(node, ClassReader.SKIP_DEBUG | ClassReader.SKIP_FRAMES);
        return node;
    }

    private static MethodNode method(ClassNode owner, String name, String desc) {
        return owner.methods.stream().filter(m -> m.name.equals(name) && m.desc.equals(desc)
            && (m.access & ACC_STATIC) != 0).findFirst().orElseThrow(() ->
            new IllegalArgumentException("Expected static method " + name + desc));
    }

    private static boolean lcdCall(AbstractInsnNode op) {
        return op instanceof MethodInsnNode call && call.owner.equals(LCD) && call.getOpcode() == INVOKESTATIC;
    }

    public static void main(String[] args) throws Exception {
        String entry = args[0];
        var methods = new GuestMethods(Path.of(args[3])).collect(entry);
        Path target = Path.of(args[2]);
        Files.createDirectories(target.getParent());
        boolean shared = false;
        for (var m : methods) {
            for (var op : m.instructions) {
                if (!lcdCall(op)) continue;
                var call = (MethodInsnNode)op;
                if (m != methods.getFirst() || (stringPrint(call) && !(op.getPrevious() instanceof LdcInsnNode))) {
                    shared = true;
                }
            }
        }
        var writer = new ClassWriter(ClassWriter.COMPUTE_FRAMES);
        writer.visit(V1_8, ACC_PUBLIC | ACC_SUPER, entry, null, "java/lang/Object", null);
        var driver = read(Files.readAllBytes(Path.of(args[1])));
        for (var m : methods) {
            boolean specialize = false;
            for (var op : m.instructions) specialize |= lcdCall(op);
            var out = new ValueLowering(writer.visitMethod(m.access, m.name, m.desc, null, null));
            if (!specialize) {
                m.accept(out);
                continue;
            }
            out.visitCode();
            if (!shared) {
                for (int i = FIELD_BASE; i < 16; ++i) {
                    out.visitInsn(ICONST_0);
                    out.visitVarInsn(ISTORE, i);
                }
            }
            new LcdLinker(driver, out, shared).emit(m, 0, true);
            out.visitMaxs(0, 0);
            out.visitEnd();
        }
        writer.visitEnd();
        Files.write(target, writer.toByteArray());
    }

    private static boolean stringPrint(MethodInsnNode call) {
        return call.name.equals("print") && call.desc.equals("(Ljava/lang/String;)V");
    }

    private void printValue(int base) {
        Label loop = new Label(), done = new Label();
        out.visitVarInsn(ISTORE, base);
        out.visitInsn(ICONST_0);
        out.visitVarInsn(ISTORE, base + 1);
        out.visitLabel(loop);
        out.visitVarInsn(ILOAD, base + 1);
        out.visitVarInsn(ILOAD, base);
        out.visitMethodInsn(INVOKEVIRTUAL, "java/lang/String", "length", "()I", false);
        out.visitJumpInsn(IF_ICMPGE, done);
        out.visitVarInsn(ILOAD, base);
        out.visitVarInsn(ILOAD, base + 1);
        out.visitMethodInsn(INVOKEVIRTUAL, "java/lang/String", "charAt", "(I)C", false);
        emit(method(driver, "write", "(I)V"), base + 2, false);
        out.visitIincInsn(base + 1, 1);
        out.visitJumpInsn(GOTO, loop);
        out.visitLabel(done);
    }

    // One temporary index and one copy of the Kotlin write routine per literal.
    private void print(String text, int base) {
        if (text.isEmpty()) return;
        if (text.length() > 80 || !text.chars().allMatch(c -> c >= 32 && c <= 126))
            throw new IllegalArgumentException("Lcd.print expects up to 80 printable ASCII characters");
        Label loop = new Label(), send = new Label();
        out.visitInsn(ICONST_0);
        out.visitVarInsn(ISTORE, base);
        out.visitLabel(loop);
        for (int i = 0; i < text.length() - 1; ++i) {
            Label next = new Label();
            out.visitVarInsn(ILOAD, base);
            out.visitIntInsn(BIPUSH, i);
            out.visitJumpInsn(IF_ICMPNE, next);
            out.visitIntInsn(BIPUSH, text.charAt(i));
            out.visitJumpInsn(GOTO, send);
            out.visitLabel(next);
        }
        out.visitIntInsn(BIPUSH, text.charAt(text.length() - 1));
        out.visitLabel(send);
        emit(method(driver, "write", "(I)V"), base + 1, false);
        out.visitIincInsn(base, 1);
        out.visitVarInsn(ILOAD, base);
        out.visitIntInsn(BIPUSH, text.length());
        out.visitJumpInsn(IF_ICMPLT, loop);
    }

    private void emit(MethodNode m, int base, boolean entry) {
        int next = base + m.maxLocals;
        if (next > (shared ? 16 : FIELD_BASE) || !m.tryCatchBlocks.isEmpty())
            throw new IllegalArgumentException("LCD local budget exceeded or exception handler in " + m.name);
        if (!entry) {
            Type[] args = Type.getArgumentTypes(m.desc);
            for (int i = args.length - 1; i >= 0; --i) {
                if (args[i].getSort() != Type.INT && args[i].getSort() != Type.BOOLEAN)
                    throw new IllegalArgumentException("Unsupported LCD driver argument in " + m.name);
                out.visitVarInsn(ISTORE, base + i);
            }
        }
        Map<LabelNode, LabelNode> labels = new HashMap<>();
        for (var op : m.instructions) if (op instanceof LabelNode l) labels.put(l, new LabelNode());
        Label end = new Label();
        for (var op = m.instructions.getFirst(); op != null; op = op.getNext()) {
            if (op instanceof LdcInsnNode literal && literal.cst instanceof String text
                    && lcdCall(op.getNext()) && stringPrint((MethodInsnNode)op.getNext())) {
                print(text, next);
                op = op.getNext();
            } else if (lcdCall(op)) {
                var call = (MethodInsnNode)op;
                if (stringPrint(call))
                    printValue(next);
                else emit(method(driver, call.name, call.desc), next, false);
            } else if (!entry && op instanceof FieldInsnNode field && field.owner.equals(LCD)) {
                int slot = FIELDS.indexOf(field.name);
                if (slot < 0 || !field.desc.equals("I") ||
                    (field.getOpcode() != GETSTATIC && field.getOpcode() != PUTSTATIC))
                    throw new IllegalArgumentException("Unsupported LCD field " + field.name);
                if (shared) field.accept(out);
                else out.visitVarInsn(field.getOpcode() == GETSTATIC ? ILOAD : ISTORE, FIELD_BASE + slot);
            } else if (op instanceof VarInsnNode v) {
                out.visitVarInsn(v.getOpcode(), base + v.var);
            } else if (op instanceof IincInsnNode inc) {
                out.visitIincInsn(base + inc.var, inc.incr);
            } else if (!entry && op.getOpcode() == RETURN) {
                if (op.getNext() != null) out.visitJumpInsn(GOTO, end);
            } else {
                op.clone(labels).accept(out);
            }
        }
        if (!entry) out.visitLabel(end);
    }
}
