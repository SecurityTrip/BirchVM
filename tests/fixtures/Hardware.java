import dev.birchvm.hardware.*;

public class Hardware {
    public static void main() {
        Pwm.write(2, 128);
        Uart.write(65);
        I2c.scan();
        I2c.write(60, 42);
        Wifi.connect();
        Udp.send(7);
    }

    public static void invalid() { Pwm.write(2, 256); }
    public static void offline() { Udp.send(1); }
    public static void station() {
        if (Wifi.join() == 1) {
            for (int i = 0; i < 4; ++i) Uart.write(Wifi.ipOctet(i));
        }
    }

    public static void invalidIndex() {
        if (Wifi.join() == 1) Uart.write(Wifi.ipOctet(4));
    }

    public static void panel() {
        Uart.write(Panel.read(Panel.EVENT));
        Uart.write(Panel.read(Panel.BRIGHTNESS));
        if (Wifi.join() == 1) {
            Uart.write(Panel.read(0));
            Uart.write(Panel.read(31));
        }
    }

    public static void invalidPanel() {
        if (Wifi.join() == 1) Uart.write(Panel.read(32));
    }
}
