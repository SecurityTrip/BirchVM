package dev.birchvm.hardware;

/** Primitive bindings used by the dev.birchvm.io Kotlin devices. */
public final class Board {
    private Board() {}
    public static native int input(int pin, int pullUp);
    public static native void frequency(int hz);
    public static native int analog();
    public static native int available();
    public static native int receive();
    public static native int readI2c(int address, int register);
    public static native void writeRegister(int address, int register, int value);
    public static native void beginSpi(int hz, int mode);
    public static native int exchange(int value);
    public static native void endSpi();
    public static native int setting(int slot, int fallback);
    public static native void save(int slot, int value);
    public static native void remove(int slot);
}
