package dev.birchvm.hardware;

/** Values exposed to the Kotlin handler of the ESP8266 control panel. */
public final class Panel {
    private Panel() {}
    public static final int EVENT = -1;
    public static final int BRIGHTNESS = -2;
    public static final int START = 0;
    public static final int LED = 1;
    public static final int LCD = 2;

    /** Read EVENT, BRIGHTNESS (0..100), or one of 32 padded LCD characters. */
    public static native int read(int index);
}
