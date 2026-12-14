/* Profile 3. IDs and operand counts mirror birchvm-core/src/image/values.rs. */
#ifndef BIRCH_VALUES_H
#define BIRCH_VALUES_H
enum ValueKind { V_INT, V_BYTE, V_BUILDER, V_TEXT };
struct ValueObject {
    uint16_t start, length;
    uint8_t kind;
};
struct ValueArena {
    struct ValueObject objects[32];
    int32_t cells[512];
    unsigned count, used;
};

static int value_push(struct ValueArena *arena, unsigned i, uint16_t ch) {
    if (arena->used == 512) return 0;
    struct ValueObject *obj = &arena->objects[i];
    unsigned end = obj->start + obj->length;
    for (unsigned j = arena->used; j > end; --j) arena->cells[j] = arena->cells[j-1];
    for (unsigned j = i + 1; j < arena->count; ++j) ++arena->objects[j].start;
    arena->cells[end] = ch;
    ++obj->length;
    ++arena->used;
    return 1;
}

static int value_call(struct ValueArena *arena, unsigned op, int32_t *stack,
                      int *sp, int capacity) {
    static const uint8_t argc[] = {1,1,1,2,2,3,3,0,2,2,2,2,1,1,2,2};
    if (op >= sizeof argc || *sp < argc[op]) return 0;
    *sp -= argc[op];
    int32_t *args = stack + *sp;
    if (op != 5 && op != 6) {
        if (*sp >= capacity) return 0;
        ++*sp;
    }
    if (op == 0 || op == 1 || op == 7) {
        unsigned n = op == 7 ? 0 : (unsigned)args[0];
        if (arena->count == 32 || n > 512 - arena->used) return 0;
        struct ValueObject *obj = &arena->objects[arena->count++];
        obj->kind = op == 7 ? V_BUILDER : op == 0 ? V_INT : V_BYTE;
        obj->start = arena->used;
        obj->length = n;
        for (unsigned j = 0; j < n; ++j) arena->cells[arena->used++] = 0;
        args[0] = arena->count;
        return 1;
    }
    unsigned i = (unsigned)args[0] - 1u;
    if (i >= arena->count) return 0;
    struct ValueObject *obj = &arena->objects[i];
    int32_t value = argc[op] >= 2 ? args[1] : 0;
    if (op == 2 || op == 13) {
        if (op == 2 ? obj->kind > V_BYTE : obj->kind != V_TEXT) return 0;
        args[0] = obj->length;
        return 1;
    }
    if ((op >= 3 && op <= 6) || op == 14) {
        unsigned kind = op == 14 ? V_TEXT : op == 3 || op == 5 ? V_INT : V_BYTE;
        if (obj->kind != kind || (unsigned)value >= obj->length) return 0;
        int32_t *cell = &arena->cells[obj->start + value];
        if (op == 5) *cell = args[2];
        else if (op == 6) *cell = (int8_t)args[2];
        else args[0] = *cell;
        return 1;
    }
    if (op != 15 && obj->kind != V_BUILDER) return 0;
    if (op == 8) return value_push(arena, i, (uint16_t)value);
    if (op == 9) {
        uint32_t n = value < 0 ? 0u - (uint32_t)value : (uint32_t)value;
        if (value < 0 && !value_push(arena, i, '-')) return 0;
        uint8_t digits[10];
        unsigned count = 0;
        do {
            digits[count++] = '0' + n % 10;
            n /= 10;
        } while (n);
        while (count) if (!value_push(arena, i, digits[--count])) return 0;
        return 1;
    }
    if (op == 10) {
        const char *word = value ? "true" : "false";
        while (*word) if (!value_push(arena, i, *word++)) return 0;
        return 1;
    }
    if (op == 12) {
        obj->kind = V_TEXT;
        return 1;
    }
    unsigned src = (unsigned)value - 1u;
    if (src >= arena->count) return 0;
    const struct ValueObject *other = &arena->objects[src];
    if (op == 11 && other->kind == V_TEXT) {
        // Appending can shift the source if it was created after the builder.
        for (unsigned j = 0; j < other->length; ++j)
            if (!value_push(arena, i, arena->cells[other->start + j])) return 0;
        return 1;
    }
    if (op != 15) return 0;
    args[0] = i == src;
    if (obj->kind == V_TEXT && other->kind == V_TEXT && obj->length == other->length) {
        args[0] = 1;
        for (unsigned j = 0; j < obj->length; ++j) {
            if (arena->cells[obj->start + j] != arena->cells[other->start + j]) {
                args[0] = 0;
                break;
            }
        }
    }
    return 1;
}
#endif
