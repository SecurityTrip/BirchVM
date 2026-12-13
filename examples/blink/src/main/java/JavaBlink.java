import dev.birchvm.hardware.Gpio;
import dev.birchvm.hardware.Time;

public class JavaBlink {
    public static void main() {
        for (int count = 0; count < 4; count++) {
            Gpio.write(2, 0);
            Time.sleep(250);
            Gpio.write(2, 1);
            Time.sleep(250);
        }
    }
}
