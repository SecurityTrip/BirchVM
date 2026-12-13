# Host boundary

The BVM1 linker recognizes these static methods in dev/birchvm/hardware.

| ID | Owner and signature | Operation |
| --- | --- | --- |
| 1 | Gpio.write(II)V | Configure pin and write 0 or 1 |
| 2 | Time.sleep(I)V | Advance time in milliseconds |
| 3 | Uart.write(I)V | Send one byte |

The no_std Image executor calls an implementation of the Platform trait.
The desktop simulator logs events and advances a virtual clock. A callback
failure aborts execution. No references cross this boundary.

The full class interpreter handles System.gc() and Object construction
internally. It has no general JNI bridge. The image profile runs independently
of the full object engine.
