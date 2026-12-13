public class Profile {
    public static int compare(int a, int b) {
        int mask = 0;
        if (a == b) mask += 1;
        if (a != b) mask += 2;
        if (a < b) mask += 4;
        if (a >= b) mask += 8;
        if (a > b) mask += 16;
        if (a <= b) mask += 32;
        if (a == 0) mask += 64;
        if (a != 0) mask += 1;
        if (a < 0) mask += 2;
        if (a >= 0) mask += 4;
        if (a > 0) mask += 8;
        if (a <= 0) mask += 16;
        return mask;
    }

    public static int dense(int n) {
        switch (n) {
            case -1: return 5;
            case 0: return 6;
            case 1: return 7;
            default: return 8;
        }
    }

    public static int sparse(int n) {
        switch (n) {
            case -50000: return 1;
            case 100000: return 2;
            default: return 3;
        }
    }

    public static void noop(int n) {}
    private static int sub(int a, int b) { return a - b; }
    public static int nested(int n) { noop(n); return n + sub(30, sub(n, 2)); }
    public static int div(int a, int b) { return a / b; }
    public static int spin() { while (true) {} }
    public static int unsupported(int a) { return Math.abs(a); }
    public static int array(int n) { return new int[n].length; }
    public static int bits(int a, int b) {
        return ((a >>> b) ^ (a >> b) | (a << b)) + (byte)a + (char)b + (short)a + (a & b);
    }
}
