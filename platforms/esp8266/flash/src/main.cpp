#include <Arduino.h>
#include <Wire.h>
#include <ESP8266WiFi.h>
#include <WiFiUdp.h>
#include "application.h"

#define IMPORT_MASK 255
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

static int native_call(unsigned id, int first, int second) {
    switch (id) {
    case 1:
        if (first != 2 || (unsigned)second > 1) return 0;
        pinMode(2, OUTPUT);
        digitalWrite(2, second);
        delayMicroseconds(100);
        Serial.printf("GPIO2=%d\r\n", digitalRead(2));
        return digitalRead(2) == second;
    case 2:
        delay(first);
        return 1;
    case 3:
        return (unsigned)first <= 255 && Serial.write((uint8_t)first) == 1;
    case 4:
        if (first != 2 || (unsigned)second > 255) return 0;
        analogWrite(2, second);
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

#include "../../bvm1.h"

void setup() {
    Serial.begin(115200);
    WiFi.persistent(false);
    WiFi.mode(WIFI_OFF);
    analogWriteRange(255);
    delay(200);
    Serial.println("BIRCHVM FLASH " APP_ID);
}

void loop() {
    static bool failed = false;
    if (failed) {
        delay(1000);
        return;
    }
    unsigned long start = millis();
    failed = !run();
    Serial.println(failed ? "BIRCHVM ERROR" : "BIRCHVM OK");
    unsigned long elapsed = millis() - start;
    if (elapsed < 100) delay(100 - elapsed);
}
