package dev.birchvm.hardware;

/** GPIO operations supplied by the target platform. */
public final class Gpio {
    private Gpio() {}

    /** Select output mode and drive a logical low (0) or high (1). */
    public static native void write(int pin, int level);
}
