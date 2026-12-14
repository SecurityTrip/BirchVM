import org.objectweb.asm.ClassReader;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import static org.objectweb.asm.Opcodes.*;

/** Collect reachable Kotlin static methods without loading or running guest classes. */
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

    private int include(Symbol symbol) throws IOException {
        Integer known = ids.get(symbol);
        if (known != null) return known;
        if (methods.size() == 32) throw new IllegalArgumentException("BVM1 method limit (32)");
        if (symbol.name.startsWith("<") || !slots(symbol.desc).matches("\\(I*\\)[IV]"))
            throw new IllegalArgumentException("Unsupported embedded signature: " + symbol);
        var method = owner(symbol.owner).methods.stream()
            .filter(m -> m.name.equals(symbol.name) && m.desc.equals(symbol.desc)
                && (m.access & ACC_STATIC) != 0)
            .findFirst().orElseThrow(() -> new IllegalArgumentException("Missing static method " + symbol));
        int id = methods.size();
        ids.put(symbol, id);
        methods.add(method);
        return id;
    }

    List<MethodNode> collect(String entry) throws IOException {
        include(new Symbol(entry, "main", "()V"));
        // Resolve by original JVM signature before lowering Boolean to an integer slot.
        for (int i = 0; i < methods.size(); ++i) {
            for (var op : methods.get(i).instructions) {
                if (!(op instanceof MethodInsnNode call) || call.getOpcode() != INVOKESTATIC
                        || call.owner.startsWith("dev/birchvm/hardware/")
                        || call.owner.equals("kotlin/jvm/internal/Intrinsics")
                        || call.owner.equals("java/lang/String")) continue;
                int id = include(new Symbol(call.owner, call.name, call.desc));
                call.owner = entry;
                call.name = name(id);
                call.desc = slots(call.desc);
                call.itf = false;
            }
        }
        for (int i = 0; i < methods.size(); ++i) {
            var method = methods.get(i);
            method.name = name(i);
            method.desc = slots(method.desc);
        }
        return methods;
    }

    private static String name(int id) { return id == 0 ? "main" : "guest$" + id; }

    private static String slots(String desc) {
        return desc.replace("Ljava/lang/String;", "I").replace("[B", "I").replace("[I", "I")
            .replace('Z', 'I').replace('C', 'I').replace('B', 'I');
    }
}
