public class ArraySum {
    public static int calculate(int n) {
        int[] values = new int[n];
        for (int i = 0; i < n; i++) {
            values[i] = i + 1;
        }
        int sum = 0;
        for (int value : values) {
            sum += value;
        }
        return sum;
    }

    private static int[] update(int[] a, int n) {
        if (a == null) return null;
        a[0] += n;
        return a;
    }

    public static int alias(int n) {
        int[] a = new int[1];
        int[] b = new int[1];
        int[] c = update(a, n);
        if (c != a || a == b || update(null, n) != null) return -1;
        return a[0] + b[0];
    }

    public static int narrow(int n) {
        byte[] b = {(byte)n};
        char[] c = {(char)n};
        short[] s = {(short)n};
        boolean[] z = {n < 0};
        return b[0] + c[0] + s[0] + (z[0] ? 1 : 0);
    }

    public static int read(int i) { int[] a = new int[1]; return a[i]; }
    public static int write(int i) {
        int[] a = new int[1];
        a[i] = 9;
        return a[0];
    }
    public static int missing() {
        int[] a = null;
        return a.length;
    }
    public static int empty(int n) {
        int sum = 0;
        for (int i = 0; i < n; i++) sum += new int[0].length;
        return sum;
    }
    public static int unsupported(int n) { return new Object[n].length; }
}
