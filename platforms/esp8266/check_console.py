"""Confirm UART0 echo and the Console example's ADC and input fields."""
import argparse
import re
import time

import serial


def check(port):
    device = serial.Serial(port=None, baudrate=115200, timeout=0.1, write_timeout=1)
    device.dtr = device.rts = False
    device.port = port
    with device:
        device.reset_input_buffer()
        deadline = time.monotonic() + 15
        for byte in (0x5A, 0x00, 0xFF):
            packet = bytearray()
            while time.monotonic() < deadline:
                packet.extend(device.read(1))
                if re.fullmatch(rb"IO[\x00-\x03].[\x00\x01]\?", packet[-6:], re.S):
                    break
            else:
                raise SystemExit("No Console frame. Run the Console example first.")
            adc = int.from_bytes(packet[-4:-2], "big")
            device.write(bytes([byte]))
            if device.read(2) != bytes([33, byte]):
                raise SystemExit("Unexpected UART echo")
            print(f"UART echo {byte:#04x}, raw A0={adc}, GPIO2={packet[-2]}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", required=True)
    check(parser.parse_args().port)
