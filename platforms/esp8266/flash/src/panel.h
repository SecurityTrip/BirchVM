#pragma once
#include <ESP8266WebServer.h>
#include "page.h"

static int run(void);
static ESP8266WebServer server(80);
static String panel_pin;
static int event_id, brightness;
static String rows; // Empty selects local-only PIN and address.

static int panel_read(int index) {
    if (index == -1) return event_id;
    if (index == -2) return brightness;
    if (index < 0 || index >= 32 || !has_ip) return -1;
    if (rows.length()) return rows[index];
    String line = index < 16 ? "PIN " + panel_pin : station_ip.toString();
    return index % 16 < (int)line.length() ? line[index % 16] : ' ';
}

static int dispatch(const String &command) {
    if (command == "state") return 200;
    int previous = brightness;
    String saved = rows;
    if (command.startsWith("led:")) {
        String value = command.substring(4);
        int level = value.toInt();
        if (level < 0 || level > 100 || value != String(level)) return 400;
        event_id = 1;
        brightness = level;
    } else if (command == "info" || (command.startsWith("lcd:") && command.length() == 36)) {
        for (size_t i = 4; i < command.length(); ++i)
            if (command[i] < 32 || command[i] > 126) return 400;
        event_id = 2;
        rows = command.substring(4);
    } else {
        return 400;
    }
    if (run()) return 200;
    brightness = previous;
    rows = saved;
    return 500;
}

static void api() {
    if (!panel_active) return server.send(409, "text/plain", "Web inactive");
    static uint32_t last_failure;
    static bool limited;
    server.sendHeader("Cache-Control", "no-store");
    if (limited && millis() - last_failure < 2000)
        return server.send(429, "text/plain", "Wait");
    if (server.hostHeader() != station_ip.toString() ||
        server.header("X-Birch-Pin") != panel_pin) {
        limited = true;
        last_failure = millis();
        return server.send(403, "text/plain", "Forbidden");
    }
    limited = false;
    int code = dispatch(server.arg("plain"));
    String state = String(brightness) + "\n" + String(WiFi.RSSI()) + "\n" + rows;
    server.send(code, "text/plain", code == 200 ? state : String("Command failed"));
}

static void start_panel() {
    server.collectHeaders("X-Birch-Pin");
    server.on("/", HTTP_GET, [] {
        if (!panel_active) return server.send(200, "text/plain", "BirchVM " + active_id + " - Web inactive");
        server.sendHeader("X-Frame-Options", "DENY");
        server.sendHeader("Cache-Control", "no-store");
        server.send_P(200, PSTR("text/html; charset=utf-8"), reinterpret_cast<PGM_P>(page));
    });
    server.on("/health", HTTP_GET, [] { server.send(200, "text/plain", "BirchVM " + active_id); });
    server.on("/api", HTTP_POST, api);
    server.begin();
    Serial.printf("HTTP READY http://%s/\r\n", station_ip.toString().c_str());
}

static void service_panel() {
    if (WiFi.status() != WL_CONNECTED || WiFi.localIP() != station_ip) {
        if (!join_network()) {
            delay(5000);
            return;
        }
        if (panel_active && !rows.length() && dispatch("info") != 200) Serial.println("LCD ERROR");
    }
    server.handleClient();
    delay(2);
}
