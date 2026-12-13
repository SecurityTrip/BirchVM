# Hardware support

Cross-compilation verified.
Physical hardware execution not verified.

The tested bare-metal target is thumbv6m-none-eabi for the Rust library only.
This checks compilation for Cortex-M0+, including the CPU family used by
RP2040. It does not link firmware or test clocks, GPIO, UART or flash.
ESP32-S3 is the intended first board. No ESP32 variant is supported yet.
See the [porting checklist](PORTING_GUIDE.md).
