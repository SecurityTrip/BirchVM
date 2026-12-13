# Porting checklist

Start with the no_std command in [testing](TESTING.md). Supply startup,
linker script, panic handling and a read-only class byte slice from the board
crate. Keep register access outside birchvm-core. Size the slot arena, stack,
validation scratch and class index using the [memory model](MEMORY_MODEL.md).

Before claiming support, record the board revision and toolchain, link a
firmware image, measure stack high-water usage and flash, verify integer
results over UART, then test GPIO timing with physical equipment. The
[embedded runtime](EMBEDDED_RUNTIME.md) still lacks the required board layer.
