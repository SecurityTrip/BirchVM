"""Build a verified Kotlin image, optionally install it on a 4 MiB ESP8266."""
import argparse
import hashlib
import ipaddress
import json
import os
from pathlib import Path
import subprocess
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
LOCAL = ROOT / ".birchvm"
OUT = ROOT / "build/esp8266/flash"
FLASH = HERE / "flash"
SIZE = 4 * 1024 * 1024


def digest(data):
    return hashlib.sha256(data).hexdigest()


def wifi_frame(ssid, key):
    name = ssid.encode("utf-8")
    secret = key.encode("utf-8")
    if not 1 <= len(name) <= 32 or not 8 <= len(secret) <= 63 or 0 in name + secret:
        raise ValueError("Check Wi-Fi name and password byte lengths")
    return b"BW" + bytes([len(name), len(secret)]) + name + secret


def local_wifi():
    if os.name != "nt" or not (LOCAL / "wifi.xml").is_file():
        raise SystemExit("Run platforms/esp8266/wifi.ps1 in Windows PowerShell first.")
    # Keep secrets out of command arguments, compiler inputs and build logs.
    script = """
    $ErrorActionPreference = 'Stop'
    $env:PSModulePath = Join-Path $PSHOME 'Modules'
    $c = Import-Clixml -LiteralPath '.birchvm/wifi.xml'
    $data = @($c.UserName, $c.GetNetworkCredential().Password) | ConvertTo-Json -Compress
    [Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
    [Console]::Write($data)
    """
    result = subprocess.run(["powershell.exe", "-NoProfile", "-NonInteractive", "-Command", script],
                            cwd=ROOT, capture_output=True)
    try:
        if result.returncode:
            raise ValueError()
        name, key = json.loads(result.stdout)
        return wifi_frame(name, key)
    except (ValueError, TypeError, AttributeError):
        raise SystemExit("Unable to load Wi-Fi settings. Run wifi.ps1 again.") from None


def network_config():
    config = json.loads((LOCAL / "network.json").read_text(encoding="utf-8"))
    addr = ipaddress.IPv4Address(config["ip"])
    port = config["port"]
    if not isinstance(port, int) or not 1 <= port <= 65535:
        raise ValueError("Invalid UDP port")
    lines = ["#define BIRCH_NETWORK", f"static const uint16_t network_port={port};",
             "static const uint8_t network_ip[]={" + ",".join(map(str, addr.packed)) + "};"]
    for field, low, high in [("ssid", 1, 32), ("key", 8, 63)]:
        raw = config[field].encode("utf-8")
        if not low <= len(raw) <= high or 0 in raw:
            raise ValueError(f"Invalid network {field}")
        escaped = "".join(f"\\x{b:02x}" for b in raw)
        lines.append(f'static const char network_{field}[]="{escaped}";')
    return "\n".join(lines)


def prepare(path, mode="ram"):
    OUT.mkdir(parents=True, exist_ok=True)
    data = path.read_bytes()
    snapshot = OUT / "app.bvm"
    snapshot.write_bytes(data)
    result = subprocess.run(["cargo", "run", "--quiet", "--locked", "--", "simulate", snapshot],
                            cwd=ROOT)
    if result.returncode:
        raise SystemExit("Simulation failed. Flash was not modified.")
    app_id = digest(data)[:16]
    header = f'#define APP_ID "{app_id}"\n'
    if mode != "ram":
        if not data[11] & 1:
            raise SystemExit("Wi-Fi profile options require Wifi.join")
        if mode in ("save", "ota"):
            header += "#define BIRCH_AUTOWIFI\n"
        if mode == "ota":
            if not data[11] & 4:
                raise SystemExit("Install the OTA runtime with -Papp=Web")
            header += "#define BIRCH_OTA\n"
    if data[11] & 4:
        if not data[11] & 1:
            raise SystemExit("Panel.read requires Wifi.join")
        header += "#define BIRCH_PANEL\n"
        page = (HERE / "panel.html").read_bytes()
        (OUT / "page.h").write_text(
            "static const unsigned char page[] PROGMEM={" + ",".join(map(str, page)) + ",0};\n",
            encoding="ascii",
        )
    if data[11] & 3:
        if data[10] & 0x60:
            raise SystemExit("Do not mix USB Wi-Fi and embedded network settings.")
        header += "#define BIRCH_SERIAL_WIFI\n"
    if data[10] & 0x60:
        header += network_config() + "\n"
    header += "static const unsigned char image[]={" + ",".join(map(str, data)) + "};\n"
    (OUT / "application.h").write_text(header, encoding="ascii")
    return app_id


def build(path, mode="ram"):
    app_id = prepare(path, mode)
    env = dict(os.environ, PLATFORMIO_CORE_DIR=str(LOCAL / "pio"))
    venv = ROOT / "build/pio-env/Scripts/python.exe"
    pio = [str(venv), "-m", "platformio"] if venv.exists() else ["pio"]
    args = pio + ["run", "-d", str(FLASH)]
    compiler = ROOT / "build/esp-gcc/xtensa-lx106-elf"
    if (compiler / "bin/xtensa-lx106-elf-gcc.exe").is_file():
        cfg = OUT / "local.ini"
        cfg.write_text((FLASH / "platformio.ini").read_text() +
                       "\nplatform_packages = toolchain-xtensa@symlink://" + compiler.as_posix() + "\n")
        args += ["-c", str(cfg)]
    subprocess.run(args, cwd=ROOT, env=env, check=True)
    firmware = (FLASH / ".pio/build/esp12e/firmware.bin").read_bytes()
    if not firmware.startswith(b"\xe9") or len(firmware) > 1024 * 1024:
        raise ValueError("Unexpected firmware format or size")
    if app_id.encode() not in firmware or (OUT / "app.bvm").read_bytes() not in firmware:
        raise ValueError("Firmware did not embed the requested application")
    print(f"Firmware {len(firmware)} bytes, SHA256 {digest(firmware)}, app {app_id}")
    return firmware, app_id


def backup(esp, mac):
    import esptool
    folder = LOCAL / "backups"
    folder.mkdir(parents=True, exist_ok=True)
    path = folder / f"{mac}.bin"
    checksum = path.with_suffix(".bin.sha256")
    if not path.exists():
        data = esptool.read_flash(esp, 0, SIZE, no_progress=True)
        if len(data) != SIZE:
            raise ValueError("Incomplete backup")
        esptool.verify_flash(esp, [(0, data)])
        with path.open("xb") as file:
            file.write(data)
        checksum.write_text(digest(data), encoding="ascii")
    if path.stat().st_size != SIZE or digest(path.read_bytes()) != checksum.read_text().strip().lower():
        raise ValueError(f"Invalid backup {path}")
    print(f"Original firmware preserved in {path}")


def install(port, firmware, app_id, wifi=None, mode="ram"):
    import esptool
    try:
        device = esptool.detect_chip(port=port, baud=115200)
    except OSError as error:
        raise SystemExit(
            f"Cannot open or configure {port}. Flash was not modified. "
            "Close serial monitors and check the USB serial driver. "
            f"{ascii(str(error))}"
        ) from None
    with device as rom:
        if rom.CHIP_NAME != "ESP8266":
            rom.hard_reset()
            raise ValueError("Expected ESP8266")
        mac = bytes(rom.read_mac()).hex()
        expected = LOCAL / "board.txt"
        if expected.exists() and expected.read_text().strip() != mac:
            rom.hard_reset()
            raise ValueError("Board changed. Check the port and .birchvm/board.txt")
        esp = esptool.run_stub(rom)
        try:
            if wifi and not expected.exists():
                raise ValueError("Pin your board with a non-network upload before provisioning")
            esptool.attach_flash(esp)
            if ((esp.flash_id() >> 16) & 255) != 22:
                raise ValueError("Expected 4 MiB flash")
            esp.change_baud(460800)
            backup(esp, mac)
            if not expected.exists():
                expected.write_text(mac, encoding="ascii")
            # Compare using the ROM protocol digest before wearing the same sectors.
            current = esp.flash_md5sum(0, len(firmware))
            if current == hashlib.md5(firmware, usedforsecurity=False).hexdigest():
                print("Firmware unchanged. Skipping write.")
            else:
                esptool.write_flash(esp, [(0, firmware)])
            esptool.verify_flash(esp, [(0, firmware)])
        finally:
            esp._port.baudrate = 115200
            esp._port.reset_input_buffer()
            esp.hard_reset()
        serial = esp._port
        serial.timeout = 0.2
        deadline = time.monotonic() + (35 if wifi else 26)
        banner = f"BIRCHVM FLASH {app_id}".encode()
        request = f"WIFI CONFIG {app_id}\r\n".encode()
        sent = False
        log = bytearray()
        while time.monotonic() < deadline and len(log) < 65536:
            log.extend(serial.read(128))
            if wifi and not sent and banner in log and request in log[log.index(banner):]:
                sent = True
                serial.write(wifi)
            if banner in log and (b"BIRCHVM OK" in log or b"BIRCHVM ERROR" in log):
                break
        (OUT / "boot.log").write_bytes(log)
        # ESP8266 boot ROM emits bytes at a different baud rate before setup().
        start = log.find(banner)
        if start >= 0:
            print(log[start:].decode("ascii", "backslashreplace"))
        if banner not in log or b"BIRCHVM OK" not in log or b"BIRCHVM ERROR" in log:
            raise RuntimeError("Flash written but application start could not be confirmed")
        if mode == "forget":
            if not sent or b"WIFI PROFILE ERASED\r\n" not in log[start:]:
                raise SystemExit("Wi-Fi profile removal was not confirmed.")
            return
        if wifi and (not sent or b"WIFI CONNECTED IP=" not in log[start:]):
            raise SystemExit("Firmware started but Wi-Fi connection was not confirmed.")
        if mode in ("save", "ota") and b"WIFI PROFILE SAVED\r\n" not in log[start:]:
            raise SystemExit("Wi-Fi connected but profile storage was not confirmed.")
        if mode == "ota":
            if b"OTA READY\r\n" not in log[start:]:
                raise SystemExit("OTA service did not start")
            address = log[start:].split(b"WIFI CONNECTED IP=")[1].split()[0].decode("ascii")
            return str(ipaddress.IPv4Address(address))


def provision_ota(port, binary, identifier):
    frame = local_wifi()
    key = os.urandom(32)
    pending = LOCAL / "ota.pending"
    pending.write_bytes(key)
    host = install(port, binary, identifier, b"BO" + frame[2:] + key, "ota")
    pending.replace(LOCAL / "ota.key")
    (LOCAL / "ota.host").write_text(host, encoding="ascii")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image", type=Path)
    parser.add_argument("--port", help="Write and verify firmware, then check boot output")
    parser.add_argument("--wifi", choices=("ram", "save", "forget", "ota"), default="ram")
    options = parser.parse_args()
    binary, identifier = build(options.image, options.wifi)
    if options.port and options.wifi == "ota":
        provision_ota(options.port, binary, identifier)
    elif options.port:
        settings = None
        if (OUT / "app.bvm").read_bytes()[11] & 1:
            settings = b"BF\x00\x00" if options.wifi == "forget" else local_wifi()
        install(options.port, binary, identifier, settings, options.wifi)
