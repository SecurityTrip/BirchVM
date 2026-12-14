#include <Arduino.h>
#include <Wire.h>
#include <ESP8266WiFi.h>
#include <WiFiUdp.h>
#include "application.h"
#define BIRCH_BOARD

#ifdef BIRCH_SERIAL_WIFI
#include "station_profile.h"
#ifdef BIRCH_PANEL
#define IMPORT_MASK (4095u & ~0x60u)
#else
#define IMPORT_MASK (1023u | 0x800u)
#endif
static IPAddress station_ip;
static bool has_ip;
static bool provisioned;
static bool forgotten;
#ifdef BIRCH_AUTOWIFI
static StationProfile pending;
#endif
#ifdef BIRCH_OTA
static uint8_t ota_key[32];
static constexpr char config_type = 'O';
#else
static constexpr char config_type = 'W';
#endif

static bool read_network() {
    Serial.println("WIFI CONFIG " APP_ID);
    Serial.setTimeout(2000);
    uint8_t header[4];
    size_t count = Serial.readBytes(header, sizeof header);
    StationProfile profile = {};
    if (count == 4 && !memcmp(header, "BF\0\0", 4)) {
        forgotten = write_profile(profile);
        Serial.println(forgotten ? "WIFI PROFILE ERASED" : "WIFI PROFILE ERROR");
        return false;
    }
#ifdef BIRCH_AUTOWIFI
    if (!count) {
        profile = read_profile();
        if (!profile.valid()) return false;
        Serial.println("WIFI PROFILE RESTORED");
    } else
#endif
    {
        if (count != 4 || header[0] != 'B' || header[1] != config_type ||
            header[2] < 1 || header[2] > 32 || header[3] < 8 || header[3] > 63 ||
            Serial.readBytes(profile.ssid, header[2]) != header[2] ||
            Serial.readBytes(profile.key, header[3]) != header[3] ||
            strlen(profile.ssid) != header[2] || strlen(profile.key) != header[3]) return false;
#ifdef BIRCH_AUTOWIFI
#ifdef BIRCH_OTA
        if (Serial.readBytes(profile.ota_key, 32) != 32) return false;
#endif
        profile.magic = 0x42575031;
        profile.crc = profile.checksum();
        pending = profile;
#endif
    }
#ifdef BIRCH_OTA
    memcpy(ota_key, profile.ota_key, sizeof ota_key);
#endif
    WiFi.mode(WIFI_STA);
    WiFi.setAutoReconnect(false);
    WiFi.begin(profile.ssid, profile.key);
    return true;
}

static int join_network() {
    static bool rejected = false;
    if (rejected) return 0;
    has_ip = false;
    if (!provisioned) {
        provisioned = read_network();
        if (!provisioned) {
            if (!forgotten) Serial.println("WIFI CONFIG MISSING");
            return 0;
        }
    } else if (WiFi.status() != WL_CONNECTED) {
        WiFi.reconnect();
    }
    for (int i = 0; i < 150; ++i) {
        if (WiFi.status() == WL_WRONG_PASSWORD) {
            rejected = true;
            WiFi.disconnect(false);
            Serial.println("WIFI OFFLINE authentication rejected");
            return 0;
        }
        if (WiFi.status() == WL_CONNECTED && WiFi.localIP() != IPAddress(0, 0, 0, 0)) {
            station_ip = WiFi.localIP();
            has_ip = true;
#ifdef BIRCH_AUTOWIFI
            if (pending.valid()) {
                Serial.println(write_profile(pending) ? "WIFI PROFILE SAVED" : "WIFI PROFILE ERROR");
                pending = {};
            }
#endif
            Serial.printf("WIFI CONNECTED IP=%s RSSI=%d dBm\r\n",
                          station_ip.toString().c_str(), (int)WiFi.RSSI());
            return 1;
        }
        delay(100);
    }
    Serial.printf("WIFI OFFLINE status=%d\r\n", (int)WiFi.status());
    return 0;
}
#else
#define IMPORT_MASK (255u | 0x800u)
#endif
static void service_vm() { yield(); }

static void start_bus() {
    static bool started = false;
    if (!started) {
        Wire.begin(4, 5);
        Wire.setClock(100000);
        started = true;
    }
}

static int scan_bus() {
    start_bus();
    if (!digitalRead(4) || !digitalRead(5)) {
        Serial.println("I2C bus not idle. Check SDA and SCL.");
        return 0;
    }
    unsigned found = 0;
    for (unsigned address = 8; address <= 119; ++address) {
        Wire.beginTransmission((uint8_t)address);
        uint8_t status = Wire.endTransmission();
        if (status == 0) {
            Serial.printf("I2C ACK 0x%02X\r\n", address);
            ++found;
        } else if (status != 2) {
            Serial.printf("I2C error %u at 0x%02X\r\n", (unsigned)status, address);
            return 0;
        }
        yield();
    }
    Serial.printf("I2C devices=%u\r\n", found);
    return 1;
}

#include "devices.h"

static int native_call(unsigned id, int first, int second) {
    switch (id) {
    case 1:
        if (!guest_pin(first) || (unsigned)second > 1) return 0;
        pinMode(first, OUTPUT);
        digitalWrite(first, second);
        delayMicroseconds(100);
        return digitalRead(first) == second;
    case 2:
        delay(first);
        return 1;
    case 3:
        return (unsigned)first <= 255 && Serial.write((uint8_t)first) == 1;
    case 4:
        if (!guest_pin(first) || (unsigned)second > 255) return 0;
        analogWrite(first, second);
        return 1;
    case 5: {
        if (first < 8 || first > 119 || (unsigned)second > 255) return 0;
        start_bus();
        Wire.beginTransmission((uint8_t)first);
        Wire.write((uint8_t)second);
        return Wire.endTransmission() == 0;
    }
    case 8:
        return scan_bus();
#ifdef BIRCH_NETWORK
    case 6:
        if (WiFi.status() == WL_CONNECTED) return 1;
        WiFi.mode(WIFI_STA);
        WiFi.begin(network_ssid, network_key);
        for (int i = 0; i < 100 && WiFi.status() != WL_CONNECTED; ++i) delay(100);
        return WiFi.status() == WL_CONNECTED;
    case 7: {
        if ((unsigned)first > 255 || WiFi.status() != WL_CONNECTED) return 0;
        WiFiUDP udp;
        return udp.beginPacket(IPAddress(network_ip), network_port) &&
               udp.write((uint8_t)first) == 1 && udp.endPacket();
    }
#endif
    default:
        return 0;
    }
}

#ifdef BIRCH_PANEL
static bool panel_active = true;
static String active_id = APP_ID;
#include "panel.h"
#endif
#include "../../bvm1.h"
#ifdef BIRCH_OTA
#include "ota.h"
#endif

void setup() {
    Serial.begin(115200);
    WiFi.persistent(false);
    WiFi.mode(WIFI_OFF);
    analogWriteRange(255);
    delay(200);
    Serial.println("BIRCHVM FLASH " APP_ID);
}

void loop() {
#ifdef BIRCH_OTA
    ota_loop();
#else
    static bool failed = false;
    if (failed
#ifdef BIRCH_SERIAL_WIFI
        || forgotten
#endif
    ) {
        delay(1000);
        return;
    }
    unsigned long start = millis();
#ifdef BIRCH_PANEL
    static bool serving = false;
    if (serving) {
        service_panel();
        return;
    }
    panel_pin = String(secureRandom(100000, 1000000));
#endif
    failed = !run();
#ifdef BIRCH_PANEL
    if (!failed && has_ip) {
        start_panel();
        serving = true;
    }
#endif
    Serial.println(failed ? "BIRCHVM ERROR" : "BIRCHVM OK");
#ifdef BIRCH_PANEL
    if (!serving && !failed) delay(5000);
#endif
    unsigned long elapsed = millis() - start;
    if (elapsed < 100) delay(100 - elapsed);
#endif
}
