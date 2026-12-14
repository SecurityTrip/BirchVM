/* Shared bounded interpreter. The host verifies the image before compilation. */
#include "values.h"
static uint32_t bvm_crc32(const uint8_t *p, unsigned n) {
    uint32_t c = ~0u;
    while (n--) {
        c ^= *p++;
        for (int i = 0; i < 8; ++i) c = (c >> 1) ^ ((c & 1) ? 0xedb88320u : 0);
    }
    return ~c;
}
static unsigned bvm_be16(const uint8_t *p) { return ((unsigned)p[0] << 8) | p[1]; }
static int execute_guest(const uint8_t *image, unsigned size) {
    if (size < 17 || size > 4112) return 0;
    unsigned end = size - 4;
    unsigned imports = image[10] | ((unsigned)image[11] << 8);
    if (bvm_be16(image) != 0x4256 || bvm_be16(image + 2) != 0x4d31 ||
        image[4] != 1 || (imports & ~IMPORT_MASK) ||
        bvm_be16(image + 8) != end - 12 ||
        bvm_crc32(image, end) != ((uint32_t)bvm_be16(image + end) << 16 | bvm_be16(image + end + 2))) return 0;

    struct Method {
        const uint8_t *code;
        int length;
        uint8_t locals, stack, args, result;
    } methods[32];
    unsigned count = image[6];
    if (image[5] == 1) {
        if (image[6] > 16 || image[7] > 16) return 0;
        methods[0].code = image + 12;
        methods[0].length = (int)end - 12;
        methods[0].locals = image[6];
        methods[0].stack = image[7];
        methods[0].args = methods[0].result = 0;
    } else {
        unsigned base = 12 + count * 6, from = 0;
        if ((image[5] < 2 || image[5] > 4) || image[7] || !count || count > 32 || base >= end) return 0;
        for (unsigned i = 0; i < count; ++i) {
            const uint8_t *row = image + 12 + i * 6;
            unsigned to = bvm_be16(row);
            if (to <= from || to > end - base || row[2] > 16 || row[3] > 16 ||
                row[4] > row[2] || row[5] > 1 || (!i && (row[4] || row[5]))) return 0;
            methods[i].code = image + base + from;
            methods[i].length = (int)(to - from);
            methods[i].locals = row[2];
            methods[i].stack = row[3];
            methods[i].args = row[4];
            methods[i].result = row[5];
            from = to;
        }
        if (from != end - base) return 0;
    }

    struct Frame {
        int32_t stack[16], locals[16];
        int pc, sp;
        unsigned init;
        uint8_t stack_refs[16], local_refs[16];
        const struct Method *method;
    };
    // Flash callbacks run synchronously. Keep guest frames off the SDK stack.
#ifdef ARDUINO
    static
#endif
    struct Frame frames[16];
#ifdef ARDUINO
    static
#endif
    struct ValueArena arena;
    arena.count = arena.used = arena.collections = arena.occupied = 0;
    unsigned depth = 0, remaining_ms = 10000;
    int32_t lcd[5] = {0, 0, 0, 0, 0};
    frames[0].method = methods;
    frames[0].pc = frames[0].sp = frames[0].init = 0;
    for (unsigned budget = 100000; budget; --budget) {
        if ((budget & 255) == 0) service_vm();
        struct Frame *f = &frames[depth];
        const struct Method *m = f->method;
        const uint8_t *code = m->code;
        int len = m->length;
        int32_t *stack = f->stack, *locals = f->locals;
        if (f->pc < 0 || f->pc >= len) return 0;
        int start = f->pc, op = code[f->pc++];
        if (op == 0) continue;
        if (image[5] >= 3 && (op == 0x59 || op == 0x5c)) {
            int n = op == 0x59 ? 1 : 2;
            if (f->sp < n || f->sp + n > m->stack) return 0;
            for (int j = 0; j < n; ++j) {
                stack[f->sp+j] = stack[f->sp-n+j];
                f->stack_refs[f->sp+j] = f->stack_refs[f->sp-n+j];
            }
            f->sp += n;
            continue;
        }
        if (image[5] >= 3 && op == 0x5f) {
            if (f->sp < 2) return 0;
            int32_t top = stack[f->sp-1];
            stack[f->sp-1] = stack[f->sp-2];
            stack[f->sp-2] = top;
            uint8_t tag = f->stack_refs[f->sp-1];
            f->stack_refs[f->sp-1] = f->stack_refs[f->sp-2];
            f->stack_refs[f->sp-2] = tag;
            continue;
        }
        if (image[5] >= 3 && (op == 0x91 || op == 0x92)) {
            if (!f->sp) return 0;
            int32_t top = stack[f->sp-1];
            stack[f->sp-1] = op == 0x91 ? (int8_t)top : (uint16_t)top;
            continue;
        }
        if (op == 0xb1 || op == 0xac) {
            if (m->result != (op == 0xac) || f->sp != m->result) return 0;
            if (!depth) return 1;
            struct Frame *caller = &frames[--depth];
            if (m->result) {
                if (caller->sp >= caller->method->stack) return 0;
                caller->stack_refs[caller->sp] = f->stack_refs[0];
                caller->stack[caller->sp++] = stack[0];
            }
            continue;
        }
        if (op == 0x57 || op == 0x74) {
            if (!f->sp) return 0;
            if (op == 0x57) --f->sp;
            else stack[f->sp-1] = 0u - (uint32_t)stack[f->sp-1];
            continue;
        }
        if (op == 0x15 || op == 0x36) {
            if (f->pc >= len) return 0;
            unsigned i = code[f->pc++];
            if (i >= m->locals) return 0;
            if (op == 0x15) {
                if (f->sp >= m->stack || !(f->init & (1u << i))) return 0;
                f->stack_refs[f->sp] = f->local_refs[i];
                stack[f->sp++] = locals[i];
            } else {
                if (!f->sp) return 0;
                locals[i] = stack[--f->sp];
                f->local_refs[i] = f->stack_refs[f->sp];
                f->init |= 1u << i;
            }
        } else if ((op >= 2 && op <= 8) || op == 0x10 || op == 0x11 || (op >= 0x1a && op <= 0x1d)) {
            if (f->sp >= m->stack) return 0;
            f->stack_refs[f->sp] = 0;
            if (op <= 8) stack[f->sp++] = op - 3;
            else if (op == 0x10) {
                if (f->pc >= len) return 0;
                stack[f->sp++] = (int8_t)code[f->pc++];
            } else if (op == 0x11) {
                if (f->pc + 2 > len) return 0;
                stack[f->sp++] = (int16_t)bvm_be16(code + f->pc);
                f->pc += 2;
            } else {
                unsigned i = (unsigned)op - 0x1a;
                if (i >= m->locals || !(f->init & (1u << i))) return 0;
                f->stack_refs[f->sp] = f->local_refs[i];
                stack[f->sp++] = locals[i];
            }
        } else if (op >= 0x3b && op <= 0x3e) {
            unsigned i = (unsigned)op - 0x3b;
            if (i >= m->locals || !f->sp) return 0;
            locals[i] = stack[--f->sp];
            f->local_refs[i] = f->stack_refs[f->sp];
            f->init |= 1u << i;
        } else if (op == 0x84) {
            if (f->pc + 2 > len) return 0;
            unsigned i = code[f->pc++];
            if (i >= m->locals || !(f->init & (1u << i))) return 0;
            locals[i] = (uint32_t)locals[i] + (int8_t)code[f->pc++];
        } else if (op == 0x6c || op == 0x70 || op == 0x7e) {
            if (f->sp < 2) return 0;
            int32_t b = stack[--f->sp], a = stack[f->sp - 1];
            f->stack_refs[f->sp-1] = 0;
            if (op == 0x7e) stack[f->sp - 1] = a & b;
            else if (!b) return 0;
            else if (op == 0x70) stack[f->sp - 1] = b == -1 ? 0 : a % b;
            else stack[f->sp - 1] = a == INT32_MIN && b == -1 ? a : a / b;
        } else if (op == 0x60 || op == 0x64 || op == 0x68) {
            if (f->sp < 2) return 0;
            uint32_t b = stack[--f->sp], a = stack[f->sp - 1];
            f->stack_refs[f->sp-1] = 0;
            stack[f->sp - 1] = op == 0x60 ? a + b : op == 0x64 ? a - b : a * b;
        } else if (op >= 0x99 && op <= 0xa7) {
            if (f->pc + 2 > len) return 0;
            int destination = start + (int16_t)bvm_be16(code + f->pc);
            f->pc += 2;
            if (op == 0xa7) { f->pc = destination; continue; }
            if (f->sp < (op >= 0x9f ? 2 : 1)) return 0;
            int32_t b = op >= 0x9f ? stack[--f->sp] : 0;
            int32_t a = stack[--f->sp];
            int cond = op >= 0x9f ? op - 0x9f : op - 0x99;
            if (cond == 0 ? a == b : cond == 1 ? a != b : cond == 2 ? a < b :
                cond == 3 ? a >= b : cond == 4 ? a > b : a <= b) f->pc = destination;
        } else if (op == 0xb2 || op == 0xb3) {
            if (image[5] < 2 || f->pc + 2 > len) return 0;
            unsigned field = bvm_be16(code + f->pc);
            f->pc += 2;
            if (field >= 5) return 0;
            if (op == 0xb2) {
                if (f->sp >= m->stack) return 0;
                f->stack_refs[f->sp] = 0;
                stack[f->sp++] = lcd[field];
            } else {
                if (!f->sp) return 0;
                lcd[field] = stack[--f->sp];
            }
        } else if (op == 0xb8) {
            if (f->pc + 2 > len) return 0;
            unsigned id = bvm_be16(code + f->pc);
            f->pc += 2;
            if (id >= 0x8000) {
                unsigned index = id - 0x8000;
                if (image[5] < 2 || index >= count || depth == 15) return 0;
                const struct Method *target = &methods[index];
                if (f->sp < target->args || f->sp - target->args + target->result > m->stack) return 0;
                f->sp -= target->args;
                struct Frame *child = &frames[++depth];
                child->method = target;
                child->pc = child->sp = 0;
                child->init = (1u << target->args) - 1;
                for (unsigned i = 0; i < target->args; ++i) {
                    child->locals[i] = stack[f->sp + i];
                    child->local_refs[i] = f->stack_refs[f->sp + i];
                }
                continue;
            }
            if (image[5] >= 3 && id >= 0x4000) {
                unsigned action = id - 0x4000;
                if (action >= sizeof value_argc || (image[5] == 3 && action >= 16) ||
                    f->sp < value_argc[action]) return 0;
                if (needs_gc(&arena, action, stack + f->sp - value_argc[action])) {
                    uint32_t roots = 0;
                    for (unsigned i = 0; i <= depth; ++i) {
                        struct Frame *root = &frames[i];
                        for (int j = 0; j < root->sp; ++j)
                            if (root->stack_refs[j]) roots |= handle_bit(root->stack[j]);
                        for (int j = 0; j < root->method->locals; ++j)
                            if ((root->init & (1u << j)) && root->local_refs[j])
                                roots |= handle_bit(root->locals[j]);
                    }
                    value_collect(&arena, roots);
                }
                if (!value_call(&arena, action, stack, f->stack_refs, &f->sp, m->stack)) return 0;
                continue;
            }
#ifdef BIRCH_BOARD
            if (id >= 0x3000 && id < 0x4000) {
                if (!(imports & 0x800u) ||
                    !board_call(id - 0x3000, stack, f->stack_refs, &f->sp, m->stack)) return 0;
                continue;
            }
#endif
            if (id < 1 || id > 11 || !(imports & (1u << (id - 1)))) return 0;
#ifdef BIRCH_PANEL
            if (id == 11) {
                if (!f->sp) return 0;
                int value = panel_read(stack[f->sp-1]);
                if (value < 0) return 0;
                stack[f->sp-1] = value;
                continue;
            }
#endif
#ifdef BIRCH_SERIAL_WIFI
            if (id == 9) {
                if (f->sp >= m->stack) return 0;
                f->stack_refs[f->sp] = 0;
                stack[f->sp++] = join_network();
                continue;
            }
            if (id == 10) {
                if (!f->sp || (unsigned)stack[f->sp-1] > 3 || !has_ip) return 0;
                stack[f->sp-1] = station_ip[stack[f->sp-1]];
                continue;
            }
#endif
            int args = (id == 1 || id == 4 || id == 5) ? 2 : (id == 6 || id == 8 ? 0 : 1);
            if (f->sp < args) return 0;
            f->sp -= args;
            int32_t first = args ? stack[f->sp] : 0;
            int32_t second = args == 2 ? stack[f->sp + 1] : 0;
            if (id == 2) {
                if (first < 0 || (unsigned)first > remaining_ms) return 0;
                remaining_ms -= first;
            }
            if (!native_call(id, first, second)) return 0;
        } else return 0;
    }
    return 0;
}
static int execute_image(const uint8_t *image, unsigned size) {
    int ok = execute_guest(image, size);
#ifdef BIRCH_BOARD
    if (spi_active) {
        finish_spi();
        return 0;
    }
#endif
    return ok;
}
#ifndef BIRCH_OTA
static int run(void) { return execute_image(image, sizeof image); }
#endif
