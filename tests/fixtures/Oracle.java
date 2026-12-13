// Runs only on the host JDK. Each line is a portable expected-result vector.
public class Oracle {
    public static void main(String[] args) throws java.io.IOException {
        try (java.io.PrintStream out = new java.io.PrintStream(args[0], "UTF-8")) {
            write(out);
        }
    }

    private static void write(java.io.PrintStream out) {
        out.println("ObjectDemo inheritedField ()I " + ObjectDemo.inheritedField());
        out.println("ObjectDemo cycle ()I " + ObjectDemo.cycle());
        out.println("ObjectDemo calculate (I)I " + ObjectDemo.calculate(10) + " 10");
        out.println("Faults explicit ()I " + Faults.explicit());
        out.println("Faults nullThrow ()I " + Faults.nullThrow());
        int[] values = {Integer.MIN_VALUE, -50000, -1, 0, 1, 5, 100000, Integer.MAX_VALUE};
        for (int n : new int[]{0, 1, 2, 10, 100, 1024, 4094})
            out.println("ArraySum calculate (I)I " + ArraySum.calculate(n) + " " + n);
        for (int a : values) {
            out.println("Faults guarded (I)I " + Faults.guarded(a) + " " + a);
            out.println("Faults index (I)I " + Faults.index(a) + " " + a);
            out.println("ObjectDemo defaults (I)I " + ObjectDemo.defaults(a) + " " + a);
            out.println("ObjectDemo evaluate (I)I " + ObjectDemo.evaluate(a) + " " + a);
            out.println("ObjectDemo graph (I)I " + ObjectDemo.graph(a) + " " + a);
            out.println("ArraySum alias (I)I " + ArraySum.alias(a) + " " + a);
            out.println("ArraySum narrow (I)I " + ArraySum.narrow(a) + " " + a);
            out.println("Profile dense (I)I " + Profile.dense(a) + " " + a);
            out.println("Profile sparse (I)I " + Profile.sparse(a) + " " + a);
            out.println("Profile nested (I)I " + Profile.nested(a) + " " + a);
            for (int b : values) {
                String pair = " " + a + " " + b;
                out.println("Profile compare (II)I " + Profile.compare(a,b) + pair);
                out.println("Profile bits (II)I " + Profile.bits(a,b) + pair);
                out.println("Conditions max (II)I " + Conditions.max(a,b) + pair);
            }
        }
        for (int i = 0; i <= 50; i++) {
            out.println("Factorial calculate (I)I " + Factorial.calculate(i) + " " + i);
            out.println("RecursiveFactorial calculate (I)I " + RecursiveFactorial.calculate(i) + " " + i);
            out.println("Fibonacci calculate (I)I " + Fibonacci.calculate(i) + " " + i);
        }
        for (int i = 0; i <= 2; i++)
            out.println("Wide calculate (I)I " + Wide.calculate(i) + " " + i);
        out.println("ObjectDemo once ()I " + ObjectDemo.once());
    }
}
