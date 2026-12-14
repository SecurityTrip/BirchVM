/* Shared bounded interpreter. The host verifies the image before compilation. */
static uint32_t bvm_crc32(const uint8_t *p, unsigned n) {
    uint32_t c = ~0u;
    while (n--) {
        c ^= *p++;
        for (int i = 0; i < 8; ++i) c = (c >> 1) ^ ((c & 1) ? 0xedb88320u : 0);
    }
    return ~c;
}
static unsigned bvm_be16(const uint8_t *p) { return ((unsigned)p[0] << 8) | p[1]; }
static int execute_image(const uint8_t *image, unsigned size) {
    if (size < 17 || size > 4112) return 0;
    unsigned end = size - 4;
    unsigned imports = image[10] | ((unsigned)image[11] << 8);
    if (bvm_be16(image) != 0x4256 ||
        bvm_be16(image + 2) != 0x4d31 || bvm_be16(image + 4) != 0x0101 ||
        image[6] > 16 || image[7] > 16 || (imports & ~IMPORT_MASK) ||
        bvm_be16(image + 8) != end - 12 ||
        bvm_crc32(image, end) != ((uint32_t)bvm_be16(image + end) << 16 | bvm_be16(image + end + 2))) return 0;
    const uint8_t *code = image + 12;
    int len = (int)end - 12;
    int32_t stack[16], locals[16];
    int sp = 0, pc = 0;
    unsigned init = 0, remaining_ms = 10000;
    for (unsigned budget = 100000; budget; --budget) {
        if ((budget & 255) == 0) service_vm();
        if (pc < 0 || pc >= len) return 0;
        int start = pc, op = code[pc++];
        if (op == 0) continue;
        if (op == 0xb1) return 1;
        if (op == 0x15 || op == 0x36) {
            if (pc >= len) return 0;
            unsigned i = code[pc++];
            if (i >= image[6]) return 0;
            if (op == 0x15) {
                if (sp >= image[7] || !(init & (1u << i))) return 0;
                stack[sp++] = locals[i];
            } else {
                if (!sp) return 0;
                locals[i] = stack[--sp];
                init |= 1u << i;
            }
        } else if ((op >= 2 && op <= 8) || op == 0x10 || op == 0x11 || (op >= 0x1a && op <= 0x1d)) {
            if (sp >= image[7]) return 0;
            if (op <= 8) stack[sp++] = op - 3;
            else if (op == 0x10) {
                if (pc >= len) return 0;
                stack[sp++] = (int8_t)code[pc++];
            } else if (op == 0x11) {
                if (pc + 2 > len) return 0;
                stack[sp++] = (int16_t)bvm_be16(code + pc);
                pc += 2;
            } else {
                unsigned i = (unsigned)op - 0x1a;
                if (i >= image[6] || !(init & (1u << i))) return 0;
                stack[sp++] = locals[i];
            }
        } else if (op >= 0x3b && op <= 0x3e) {
            unsigned i = (unsigned)op - 0x3b;
            if (i >= image[6] || !sp) return 0;
            locals[i] = stack[--sp];
            init |= 1u << i;
        } else if (op == 0x84) {
            if (pc + 2 > len) return 0;
            unsigned i = code[pc++];
            if (i >= image[6] || !(init & (1u << i))) return 0;
            locals[i] = (uint32_t)locals[i] + (int8_t)code[pc++];
        } else if (op == 0x6c || op == 0x7e) {
            if (sp < 2) return 0;
            int32_t b = stack[--sp], a = stack[sp - 1];
            if (op == 0x7e) stack[sp - 1] = a & b;
            else if (!b) return 0;
            else stack[sp - 1] = a == INT32_MIN && b == -1 ? a : a / b;
        } else if (op == 0x60 || op == 0x64 || op == 0x68) {
            if (sp < 2) return 0;
            uint32_t b = stack[--sp], a = stack[sp - 1];
            stack[sp - 1] = op == 0x60 ? a + b : op == 0x64 ? a - b : a * b;
        } else if (op >= 0x99 && op <= 0xa7) {
            if (pc + 2 > len) return 0;
            int destination = start + (int16_t)bvm_be16(code + pc);
            pc += 2;
            if (op == 0xa7) { pc = destination; continue; }
            if (sp < (op >= 0x9f ? 2 : 1)) return 0;
            int32_t b = op >= 0x9f ? stack[--sp] : 0;
            int32_t a = stack[--sp];
            int cond = op >= 0x9f ? op - 0x9f : op - 0x99;
            if (cond == 0 ? a == b : cond == 1 ? a != b : cond == 2 ? a < b :
                cond == 3 ? a >= b : cond == 4 ? a > b : a <= b) pc = destination;
        } else if (op == 0xb8) {
            if (pc + 2 > len) return 0;
            unsigned id = bvm_be16(code + pc);
            pc += 2;
            if (id < 1 || id > 11 || !(imports & (1u << (id - 1)))) return 0;
#ifdef BIRCH_PANEL
            if (id == 11) {
                if (!sp) return 0;
                int value = panel_read(stack[sp-1]);
                if (value < 0) return 0;
                stack[sp-1] = value;
                continue;
            }
#endif
#ifdef BIRCH_SERIAL_WIFI
            if (id == 9) {
                if (sp >= image[7]) return 0;
                stack[sp++] = join_network();
                continue;
            }
            if (id == 10) {
                if (!sp || (unsigned)stack[sp-1] > 3 || !has_ip) return 0;
                stack[sp-1] = station_ip[stack[sp-1]];
                continue;
            }
#endif
            int args = (id == 1 || id == 4 || id == 5) ? 2 : (id == 6 || id == 8 ? 0 : 1);
            if (sp < args) return 0;
            sp -= args;
            int32_t first = args ? stack[sp] : 0;
            int32_t second = args == 2 ? stack[sp + 1] : 0;
            if (id == 2) {
                if (first < 0 || (unsigned)first > remaining_ms) return 0;
                remaining_ms -= first;
            }
            if (!native_call(id, first, second)) return 0;
        } else return 0;
    }
    return 0;
}
#ifndef BIRCH_OTA
static int run(void) { return execute_image(image, sizeof image); }
#endif
