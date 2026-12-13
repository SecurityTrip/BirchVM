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
static uint32_t crc32(const uint8_t *p, unsigned n) {
    uint32_t c = ~0u;
    while (n--) {
        c ^= *p++;
        for (int i = 0; i < 8; ++i) c = (c >> 1) ^ ((c & 1) ? 0xedb88320u : 0);
    }
    return ~c;
}
static unsigned u16(const uint8_t *p) { return ((unsigned)p[0] << 8) | p[1]; }
static int run(void) {
    unsigned end = sizeof(image) - 4;
    if (sizeof(image) < 17 || sizeof(image) > 1040 || u16(image) != 0x4256 ||
        u16(image + 2) != 0x4d31 || u16(image + 4) != 0x0101 ||
        image[6] > 16 || image[7] > 16 || image[11] || image[10] > 7 ||
        u16(image + 8) != end - 12 ||
        crc32(image, end) != ((uint32_t)u16(image + end) << 16 | u16(image + end + 2))) return 0;
    const uint8_t *code = image + 12;
    int len = (int)end - 12;
    int32_t stack[16], locals[16];
    int sp = 0, pc = 0;
    unsigned init = 0, remaining_ms = 10000;
    for (unsigned budget = 100000; budget; --budget) {
        if (pc < 0 || pc >= len) return 0;
        int start = pc, op = code[pc++];
        if (op == 0) continue;
        if (op == 0xb1) return 1;
        if ((op >= 2 && op <= 8) || op == 0x10 || op == 0x11 || (op >= 0x1a && op <= 0x1d)) {
            if (sp >= image[7]) return 0;
            if (op <= 8) stack[sp++] = op - 3;
            else if (op == 0x10) {
                if (pc >= len) return 0;
                stack[sp++] = (int8_t)code[pc++];
            } else if (op == 0x11) {
                if (pc + 2 > len) return 0;
                stack[sp++] = (int16_t)u16(code + pc);
                pc += 2;
            } else {
                int i = op - 0x1a;
                if (!(init & (1u << i))) return 0;
                stack[sp++] = locals[i];
            }
        } else if (op >= 0x3b && op <= 0x3e) {
            int i = op - 0x3b;
            if (i >= image[6] || !sp) return 0;
            locals[i] = stack[--sp];
            init |= 1u << i;
        } else if (op == 0x84) {
            if (pc + 2 > len) return 0;
            unsigned i = code[pc++];
            if (i >= image[6] || !(init & (1u << i))) return 0;
            locals[i] = (uint32_t)locals[i] + (int8_t)code[pc++];
        } else if (op == 0x60 || op == 0x64 || op == 0x68) {
            if (sp < 2) return 0;
            uint32_t b = stack[--sp], a = stack[sp - 1];
            stack[sp - 1] = op == 0x60 ? a + b : op == 0x64 ? a - b : a * b;
        } else if (op >= 0x99 && op <= 0xa7) {
            if (pc + 2 > len) return 0;
            int destination = start + (int16_t)u16(code + pc);
            pc += 2;
            if (op == 0xa7) { pc = destination; continue; }
            if (sp < (op >= 0x9f ? 2 : 1)) return 0;
            int32_t b = op >= 0x9f ? stack[--sp] : 0;
            int32_t a = stack[--sp];
            int cond = op >= 0x9f ? op - 0x9f : op - 0x99;
            if (cond == 0 ? a == b : cond == 1 ? a != b : cond == 2 ? a < b :
                cond == 3 ? a >= b : cond == 4 ? a > b : a <= b) pc = destination;
        } else if (op == 0xb8) {
            if (pc + 2 > len || !sp) return 0;
            unsigned id = u16(code + pc);
            pc += 2;
            int32_t v = stack[--sp];
            if (id < 1 || id > 3 || !(image[10] & (1u << (id - 1)))) return 0;
            if (id == 1) {
                if (!sp || !gpio(stack[--sp], v)) return 0;
            } else if (id == 2) {
                if (v < 0 || v > 1000 || (unsigned)v > remaining_ms) return 0;
                remaining_ms -= v;
                REG(0x914) = 0x73;
                ets_delay_us(v * 1000u);
            } else {
                if ((unsigned)v > 255) return 0;
                put(v);
            }
        } else return 0;
    }
    return 0;
}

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
