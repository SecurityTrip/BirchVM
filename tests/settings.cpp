// Exercise the firmware journal against an in-memory NOR Flash model.
#include <cassert>
#include <cstddef>
#include <cstdint>
#include <cstring>

struct Flash {
    uint8_t bytes[8192];
    unsigned writes = 0, erases = 0;
    bool torn = false;

    Flash() { memset(bytes, 255, sizeof bytes); }
    uint32_t getFlashChipRealSize() { return 4194304; }
    uint8_t *at(uint32_t address, size_t length) {
        assert(address >= 0x104000 && address + length <= 0x106000);
        return bytes + (address - 0x104000);
    }
    bool flashRead(uint32_t address, uint32_t *target, size_t length) {
        memcpy(target, at(address, length), length);
        return true;
    }
    bool flashEraseSector(uint32_t index) {
        ++erases;
        memset(at(index * 4096, 4096), 255, 4096);
        return true;
    }
    bool flashWrite(uint32_t address, uint32_t *src, size_t length) {
        ++writes;
        auto *dst = at(address, length);
        for (size_t i = 0; i < length; ++i) assert(dst[i] == 255);
        memcpy(dst, src, torn ? length / 2 : length);
        return !torn;
    }
} ESP;

static uint32_t bvm_crc32(const uint8_t *p, unsigned n) {
    uint32_t crc = ~0u;
    while (n--) {
        crc ^= *p++;
        for (int i = 0; i < 8; ++i) crc = (crc >> 1) ^ ((crc & 1) ? 0xedb88320u : 0);
    }
    return ~crc;
}
#include "../platforms/esp8266/flash/src/settings.h"

static void reboot() {
    settings::loaded = false;
    settings::latest = {};
    settings::next = 0;
    assert(settings::load());
}

int main() {
    using namespace settings;
    reboot();
    assert(!latest.present);
    assert(update(15, true, -42));
    assert(update(15, true, -42));
    assert(ESP.writes == 1);
    for (int i = 1; i < 51; ++i) assert(update(0, true, i));
    ESP.torn = true;
    assert(!update(0, true, 51));
    reboot();
    assert(latest.values[0] == 50 && latest.values[15] == -42);
    ESP.torn = false;
    assert(update(0, true, 51));
    ESP.torn = true;
    assert(!update(0, true, 52));
    reboot();
    assert(latest.values[0] == 51);
    ESP.torn = false;
    for (int i = 52; i <= 250; ++i) assert(update(0, true, i));
    reboot();
    assert(latest.values[0] == 250 && latest.values[15] == -42);
    assert(ESP.erases < 10);
    assert(update(15, false, 0));
    reboot();
    assert(latest.present == 1 && latest.values[0] == 250);
}
