# Hardware evidence

## ESP-12E, 2026-12-14

The ROM identified ESP8266 on the user's ESP-12E board. Windows x86-64
used USB-SERIAL CH340 with driver 3.7.2022.1 and esptool 5.7.0. Versions
4.0.2026.2 and 3.9.2024.9 failed during serial configuration on this adapter.
The exact carrier revision was not recorded.

JavaBlink and BlinkKt produced identical 52-byte BVM1 applications. The
Kotlin image ran on the [experimental RAM port](../platforms/esp8266/README.md).
The ROM loaded 1192 bytes at 0x40100000 and 108 bytes at 0x3ffe9000.
Execution began at 0x40100098. The board reported the following UART transcript.
The operator also confirmed visible LED blinking. The host then reset the board.
The probe did not program Flash.

```text
BIRCHVM BVM1
GPIO2=0
GPIO2=1
GPIO2=0
GPIO2=1
GPIO2=0
GPIO2=1
GPIO2=0
GPIO2=1
BIRCHVM OK
```

| File | SHA-256 |
| --- | --- |
| Blink.bvm | 56ae05556627d6fb9d7420b55b358c058892a19008c9c4700ecb8a0e060689df |
| probe-0x00000.bin | 615b47c37f5cf9576503a099fcb684778dc598655f31900fc7fadd8ad00f6840 |

This confirms the BVM1 C port and application on one board. Timing accuracy,
power-on persistence, other boards and the Rust object runtime on hardware
remain unverified.

## Other targets

The Rust library cross-compiles for thumbv6m-none-eabi. Physical hardware
execution on Cortex-M0+, ESP32-S3, RP2040, RP2350 and STM32 is unverified.
The ESP32-S3 release gate remains open. See the [porting checklist](PORTING_GUIDE.md).
