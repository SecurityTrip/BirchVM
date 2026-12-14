package dev.birchvm.hardware;

public final class Pwm {
    private Pwm() {}

    /** Set high duty from 0 to 255. GPIO2 on the ESP-12E LED is active low. */
    public static native void write(int pin, int duty);
}
