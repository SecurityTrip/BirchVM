package dev.birchvm.hardware;

public final class I2c {
    private I2c() {}
    /** Probe 7-bit addresses without data bytes and report acknowledgements on UART. */
    public static native void scan();
    public static native void write(int address, int value);
}
