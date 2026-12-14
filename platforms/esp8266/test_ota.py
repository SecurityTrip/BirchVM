"""Exercise the uploader against a deterministic, fragmented in-memory peer."""
import hmac
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import ota

KEY = bytes(range(32))
IMAGE = b"BVM1" + bytes(35)


def mac(data):
    return hmac.digest(KEY, data, "sha256")


class Peer:
    def __init__(self, result=b"K", wrong_board=False, corrupt=False):
        self.result = result
        self.wrong_board = wrong_board
        self.corrupt = corrupt
        self.buffer = b""
        self.nonce = None
        self.uploaded = None

    def sendall(self, packet):
        if self.nonce is None:
            challenge = bytes(range(16))
            self.nonce = packet + challenge
            self.buffer = challenge + (bytes(32) if self.wrong_board else mac(b"B" + self.nonce))
            return
        data, signature = packet[:-32], packet[-32:]
        if (signature != mac(b"U" + self.nonce + data) or
                int.from_bytes(data[:2], "big") != len(data) - 2):
            raise AssertionError("Invalid upload packet")
        self.uploaded = data[2:]
        receipt = mac(b"R" + signature + self.result)
        self.buffer = self.result + (bytes(32) if self.corrupt else receipt)

    def recv(self, size):
        size = min(size, 3)
        fragment, self.buffer = self.buffer[:size], self.buffer[size:]
        return fragment


class OtaTests(unittest.TestCase):
    def test_fragmented_upload_and_skip(self):
        for status, expected in [(b"K", "activated"), (b"S", "already active")]:
            peer = Peer(status)
            self.assertEqual(ota.transfer(peer, KEY, IMAGE), expected)
            self.assertEqual(peer.uploaded, IMAGE)

    def test_wrong_board_gets_no_application(self):
        peer = Peer(wrong_board=True)
        with self.assertRaisesRegex(ValueError, "authentication"):
            ota.transfer(peer, KEY, IMAGE)
        self.assertIsNone(peer.uploaded)

    def test_rejection_and_corrupt_receipt(self):
        for peer, reason in [(Peer(b"E"), "rejected"), (Peer(corrupt=True), "receipt")]:
            with self.assertRaisesRegex(ValueError, reason):
                ota.transfer(peer, KEY, IMAGE)

    def test_incomplete_response(self):
        with self.assertRaises(OSError):
            ota.receive(Peer(), 16)

    def test_invalid_images_never_connect(self):
        with tempfile.TemporaryDirectory() as folder, patch.object(ota, "LOCAL", Path(folder)), \
                patch.object(ota.socket, "create_connection") as connect:
            (ota.LOCAL / "ota.key").write_bytes(KEY)
            path = ota.LOCAL / "app.bvm"
            for data in (bytes(16), bytes(4113), bytes(10) + b"\x60" + bytes(18)):
                path.write_bytes(data)
                with self.assertRaises(ValueError):
                    ota.upload(path, "192.168.10.1")
            connect.assert_not_called()


if __name__ == "__main__":
    unittest.main()
