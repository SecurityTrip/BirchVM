"""Build the ESP8266 RAM probe. A serial port is required only for execution."""
import argparse
from pathlib import Path
import subprocess
import sys
import time

import esptool
from esptool.bin_image import LoadFirmwareImage

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "build" / "esp8266"


def build(app, gcc):
    OUT.mkdir(parents=True, exist_ok=True)
    # Require successful simulation before embedding guest bytes.
    data = app.read_bytes()
    snapshot = OUT / "guest.bvm"
    snapshot.write_bytes(data)
    subprocess.run(["cargo", "run", "--quiet", "--release", "--locked", "--",
                    "simulate", str(snapshot)], cwd=ROOT, check=True)
    (OUT / "application.h").write_text(
        "static const unsigned char image[]={" + ",".join(map(str, data)) + "};\n",
        encoding="ascii",
    )
    subprocess.run([gcc, "-Os", "-std=c11", "-nostdlib", "-ffreestanding",
                    "-fno-builtin", "-mtext-section-literals", "-mlongcalls",
                    "-Wall", "-Wextra", "-Werror", "-I", str(OUT),
                    "-T", str(HERE / "ram.ld"), str(HERE / "ram.c"),
                    "-o", "probe.elf", "-lgcc"], cwd=OUT, check=True)
    subprocess.run([sys.executable, "-m", "esptool", "--chip", "esp8266",
                    "elf2image", "--version", "1", "--output", "probe-", "probe.elf"],
                   cwd=OUT, check=True)
    firmware = (OUT / "probe-0x00000.bin").read_bytes()
    image = LoadFirmwareImage("ESP8266", firmware)
    if not 0x40100000 <= image.entrypoint < 0x40108000:
        raise ValueError("Invalid IRAM entry")
    for segment in image.segments:
        start = segment.addr
        end = start + len(segment.data)
        if not (0x40100000 <= start < end <= 0x40108000 or
                0x3ffe9000 <= start < end <= 0x3fff5000):
            raise ValueError("Non-RAM segment")
        print(f"RAM {start:#x}..{end:#x}")
    return firmware


def run(port, firmware):
    # ROM download protocol only. No flasher stub and no flash writes.
    with esptool.detect_chip(port=port, baud=115200) as esp:
        if esp.CHIP_NAME != "ESP8266":
            raise ValueError(f"Expected ESP8266, got {esp.CHIP_NAME}")
        try:
            esptool.load_ram(esp, firmware)
            serial = esp._port  # esptool 5 exposes the port name but no raw UART reader
            serial.timeout = 0.2
            deadline = time.monotonic() + 14
            log = bytearray()
            while time.monotonic() < deadline and len(log) < 8192:
                log.extend(serial.read(128))
                if b"BIRCHVM OK" in log or b"BIRCHVM ERROR" in log:
                    break
            (OUT / "uart.log").write_bytes(log)
            print(log.decode("ascii", "replace"))
            if b"BIRCHVM OK" not in log:
                raise RuntimeError("Probe did not complete successfully")
        finally:
            esp.hard_reset()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image", type=Path)
    parser.add_argument("--gcc", default="xtensa-lx106-elf-gcc")
    parser.add_argument("--port", help="Reset board and execute from RAM")
    options = parser.parse_args()
    binary = build(options.image.resolve(), options.gcc)
    if options.port:
        run(options.port, binary)
