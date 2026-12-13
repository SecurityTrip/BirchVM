# Embedded runtime boundary

The current library accepts a borrowed class and a bounded step count.
It has no scheduler, allocator, clock, interrupt integration or firmware
loader. A future board layer must supply storage and error reporting and
define how to recover from budget exhaustion. A step budget alone cannot
guarantee watchdog deadlines. See [native calls](NATIVE_INTERFACE.md) and
[application packaging](APPLICATION_IMAGE.md).
