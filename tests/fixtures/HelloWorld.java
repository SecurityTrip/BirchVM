public class HelloWorld {
    static void greet(String message) {
        System.out.println(message);
        System.out.println(message.length());
    }

    public static void main() {
        greet("Hello, BirchVM!");
        System.out.println(-42);
        System.out.println();
    }

    public static void main(String[] args) {
        main();
    }
}
