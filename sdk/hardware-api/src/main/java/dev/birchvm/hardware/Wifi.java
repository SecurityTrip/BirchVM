package dev.birchvm.hardware;

public final class Wifi {
    private Wifi() {}
    public static native void connect();

    /** Join using USB-provisioned settings. Returns 1 with an IPv4 lease, otherwise 0. */
    public static native int join();

    /** Read one octet of the address returned by the latest successful join. */
    public static native int ipOctet(int index);
}
