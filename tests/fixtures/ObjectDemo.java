interface Operation {
    int apply(int x);
}

interface NamedOperation extends Operation {
    int value();
}

class MathUtils {
    static int square(int x) { return x * x; }
}

abstract class Base implements NamedOperation {
    static int seed = MathUtils.square(3);
    int number;
    Base(int n) { number = n; }
    public int value() { return number; }
    public abstract int apply(int x);
}

class Plus extends Base {
    static int bias = seed + 1;
    int number;
    Plus(int n) { super(n); number = 2; }
    public int value() { return super.value() + number; }
    public int apply(int x) { return x + value() + bias; }
}

class Times extends Base {
    Times(int n) { super(n); }
    public int apply(int x) { return x * number; }
}

class Link {
    Operation operation;
    Link next;
    int[] data;
}

class CycleA { static int a = CycleB.b + 1; }
class CycleB { static int b = CycleA.a + 2; }

class Order {
    static int sequence;
    static int mark(int n) { sequence = sequence * 10 + n; return n; }
}
interface First {
    int FIRST = Order.mark(1);
    default int add(int x) { return x + FIRST; }
}
interface Second extends First {
    int SECOND = Order.mark(2);
    default int add(int x) { return First.super.add(x) + SECOND; }
    static int triple(int n) { return 3 * n; }
}
class DefaultImpl implements Second {
    static int marker = Order.mark(3);
}

public class ObjectDemo {
    public static int inheritedField() { return DefaultImpl.FIRST + 10 * Order.sequence; }
    public static int defaults(int x) {
        DefaultImpl impl = new DefaultImpl();
        First first = impl;
        return Order.sequence + first.add(x) + impl.add(x) + Second.triple(x);
    }

    static int start = MathUtils.square(2);
    static Link root;

    public static int calculate(int n) { return MathUtils.square(n) + 10; }
    public static int cycle() { return CycleA.a * 10 + CycleB.b; }
    private static Operation make(int n) {
        if (n < 0) return new Times(n);
        return new Plus(n);
    }
    private static int dispatch(Operation op, int x) { return op.apply(x); }
    public static int evaluate(int n) {
        Operation op = make(n);
        Base base = (Base)op;
        int value = base.value();
        int tag = op instanceof Plus ? 1 : 2;
        return dispatch(op, 7) + value + tag + start;
    }
    public static int graph(int n) {
        root = new Link();
        if (root.next != null) return -1;
        root.next = new Link();
        root.next.next = root;
        root.next.operation = make(n);
        root.data = new int[] { n };
        return root.next.operation.apply(root.next.next.data[0]);
    }
    public static int once() {
        int initial = Plus.bias;
        Plus.bias = 23;
        return initial * 100 + new Plus(0).apply(0);
    }
    public static int badCast() { return ((Times)make(1)).value(); }
    public static int missing() { return dispatch(null, 0); }
}
