package dev.birchvm.hardware;

/** Platform clock. */
public final class Time {
    private Time() {}

    /** Suspend the current application for a non-negative number of milliseconds. */
    public static native void sleep(int milliseconds);
}
