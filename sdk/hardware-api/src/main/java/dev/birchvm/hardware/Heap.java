package dev.birchvm.hardware;

/** Embedded heap counters for the current main invocation. */
public final class Heap {
    private Heap() {}
    public static native void collect();
    public static native int collections();
    /** Allocated objects, including unreachable ones until the next collection. */
    public static native int objects();
    public static native int freeCells();
}
