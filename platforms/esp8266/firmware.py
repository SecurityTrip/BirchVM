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


def prepare(path):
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
    if data[10] & 0x60:
        header += network_config() + "\n"
    header += "static const unsigned char image[]={" + ",".join(map(str, data)) + "};\n"
    (OUT / "application.h").write_text(header, encoding="ascii")
    return app_id


def build(path):
    app_id = prepare(path)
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


def install(port, firmware, app_id):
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
        deadline = time.monotonic() + 26
        banner = f"BIRCHVM FLASH {app_id}".encode()
        log = bytearray()
        while time.monotonic() < deadline and len(log) < 65536:
            log.extend(serial.read(128))
            if banner in log and (b"BIRCHVM OK" in log or b"BIRCHVM ERROR" in log):
                break
        (OUT / "boot.log").write_bytes(log)
        # ESP8266 boot ROM emits bytes at a different baud rate before setup().
        start = log.find(banner)
        if start >= 0:
            print(log[start:].decode("ascii", "backslashreplace"))
        if banner not in log or b"BIRCHVM OK" not in log or b"BIRCHVM ERROR" in log:
            raise RuntimeError("Flash written but application start could not be confirmed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image", type=Path)
    parser.add_argument("--port", help="Write and verify firmware, then check boot output")
    options = parser.parse_args()
    binary, identifier = build(options.image)
    if options.port:
        install(options.port, binary, identifier)
