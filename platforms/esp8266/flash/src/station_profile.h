#pragma once
#include <EEPROM.h>

static uint32_t bvm_crc32(const uint8_t *, unsigned);

// One versioned record in the Arduino EEPROM sector. CRC detects torn writes.
struct StationProfile {
    uint32_t magic;
    char ssid[33];
    char key[64];
    uint8_t reserved[3];
#ifdef BIRCH_OTA
    uint8_t ota_key[32];
#endif
    uint32_t crc;

    uint32_t checksum() const {
        return bvm_crc32(reinterpret_cast<const uint8_t *>(this), offsetof(StationProfile, crc));
    }

    bool valid() const {
        return magic == 0x42575031 && crc == checksum() &&
               ssid[0] && !ssid[32] && !key[63] && strlen(key) >= 8;
    }
};

static StationProfile read_profile() {
    StationProfile record = {};
    EEPROM.begin(sizeof record);
    EEPROM.get(0, record);
    EEPROM.end();
    return record;
}

static bool write_profile(const StationProfile &record) {
    EEPROM.begin(sizeof record);
    EEPROM.put(0, record); // Unchanged records leave the sector clean.
    if (!EEPROM.end()) return false;
    StationProfile check = read_profile();
    return !memcmp(&record, &check, sizeof record);
}
