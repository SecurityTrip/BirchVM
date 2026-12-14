import org.objectweb.asm.ClassReader;
import org.objectweb.asm.Type;
import org.objectweb.asm.tree.*;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import static org.objectweb.asm.Opcodes.*;

/** Collect reachable Kotlin functions and final class methods without loading or running guest classes. */
final class GuestMethods {
    private record Symbol(String owner, String name, String desc) {}
    private final Map<String, ClassNode> classes = new HashMap<>();
    private final Map<Symbol, Integer> ids = new HashMap<>();
    private final List<MethodNode> methods = new ArrayList<>();
    private final Path root;

    GuestMethods(Path root) {
        this.root = root.toAbsolutePath().normalize();
    }

    private ClassNode owner(String name) throws IOException {
        if (classes.containsKey(name)) return classes.get(name);
        Path file = root.resolve(name + ".class").normalize();
        if (!file.startsWith(root) || !Files.isRegularFile(file))
            throw new IllegalArgumentException("Expected a compiled Kotlin helper: " + name);
        var node = new ClassNode();
        new ClassReader(Files.readAllBytes(file)).accept(node,
            ClassReader.SKIP_DEBUG | ClassReader.SKIP_FRAMES);
        if (!name.equals(node.name) || !"java/lang/Object".equals(node.superName)
                || node.methods.stream().anyMatch(m -> m.name.equals("<clinit>")))
            throw new IllegalArgumentException("Unsupported class or static initializer: " + name);
        classes.put(name, node);
        return node;
    }

    private record Layout(int id, List<FieldNode> fields) {}
    private final Map<String, Layout> layouts = new HashMap<>();

    private Layout layout(String name) throws IOException {
        if (layouts.containsKey(name)) return layouts.get(name);
        var node = owner(name);
        var fields = node.fields.stream().filter(f -> (f.access & ACC_STATIC) == 0).toList();
        if ((node.access & ACC_FINAL) == 0 || fields.size() > 16 || layouts.size() == 127)
            throw new IllegalArgumentException("Expected a final class with at most 16 fields: " + name);
        for (var field : fields) validate(Type.getType(field.desc));
        var result = new Layout(layouts.size() + 1, fields);
        layouts.put(name, result);
        return result;
    }

    private void validate(Type type) throws IOException {
        switch (type.getDescriptor()) {
            case "I", "Z", "C", "B", "[I", "[B", "Ljava/lang/String;" -> {}
            default -> {
                if (type.getSort() != Type.OBJECT || (owner(type.getInternalName()).access & ACC_FINAL) == 0)
                    throw new IllegalArgumentException("Unsupported guest type: " + type);
            }
        }
    }

    private static String slots(String desc, boolean instance) {
        return "(" + "I".repeat(Type.getArgumentTypes(desc).length + (instance ? 1 : 0))
            + (Type.getReturnType(desc).equals(Type.VOID_TYPE) ? ")V" : ")I");
    }

    private static MethodInsnNode intrinsic(String name, String desc) {
        return new MethodInsnNode(INVOKESTATIC, "dev/birchvm/runtime/Values", name, desc, false);
    }

    private int include(Symbol symbol, boolean instance) throws IOException {
        Integer known = ids.get(symbol);
        if (known != null) return known;
        if (methods.size() == 32) throw new IllegalArgumentException("BVM1 method limit (32)");
        for (Type type : Type.getArgumentTypes(symbol.desc)) validate(type);
        var result = Type.getReturnType(symbol.desc);
        if (!result.equals(Type.VOID_TYPE)) validate(result);
        var method = owner(symbol.owner).methods.stream()
            .filter(m -> m.name.equals(symbol.name) && m.desc.equals(symbol.desc)
                && ((m.access & ACC_STATIC) == 0) == instance)
            .findFirst().orElseThrow(() -> new IllegalArgumentException("Missing method " + symbol));
        if (instance) layout(symbol.owner);
        int id = methods.size();
        ids.put(symbol, id);
        methods.add(method);
        return id;
    }

    private void field(InsnList code, FieldInsnNode field) throws IOException {
        var cls = layout(field.owner);
        for (int i = 0; i < cls.fields.size(); ++i) {
            var f = cls.fields.get(i);
            if (!f.name.equals(field.name) || !f.desc.equals(field.desc)) continue;
            boolean ref = f.desc.startsWith("L") || f.desc.startsWith("[");
            boolean read = field.getOpcode() == GETFIELD;
            code.insertBefore(field, new IntInsnNode(SIPUSH, (cls.id << 5) | i));
            code.set(field, intrinsic((read ? "get" : "put") + (ref ? "Ref" : "Field"),
                read ? "(II)I" : "(III)V"));
            return;
        }
        throw new IllegalArgumentException("Missing field " + field.owner + "." + field.name);
    }

    private void lower(InsnList code) throws IOException {
        for (var op : code.toArray()) {
            if (op instanceof TypeInsnNode type && op.getOpcode() == NEW
                    && !type.desc.equals("java/lang/StringBuilder")) {
                var cls = layout(type.desc);
                code.insertBefore(op, new IntInsnNode(SIPUSH, (cls.id << 5) | cls.fields.size()));
                code.set(op, intrinsic("instance", "(I)I"));
            } else if (op instanceof FieldInsnNode f && (op.getOpcode() == GETFIELD || op.getOpcode() == PUTFIELD)) {
                field(code, f);
            } else if (op instanceof MethodInsnNode call) {
                if (call.owner.equals("java/lang/Object") && call.name.equals("<init>") && call.desc.equals("()V")) {
                    code.set(op, new InsnNode(POP));
                    continue;
                }
                if (call.owner.startsWith("dev/birchvm/hardware/") ||
                    call.owner.equals("kotlin/jvm/internal/Intrinsics") ||
                    call.owner.equals("java/lang/StringBuilder") || call.owner.equals("java/lang/String")) continue;
                boolean instance = call.getOpcode() != INVOKESTATIC;
                int id = include(new Symbol(call.owner, call.name, call.desc), instance);
                code.set(op, new MethodInsnNode(INVOKESTATIC, entry, name(id), slots(call.desc, instance), false));
            }
        }
    }

    private String entry;

    List<MethodNode> collect(String entry) throws IOException {
        this.entry = entry;
        include(new Symbol(entry, "main", "()V"), false);
        for (int i = 0; i < methods.size(); ++i) lower(methods.get(i).instructions);
        // Keep local 0 as the receiver. Resolve all overloads before changing descriptors.
        for (var item : ids.entrySet()) {
            var method = methods.get(item.getValue());
            boolean instance = (method.access & ACC_STATIC) == 0;
            if (instance) {
                var check = new InsnList();
                check.add(new VarInsnNode(ILOAD, 0));
                check.add(new IntInsnNode(SIPUSH, layout(item.getKey().owner).id));
                check.add(intrinsic("check", "(II)V"));
                method.instructions.insert(check);
            }
            method.access |= ACC_STATIC;
            method.name = name(item.getValue());
            method.desc = slots(method.desc, instance);
        }
        return methods;
    }

    private static String name(int id) { return id == 0 ? "main" : "guest$" + id; }
}
