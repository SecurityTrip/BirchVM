/* Experimental LX106 RAM-only interpreter for the verified BVM1 integer profile.
 * The ROM loads this ELF's data and code without an SDK or flash filesystem. */
#include <stdint.h>
#include "application.h"

#define REG(offset) (*(volatile uint32_t *)(0x60000000u + (offset)))
#define PIN (1u << 2)
extern void ets_delay_us(uint32_t);
static void put(uint8_t byte) {
    while (((REG(0x1c) >> 16) & 255) >= 120) {}
    REG(0) = byte;
}
static void log_line(const char *s) {
    while (*s) put(*s++);
    put('\r');
    put('\n');
}
static int gpio(int pin, int level) {
    if (pin != 2 || (level != 0 && level != 1)) return 0;
    REG(0x838) &= ~0x130u;
    if (level) REG(0x304) = PIN;
    else REG(0x308) = PIN;
    REG(0x310) = PIN;
    ets_delay_us(100);
    int readback = (REG(0x318) & PIN) != 0;
    log_line(readback ? "GPIO2=1" : "GPIO2=0");
    return readback == level;
}
#define IMPORT_MASK 7
static void service_vm(void) { REG(0x914) = 0x73; }
static int native_call(unsigned id, int first, int second) {
    if (id == 1) return gpio(first, second);
    if (id == 2) {
        // Keep servicing the watchdog throughout a long guest sleep.
        while (first > 0) {
            int chunk = first > 250 ? 250 : first;
            service_vm();
            ets_delay_us(chunk * 1000u);
            first -= chunk;
        }
        return 1;
    }
    if (id != 3 || (unsigned)first > 255) return 0;
    put(first);
    return 1;
}
#include "bvm1.h"

void __attribute__((noreturn)) _start(void) {
    ets_delay_us(300000);
    log_line("BIRCHVM BVM1");
    log_line(run() ? "BIRCHVM OK" : "BIRCHVM ERROR");
    // Remain in RAM until the host resets the board.
    for (;;) {
        REG(0x914) = 0x73;
        ets_delay_us(100000);
    }
}
