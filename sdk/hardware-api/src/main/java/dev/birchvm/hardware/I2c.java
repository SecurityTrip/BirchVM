package dev.birchvm.hardware;

public final class I2c {
    private I2c() {}
    public static native void write(int address, int value);
}
