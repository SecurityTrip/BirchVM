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
}
