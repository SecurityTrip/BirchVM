package dev.birchvm.hardware;

/** Byte-oriented serial output. */
public final class Uart {
    private Uart() {}
    public static native void write(int value);
}
