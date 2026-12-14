"""Verify the LCD demo's simulated PCF8574 writes with no hardware attached."""
from pathlib import Path
import re
import subprocess


def events_for(app):
    root = Path(__file__).resolve().parents[1]
    image = root / f"examples/blink/build/{app}.bvm"
    result = subprocess.run(
        ["cargo", "run", "--quiet", "--locked", "--", "simulate", image],
        cwd=root, check=True, capture_output=True, text=True,
    )
    return [tuple(map(int, row)) for row in re.findall(
        r"(\d+) ms I2C\[(\d+)\]=(\d+)", result.stdout
    )]


def main():
    # HD44780 reset sequence followed by two nibbles per instruction or character.
    nibbles = [(100, 0x38), (105, 0x38), (106, 0x38), (107, 0x28)]
    for mode, data in [(8, [0x28, 8, 1, 6, 12]), (9, b"Hello, BirchVM!"),
                       (8, [0xC0]), (9, b"ESP8266  I2C OK")]:
        for value in data:
            ms = 107 if mode == 8 and value in (0x28, 8, 1) else 110
            nibbles.extend([(ms, (value & 240) | mode), (ms, ((value & 15) << 4) | mode)])
    expected = [(ms, 0x27, value) for ms, base in nibbles for value in (base, base | 4, base)]
    events = events_for("Lcd")
    if events != expected:
        raise SystemExit(f"Unexpected LCD transaction sequence: {events}")
    print(f"Verified {len(expected)} LCD writes")

    # The control demo starts with the same four reset nibbles and five commands.
    controls = expected[:42] + [(110, 0x27, 0), (110, 0x27, 8)]

    def send(ms, mode, values):
        for byte in values:
            for n in (byte >> 4, byte & 15):
                base = (n << 4) | mode
                controls.extend((ms, 0x27, v) for v in (base, base | 4, base))

    send(110, 8, [8, 12, 14, 15])
    send(110, 9, b"-2147483648")
    send(610, 8, [14, 12, 0x18])
    send(910, 8, [0x1C, 1])
    send(913, 8, [0x40])
    send(913, 9, [0, 10, 31, 31, 14, 4, 0, 0])
    send(913, 8, [2])
    send(916, 9, [0])
    send(916, 8, [0xC0])
    for digit in range(4):
        send(916 + digit * 500, 9, [48 + digit])
    events = events_for("LcdControls")
    if events != controls:
        raise SystemExit(f"Unexpected control transaction sequence: {events}")
    print(f"Verified {len(controls)} control writes")

    controls = expected[:42]
    send(110, 9, b"5! = 120")
    send(110, 8, [0xC0])
    send(110, 9, b"fib(8) = 21")
    if events_for("Calls") != controls:
        raise SystemExit("Nested function results did not reach both LCD rows")
    print("Verified recursive results and shared LCD state")

    controls = expected[:42]
    send(110, 9, b"Sum(3) = 42")
    send(110, 8, [0xC0])
    send(110, 9, b"Byte[1] = -7")
    if events_for("Values") != controls:
        raise SystemExit("Array results and dynamic strings did not reach both LCD rows")
    print("Verified IntArray, signed ByteArray and dynamic LCD strings")

    controls = expected[:42]
    send(110, 9, b"Count: 100")
    send(110, 8, [0xC0])
    send(110, 9, b"GC: 7 Live: 2")
    if events_for("Objects") != controls:
        raise SystemExit("Unexpected counter or GC counters after cyclic allocation")
    print("Verified 100 increments and collection of 100 unreachable cycles")

    for app, first, second in [
        ("Hardware", b"Flash: -1", b"I2C OK  PWM 25%"),
        ("Loopback", b"SPI loopback", b"Modes: 4/4"),
    ]:
        controls = expected[:42]
        send(110, 9, first)
        send(110, 8, [0xC0])
        send(110, 9, second)
        if events_for(app) != controls:
            raise SystemExit(f"Unexpected {app} output on the simulated LCD")
        print(f"Verified {app} LCD output")


if __name__ == "__main__":
    main()
