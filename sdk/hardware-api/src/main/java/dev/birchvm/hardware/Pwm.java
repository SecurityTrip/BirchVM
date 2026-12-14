package dev.birchvm.hardware;

public final class Pwm {
    private Pwm() {}
    public static native void write(int pin, int duty);
}
