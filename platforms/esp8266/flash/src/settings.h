#pragma once

// Two 4 KiB sectors immediately after the OTA application slots.
// Append complete snapshots. Erase only the sector without the latest snapshot.
static uint32_t bvm_crc32(const uint8_t *, unsigned);
namespace settings {
struct Record {
    uint32_t magic, sequence, present;
    int32_t values[16];
    uint32_t crc;
    uint32_t checksum() const {
        return bvm_crc32(reinterpret_cast<const uint8_t *>(this), offsetof(Record, crc));
    }
};
static_assert(sizeof(Record) == 80, "Unexpected settings layout");
constexpr uint32_t first = 0x104000, sector = 4096, slots = sector / sizeof(Record);
constexpr uint32_t magic = 0x42565331;
static Record latest = {};
static uint32_t next;
static bool loaded;

static uint32_t address(uint32_t slot) {
    return first + slot / slots * sector + slot % slots * sizeof(Record);
}

static bool read(uint32_t slot, Record &record) {
    return ESP.flashRead(address(slot), reinterpret_cast<uint32_t *>(&record), sizeof record);
}

static bool load() {
    if (loaded) return true;
    if (ESP.getFlashChipRealSize() != 4 * 1024 * 1024) return false;
    Record candidate;
    for (uint32_t slot = 0; slot < 2 * slots; ++slot) {
        if (!read(slot, candidate)) return false;
        if (candidate.magic == magic && candidate.crc == candidate.checksum() &&
            (!latest.magic || int32_t(candidate.sequence - latest.sequence) > 0)) {
            latest = candidate;
            next = (slot + 1) % (2 * slots);
        }
    }
    loaded = true;
    return true;
}

static bool update(unsigned key, bool present, int32_t value) {
    uint32_t mask = 1u << key;
    if (bool(latest.present & mask) == present && (!present || latest.values[key] == value))
        return true;
    Record record = latest, check;
    record.magic = magic;
    ++record.sequence;
    if (present) record.present |= mask;
    else record.present &= ~mask;
    record.values[key] = value;
    record.crc = record.checksum();

    // A torn append can leave a partially programmed slot. Skip it.
    while (next % slots) {
        if (!read(next, check)) return false;
        const auto *bytes = reinterpret_cast<const uint8_t *>(&check);
        unsigned i = 0;
        while (i < sizeof check && bytes[i] == 0xff) ++i;
        if (i == sizeof check) break;
        next = (next + 1) % (2 * slots);
    }
    if (next % slots == 0 && !ESP.flashEraseSector(address(next) / sector)) return false;
    if (!ESP.flashWrite(address(next), reinterpret_cast<uint32_t *>(&record), sizeof record) ||
        !read(next, check) || memcmp(&record, &check, sizeof check)) return false;
    latest = record;
    next = (next + 1) % (2 * slots);
    return true;
}
} // namespace settings
