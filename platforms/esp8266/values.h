/* Profiles 3 and 4. IDs and operand counts mirror birchvm-core/src/image/values.rs. */
#ifndef BIRCH_VALUES_H
#define BIRCH_VALUES_H
enum ValueKind { V_INT, V_BYTE, V_BUILDER, V_TEXT, V_INSTANCE };
struct ValueObject {
    uint16_t start, length;
    uint16_t refs;
    uint8_t kind, handle, class_id;
};
struct ValueArena {
    struct ValueObject objects[32];
    int32_t cells[512];
    unsigned count, used, collections;
    uint32_t occupied;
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

static uint32_t handle_bit(int32_t value) {
    return value >= 1 && value <= 32 ? 1u << (value - 1) : 0;
}

static unsigned value_index(const struct ValueArena *arena, int32_t handle) {
    for (unsigned i = 0; i < arena->count; ++i)
        if (arena->objects[i].handle == handle) return i;
    return arena->count;
}

// Trace reference fields to a fixed point, then compact in allocation order.
static void value_collect(struct ValueArena *arena, uint32_t live) {
    uint32_t previous;
    do {
        previous = live;
        for (unsigned i = 0; i < arena->count; ++i) {
            const struct ValueObject *obj = &arena->objects[i];
            if (!(live & handle_bit(obj->handle)) || !obj->refs) continue;
            for (unsigned j = 0; j < obj->length; ++j)
                if (obj->refs & (1u << j)) live |= handle_bit(arena->cells[obj->start+j]);
        }
    } while (live != previous);
    unsigned kept = 0;
    arena->used = 0;
    arena->occupied &= live;
    for (unsigned i = 0; i < arena->count; ++i) {
        struct ValueObject obj = arena->objects[i];
        if (!(live & handle_bit(obj.handle))) continue;
        for (unsigned j = 0; j < obj.length; ++j)
            arena->cells[arena->used+j] = arena->cells[obj.start+j];
        obj.start = arena->used;
        arena->used += obj.length;
        arena->objects[kept++] = obj;
    }
    arena->count = kept;
    ++arena->collections;
}

static const uint8_t value_argc[] = {
    1,1,1,2,2,3,3,0,2,2,2,2,1,1,2,2, 1,2,3,2,3,0,0,0,0,2
};

static int needs_gc(const struct ValueArena *arena, unsigned op, const int32_t *args) {
    if (op == 21) return 1;
    if ((op <= 1 || op == 7 || op == 16) && arena->count == 32) return 1;
    unsigned growth = 0;
    if (op <= 1) growth = (unsigned)args[0];
    if (op == 16) growth = args[0] & 31;
    if (op == 8) growth = 1;
    if (op == 9) growth = 11;
    if (op == 10) growth = 5;
    if (op == 11) {
        unsigned src = value_index(arena, args[1]);
        if (src < arena->count) growth = arena->objects[src].length;
    }
    return growth > 512 - arena->used;
}

static int value_call(struct ValueArena *arena, unsigned op, int32_t *stack,
                      uint8_t *tags, int *sp, int capacity) {
    *sp -= value_argc[op];
    int32_t *args = stack + *sp;
    if (op != 5 && op != 6 && op != 18 && op != 20 && op != 21 && op != 25) {
        if (*sp >= capacity) return 0;
        tags[*sp] = op <= 1 || (op >= 7 && op <= 12) || op == 16 || op == 19;
        ++*sp;
    }
    if (op == 21) return 1;
    if (op == 22) {args[0] = arena->collections; return 1;}
    if (op == 23) {args[0] = arena->count; return 1;}
    if (op == 24) {args[0] = 512 - arena->used; return 1;}
    if (op == 0 || op == 1 || op == 7 || op == 16) {
        unsigned n = op == 7 ? 0 : (unsigned)args[0];
        unsigned class_id = 0;
        if (op == 16) {
            class_id = n >> 5;
            n &= 31;
            if (!class_id || class_id > 127 || n > 16) return 0;
        }
        if (arena->count == 32 || n > 512 - arena->used) return 0;
        struct ValueObject *obj = &arena->objects[arena->count++];
        obj->kind = op == 16 ? V_INSTANCE : op == 7 ? V_BUILDER : op == 0 ? V_INT : V_BYTE;
        obj->class_id = class_id;
        obj->refs = 0;
        obj->start = arena->used;
        obj->length = n;
        for (unsigned j = 0; j < n; ++j) arena->cells[arena->used++] = 0;
        unsigned handle = 1;
        while (arena->occupied & handle_bit(handle)) ++handle;
        arena->occupied |= handle_bit(handle);
        obj->handle = handle;
        args[0] = handle;
        return 1;
    }
    if (op == 15 && (!args[0] || !args[1])) {
        args[0] = args[0] == args[1];
        return 1;
    }
    unsigned i = value_index(arena, args[0]);
    if (i >= arena->count) return 0;
    struct ValueObject *obj = &arena->objects[i];
    int32_t value = value_argc[op] >= 2 ? args[1] : 0;
    if (op == 25) return obj->kind == V_INSTANCE && obj->class_id == value;
    if (op >= 17 && op <= 20) {
        unsigned field = args[value_argc[op]-1];
        unsigned slot = field & 31;
        if (obj->kind != V_INSTANCE || obj->class_id != (field >> 5) || slot >= obj->length) return 0;
        if (op == 18 || op == 20) {
            if (op == 20 && value && value_index(arena, value) >= arena->count) return 0;
            obj->refs &= ~(1u << slot);
            if (op == 20) obj->refs |= 1u << slot;
            arena->cells[obj->start+slot] = value;
        } else args[0] = arena->cells[obj->start+slot];
        return 1;
    }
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
    unsigned src = value_index(arena, value);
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
