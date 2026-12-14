"""Verify the LCD demo's simulated PCF8574 writes with no hardware attached."""
from pathlib import Path
import re
import subprocess


def main():
    root = Path(__file__).resolve().parents[1]
    image = root / "examples/blink/build/Lcd.bvm"
    result = subprocess.run(
        ["cargo", "run", "--quiet", "--locked", "--", "simulate", image],
        cwd=root, check=True, capture_output=True, text=True,
    )
    events = [tuple(map(int, row)) for row in re.findall(
        r"(\d+) ms I2C\[(\d+)\]=(\d+)", result.stdout
    )]
    # HD44780 reset sequence followed by two nibbles per instruction or character.
    nibbles = [(100, 0x38), (105, 0x38), (106, 0x38), (107, 0x28)]
    for mode, data in [(8, [0x28, 8, 1, 6, 12]), (9, b"BirchVM")]:
        for value in data:
            ms = 107 if mode == 8 and value in (0x28, 8, 1) else 110
            nibbles.extend([(ms, (value & 240) | mode), (ms, ((value & 15) << 4) | mode)])
    expected = [(ms, 0x27, value) for ms, base in nibbles for value in (base, base | 4, base)]
    if events != expected:
        raise SystemExit(f"Unexpected LCD transaction sequence: {events}")
    print(f"Verified {len(expected)} LCD writes")


if __name__ == "__main__":
    main()
