public class Factorial {

    public static int calculate(int n) {
        int result = 1;

        while (n > 0) {
            result *= n;
            n--;
        }

        return result;
    }
}
