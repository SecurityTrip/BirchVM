public class Faults {
    static int divide(int divisor) { return 12 / divisor; }

    static int rethrow(int divisor) {
        try {
            return divide(divisor);
        } catch (ArithmeticException e) {
            throw e;
        }
    }

    public static int guarded(int divisor) {
        try {
            return 7 + rethrow(divisor);
        } catch (NullPointerException e) {
            return -1;
        } catch (RuntimeException e) {
            return 42;
        }
    }

    public static int index(int i) {
        try {
            int[] a = new int[2];
            a[i] = 15;
            return a[i];
        } catch (IndexOutOfBoundsException e) {
            return -9;
        }
    }

    public static int explicit() {
        try {
            throw new IllegalArgumentException();
        } catch (IllegalArgumentException ex) {
            return 33;
        }
    }

    public static int nullThrow() {
        try {
            throw null;
        } catch (NullPointerException ex) {
            return 77;
        }
    }

    public static int uncaught(int divisor) { return divide(divisor); }
}
