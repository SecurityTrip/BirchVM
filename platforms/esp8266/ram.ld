/* ESP8266 ROM download mode. All read-only bytes must live in data RAM. */
ENTRY(_start)
MEMORY {
    iram (rx) : ORIGIN = 0x40100000, LENGTH = 32K
    dram (rw) : ORIGIN = 0x3ffe9000, LENGTH = 48K
}
SECTIONS {
    .text : ALIGN(4) {
        *(.literal .literal.* .text .text.*)
        . = ALIGN(4);
    } > iram
    .data : ALIGN(4) {
        *(.rodata .rodata.* .data .data.*)
        . = ALIGN(4);
    } > dram
    .bss (NOLOAD) : { *(.bss .bss.* COMMON) } > dram
    ASSERT(SIZEOF(.bss) == 0, "RAM probe must initialize all state explicitly")
}
PROVIDE(ets_delay_us = 0x40002ecc);
/* ESP8266 SDK eagle.rom.addr.v6.ld, signed division for idiv and irem. */
PROVIDE(__divsi3 = 0x4000dc88);
PROVIDE(__udivsi3 = 0x4000e21c);
PROVIDE(__umodsi3 = 0x4000e268);
