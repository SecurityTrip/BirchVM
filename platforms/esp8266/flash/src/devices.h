#pragma once
#include <SPI.h>
#include "settings.h"

static bool spi_active;

static bool guest_pin(int pin) {
    return !spi_active && (pin == 2 || (pin >= 12 && pin <= 14) || pin == 16);
}

static void finish_spi() {
    if (!spi_active) return;
    digitalWrite(16, HIGH);
    SPI.endTransaction();
    SPI.end();
    spi_active = false;
}

// Operation order matches image/board.rs. All arguments and results are scalar.
static bool board_call(unsigned op, int32_t *stack, uint8_t *tags, int *sp, int capacity) {
    static const uint8_t argc[] = {2,1,0,0,0,2,3,2,1,0,2,2,1};
    if (op >= sizeof argc || *sp < argc[op]) return false;
    *sp -= argc[op];
    const int32_t *args = stack + *sp;
    int a = argc[op] ? args[0] : 0;
    int b = argc[op] >= 2 ? args[1] : 0;
    int result = 0;
    switch (op) {
    case 0:
        if (!guest_pin(a) || (unsigned)b > 1 || (a == 16 && b)) return false;
        pinMode(a, b ? INPUT_PULLUP : INPUT);
        result = digitalRead(a);
        break;
    case 1:
        if (a < 100 || a > 40000) return false;
        analogWriteFreq(a);
        return true;
    case 2: result = analogRead(A0); break;
    case 3: result = Serial.available(); break;
    case 4: result = Serial.read(); break;
    case 5:
        if (a < 8 || a > 119 || b < -1 || b > 255) return false;
        start_bus();
        result = -1;
        if (b >= 0) {
            Wire.beginTransmission((uint8_t)a);
            Wire.write((uint8_t)b);
            if (Wire.endTransmission(false)) break;
        }
        if (Wire.requestFrom(a, 1) == 1) result = Wire.read();
        break;
    case 6:
        if (a < 8 || a > 119 || (unsigned)b > 255 || (unsigned)args[2] > 255) return false;
        start_bus();
        Wire.beginTransmission((uint8_t)a);
        Wire.write((uint8_t)b);
        Wire.write((uint8_t)args[2]);
        return Wire.endTransmission() == 0;
    case 7: {
        if (spi_active || a < 10000 || a > 8000000 || (unsigned)b > 3) return false;
        static const uint8_t modes[] = {SPI_MODE0, SPI_MODE1, SPI_MODE2, SPI_MODE3};
        pinMode(16, OUTPUT);
        digitalWrite(16, HIGH);
        SPI.begin();
        SPI.beginTransaction(SPISettings(a, MSBFIRST, modes[b]));
        digitalWrite(16, LOW);
        spi_active = true;
        return true;
    }
    case 8:
        if (!spi_active || (unsigned)a > 255) return false;
        result = SPI.transfer((uint8_t)a);
        break;
    case 9:
        if (!spi_active) return false;
        finish_spi();
        return true;
    case 10: case 11: case 12:
        if ((unsigned)a >= 16 || !settings::load()) return false;
        if (op != 10) return settings::update(a, op == 11, b);
        result = settings::latest.present & (1u << a) ? settings::latest.values[a] : b;
        break;
    default: return false;
    }
    if (*sp >= capacity) return false;
    tags[*sp] = 0;
    stack[(*sp)++] = result;
    return true;
}
