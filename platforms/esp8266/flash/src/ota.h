#pragma once
#include <bearssl/bearssl.h>

// nodemcuv2 4m1m: the sketch ends before 1 MiB, the filesystem starts at 3 MiB.
// Two independent 8 KiB slots. A new USB pairing invalidates old slot MACs.
struct AppSlot {
    uint32_t version, length;
    uint8_t bytes[4112];
    uint8_t mac[32];
};
static_assert(sizeof(AppSlot) <= 8192, "OTA slot overflow");
static AppSlot slots[2];
static int current = -1;
static WiFiServer receiver(8267);
static br_hmac_key_context signing_key;

static void sign_data(uint8_t kind, const void *a, size_t n, const void *b,
                      size_t m, uint8_t out[32]) {
    br_hmac_context ctx;
    br_hmac_init(&ctx, &signing_key, 32);
    br_hmac_update(&ctx, &kind, 1);
    br_hmac_update(&ctx, a, n);
    if (m) br_hmac_update(&ctx, b, m);
    br_hmac_out(&ctx, out);
}

static bool equal_mac(const uint8_t *a, const uint8_t *b) {
    volatile uint8_t diff = 0;
    for (int i = 0; i < 32; ++i) diff |= a[i] ^ b[i];
    return diff == 0;
}

static uint32_t offset_of(int index) { return 0x100000 + 8192 * index; }

static bool load_slot(int index) {
    AppSlot &slot = slots[index];
    if (!ESP.flashRead(offset_of(index), reinterpret_cast<uint32_t *>(&slot), sizeof slot) ||
        !slot.version || slot.length < 17 || slot.length > sizeof slot.bytes) return false;
    uint8_t check[32];
    sign_data('S', &slot, offsetof(AppSlot, mac), nullptr, 0, check);
    return equal_mac(check, slot.mac);
}

static bool commit_slot(int index) {
    AppSlot &slot = slots[index];
    slot.version = current < 0 ? 1 : slots[current].version + 1;
    uint8_t expected[32];
    sign_data('S', &slot, offsetof(AppSlot, mac), nullptr, 0, expected);
    memcpy(slot.mac, expected, 32);
    uint32_t base = offset_of(index);
    return ESP.flashEraseSector(base / 4096) && ESP.flashEraseSector(base / 4096 + 1) &&
           ESP.flashWrite(base, reinterpret_cast<uint32_t *>(&slot), sizeof slot) &&
           load_slot(index) && equal_mac(expected, slot.mac);
}

static const uint8_t *active_bytes() { return current < 0 ? image : slots[current].bytes; }
static unsigned active_size() { return current < 0 ? sizeof image : slots[current].length; }
static int run() { return execute_image(active_bytes(), active_size()); }

static bool launch(int index) {
    current = index;
    panel_active = (active_bytes()[11] & 4) != 0;
    event_id = brightness = 0;
    rows = "";
    panel_pin = String(secureRandom(100000, 1000000));
    uint8_t hash[32];
    br_sha256_context ctx;
    br_sha256_init(&ctx);
    br_sha256_update(&ctx, active_bytes(), active_size());
    br_sha256_out(&ctx, hash);
    active_id = "";
    for (int i = 0; i < 8; ++i) {
        if (hash[i] < 16) active_id += '0';
        active_id += String(hash[i], HEX);
    }
    analogWrite(2, 255);
    return run() != 0;
}

static uint8_t activate(int next) {
    AppSlot &slot = slots[next];
    if (slot.length == active_size() && !memcmp(slot.bytes, active_bytes(), slot.length)) return 'S';
    int previous = current;
    // Run a complete Kotlin invocation before touching the inactive Flash slot.
    bool ok = launch(next);
    current = previous;
    if (ok && commit_slot(next)) {
        current = next;
        return 'K';
    }
    launch(previous);
    return 'E';
}

static bool receive_exact(WiFiClient &client, uint8_t *out, size_t length) {
    uint32_t start = millis();
    while (length && millis() - start < 3000) {
        int count = client.read(out, length);
        if (count > 0) {
            out += count;
            length -= count;
        } else if (!client.connected()) return false;
        else delay(1);
    }
    return length == 0;
}

static void upload(WiFiClient &client) {
    uint8_t nonce[32], tag[32], supplied[32];
    if (!receive_exact(client, nonce, 16)) return;
    for (int i = 16; i < 32; ++i) nonce[i] = secureRandom(256);
    sign_data('B', nonce, 32, nullptr, 0, tag);
    client.write(nonce + 16, 16);
    client.write(tag, 32);
    uint8_t header[34];
    memcpy(header, nonce, 32);
    if (!receive_exact(client, header + 32, 2)) return;
    unsigned length = bvm_be16(header + 32);
    int next = current == 0 ? 1 : 0;
    AppSlot &slot = slots[next];
    if (length < 17 || length > sizeof slot.bytes) return;
    memset(&slot, 0, sizeof slot);
    slot.length = length;
    if (!receive_exact(client, slot.bytes, length) || !receive_exact(client, supplied, 32)) return;
    sign_data('U', header, sizeof header, slot.bytes, length, tag);
    if (!equal_mac(tag, supplied)) return;
    uint8_t result = activate(next);
    sign_data('R', tag, 32, &result, 1, supplied);
    client.write(result);
    client.write(supplied, 32);
}

static void ota_loop() {
    static bool started;
    if (!started) {
        if (forgotten || !join_network()) {
            delay(5000);
            return;
        }
        br_hmac_key_init(&signing_key, &br_sha256_vtable, ota_key, sizeof ota_key);
        bool valid[] = {load_slot(0), load_slot(1)};
        int first = valid[1] && (!valid[0] || slots[1].version > slots[0].version) ? 1 : 0;
        bool ok = (valid[first] && launch(first)) || (valid[1-first] && launch(1-first)) || launch(-1);
        start_panel();
        receiver.begin();
        started = true;
        Serial.println("OTA READY");
        Serial.println(ok ? "BIRCHVM OK" : "BIRCHVM ERROR");
        return;
    }
    service_panel();
    WiFiClient client = receiver.accept();
    if (client) {
        upload(client);
        client.stop();
    } else if (!panel_active) {
        uint32_t start = millis();
        if (!run()) Serial.println("BIRCHVM ERROR");
        while (millis() - start < 100) delay(2);
    }
}
