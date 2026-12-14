"""Upload one simulated BirchVM application to a USB-paired ESP8266."""
import argparse
import hashlib
import hmac
import ipaddress
import os
from pathlib import Path
import socket
import subprocess
import tempfile

from firmware import LOCAL, ROOT

PORT = 8267


def receive(stream, count):
    data = bytearray()
    while len(data) < count:
        block = stream.recv(count - len(data))
        if not block:
            raise OSError("ESP8266 closed the OTA connection")
        data.extend(block)
    return bytes(data)


def transfer(stream, key, image):
    def tag(data):
        return hmac.digest(key, data, "sha256")

    client = os.urandom(16)
    stream.sendall(client)
    nonce = client + receive(stream, 16)
    if not hmac.compare_digest(receive(stream, 32), tag(b"B" + nonce)):
        raise ValueError("Board authentication failed. Check the IP and USB pairing.")
    packet = len(image).to_bytes(2, "big") + image
    signature = tag(b"U" + nonce + packet)
    stream.sendall(packet + signature)
    result = receive(stream, 1)
    if not hmac.compare_digest(receive(stream, 32), tag(b"R" + signature + result)):
        raise ValueError("Invalid OTA receipt")
    if result not in (b"K", b"S"):
        raise ValueError("Board rejected the application or could not commit it")
    return "activated" if result == b"K" else "already active"


def upload(path, host):
    key_path = LOCAL / "ota.key"
    if not key_path.is_file() or key_path.stat().st_size != 32:
        raise ValueError("First run flash -Papp=Web -Pwifi=ota -Pport=COM3 over USB")
    address = ipaddress.IPv4Address(host or (LOCAL / "ota.host").read_text().strip())
    if not address.is_private or address.is_multicast or address.is_unspecified:
        raise ValueError("Use the local IPv4 address of the paired board")
    image = path.read_bytes()
    if not 17 <= len(image) <= 4112 or image[10] & 0x60:
        raise ValueError("OTA requires a BVM1 application without embedded network settings")
    with tempfile.TemporaryDirectory() as folder:
        snapshot = Path(folder) / "app.bvm"
        snapshot.write_bytes(image)
        subprocess.run(["cargo", "run", "--quiet", "--locked", "--", "simulate", snapshot],
                       cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
    with socket.create_connection((str(address), PORT), timeout=30) as stream:
        result = transfer(stream, key_path.read_bytes(), image)
    print(f"OTA {result}: {path.name}, {len(image)} bytes, "
          f"app {hashlib.sha256(image).hexdigest()[:16]} on {address}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image", type=Path)
    parser.add_argument("--host")
    options = parser.parse_args()
    try:
        upload(options.image, options.host)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        raise SystemExit(f"OTA failed: {error}") from None
