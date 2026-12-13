public class Memory {
    Memory next;
    int value;
    static Memory retained;

    Memory(int v) { value = v; }

    static int churn(int n) {
        for (int i = 0; i < n; i++) {
            Memory a = new Memory(i);
            Memory b = new Memory(i);
            a.next = b;
            b.next = a;
        }
        return 2;
    }

    public static int stress(int n) {
        retained = new Memory(3);
        retained.next = new Memory(5);
        Memory local = new Memory(7);
        int[] array = new int[] {11};
        int total = new Memory(13).add(churn(n));
        System.gc();
        return retained.next.value + local.value + array[0] + total;
    }

    int add(int n) { return value + n; }

    public static int live(int n) {
        Memory list = null;
        for (int i = 0; i < n; i++) {
            Memory node = new Memory(i);
            node.next = list;
            list = node;
        }
        System.gc();
        int sum = 0;
        while (list != null) {
            sum += list.value;
            list = list.next;
        }
        return sum;
    }
}
