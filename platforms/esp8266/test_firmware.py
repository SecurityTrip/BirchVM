"""Offline checks for the Flash installer. No serial port or SDK required."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import MagicMock, patch

import firmware


class InstallTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        for key, value in (("LOCAL", self.root), ("OUT", self.root), ("SIZE", 8)):
            setting = patch.object(firmware, key, value)
            setting.start()
            self.addCleanup(setting.stop)
        self.tool = MagicMock()
        modules = patch.dict("sys.modules", {"esptool": self.tool})
        modules.start()
        self.addCleanup(modules.stop)
        self.rom = self.tool.detect_chip.return_value.__enter__.return_value
        self.rom.CHIP_NAME = "ESP8266"
        self.rom.read_mac.return_value = bytes.fromhex("010203040506")
        self.esp = self.tool.run_stub.return_value
        self.esp.flash_id.return_value = 0x164020
        self.esp._port.read.return_value = b"BIRCHVM FLASH abc\r\nBIRCHVM OK\r\n"
        self.tool.read_flash.return_value = b"original"

    def install(self):
        firmware.install("test", b"firmware", "abc")

    def test_backup_before_upload_and_reuse(self):
        self.install()
        self.install()
        self.tool.read_flash.assert_called_once()
        self.assertEqual(self.tool.verify_flash.call_count, 3)
        self.assertEqual(self.tool.write_flash.call_count, 2)
        self.assertEqual(self.esp.hard_reset.call_count, 2)
        (self.root / "backups/010203040506.bin").write_bytes(b"tampered")
        with self.assertRaises(ValueError):
            self.install()
        self.assertEqual(self.tool.write_flash.call_count, 2)

    def test_wrong_board_or_size(self):
        self.esp.flash_id.return_value = 0x154020
        with self.assertRaises(ValueError):
            self.install()
        self.esp.flash_id.return_value = 0x164020
        (self.root / "board.txt").write_text("different")
        with self.assertRaises(ValueError):
            self.install()
        self.tool.write_flash.assert_not_called()

    def test_unchanged_flash_and_binary_boot_prefix(self):
        import hashlib
        self.esp.flash_md5sum.return_value = hashlib.md5(b"firmware", usedforsecurity=False).hexdigest()
        self.esp._port.read.return_value = b"\xff\x00" + self.esp._port.read.return_value
        self.install()
        self.tool.write_flash.assert_not_called()
        self.esp.hard_reset.assert_called_once()

    def test_serial_error_before_flash(self):
        self.tool.detect_chip.side_effect = OSError("Cannot configure port")
        with self.assertRaisesRegex(SystemExit, "Flash was not modified"):
            self.install()
        self.tool.write_flash.assert_not_called()

    def test_backup_failure(self):
        self.tool.verify_flash.side_effect = ValueError()
        with self.assertRaises(ValueError):
            self.install()
        self.tool.write_flash.assert_not_called()
        self.esp.hard_reset.assert_called_once()

    def test_runtime_failure(self):
        self.esp._port.read.return_value = b"BIRCHVM FLASH abc\r\nBIRCHVM ERROR\r\n"
        with self.assertRaises(RuntimeError):
            self.install()

    def test_network_config(self):
        path = self.root / "network.json"
        path.write_text('{"ssid":"demo","key":"12345678","ip":"192.168.1.2","port":9000}')
        self.assertIn("network_ip[]={192,168,1,2}", firmware.network_config())
        path.write_text('{"ip":"127.0.0.1","port":65536}')
        with self.assertRaises(ValueError):
            firmware.network_config()

    def test_wifi_frame(self):
        frame = firmware.wifi_frame("ap", "test1234")
        self.assertEqual(frame, b"BW\x02\x08aptest1234")
        for name, key in [("", "test1234"), ("a", "short"), ("a" * 33, "test1234"),
                          ("a", "K" * 64), ("a\0b", "test1234")]:
            with self.assertRaises(ValueError):
                firmware.wifi_frame(name, key)

    def test_wifi_only_after_matching_request(self):
        (self.root / "board.txt").write_text("010203040506")
        serial = self.esp._port
        serial.read.side_effect = [
            b"BIRCHVM FLASH abc\r\nWIFI CONFIG wrong\r\n",
            b"WIFI CONFIG a", b"bc\r\n", b"WIFI CONFIG abc\r\n",
            b"WIFI CONNECTED IP=192.0.2.1 RSSI=-60 dBm\r\nBIRCHVM OK\r\n",
        ]
        frame = firmware.wifi_frame("ap", "test1234")
        firmware.install("test", b"firmware", "abc", frame)
        serial.write.assert_called_once_with(frame)
        self.assertNotIn(b"test1234", (self.root / "boot.log").read_bytes())

    def test_offline_is_not_success(self):
        (self.root / "board.txt").write_text("010203040506")
        self.esp._port.read.return_value = b"BIRCHVM FLASH abc\r\nWIFI OFFLINE\r\nBIRCHVM OK\r\n"
        with self.assertRaises(SystemExit):
            firmware.install("test", b"firmware", "abc", b"test")
        self.esp._port.write.assert_not_called()

    def test_autowifi_requires_storage_ack(self):
        (self.root / "board.txt").write_text("010203040506")
        frame = firmware.wifi_frame("ap", "test1234")
        serial = self.esp._port
        for marker in (b"ERROR", b"RESTORED", b"SAVED"):
            serial.read.return_value = (
                b"BIRCHVM FLASH abc\r\nWIFI CONFIG abc\r\nWIFI PROFILE " + marker +
                b"\r\nWIFI CONNECTED IP=192.0.2.1\r\nBIRCHVM OK\r\n")
            if marker == b"SAVED":
                firmware.install("test", b"firmware", "abc", frame, "save")
            else:
                with self.assertRaisesRegex(SystemExit, "storage"):
                    firmware.install("test", b"firmware", "abc", frame, "save")

    def test_forget_requires_erase_ack_without_lease(self):
        (self.root / "board.txt").write_text("010203040506")
        serial = self.esp._port
        banner = b"BIRCHVM FLASH abc\r\nWIFI CONFIG abc\r\n"
        serial.read.return_value = banner + b"WIFI PROFILE ERASED\r\nBIRCHVM OK\r\n"
        firmware.install("test", b"firmware", "abc", b"BF\0\0", "forget")
        serial.write.assert_called_once_with(b"BF\0\0")
        serial.read.return_value = banner + b"BIRCHVM OK\r\n"
        with self.assertRaisesRegex(SystemExit, "removal"):
            firmware.install("test", b"firmware", "abc", b"BF\0\0", "forget")

    def test_pairing_rotates_key_only_after_confirmed_startup(self):
        (self.root / "board.txt").write_text("010203040506")
        key = self.root / "ota.key"
        key.write_bytes(b"old")
        serial = self.esp._port
        banner = (b"BIRCHVM FLASH abc\r\nWIFI CONFIG abc\r\nWIFI PROFILE SAVED\r\n"
                  b"WIFI CONNECTED IP=192.0.2.1 RSSI=-60 dBm\r\n")
        frame = firmware.wifi_frame("ap", "test1234")
        with patch.object(firmware, "local_wifi", return_value=frame):
            serial.read.return_value = banner + b"BIRCHVM OK\r\n"
            with self.assertRaisesRegex(SystemExit, "OTA service"):
                firmware.provision_ota("test", b"firmware", "abc")
            self.assertEqual(key.read_bytes(), b"old")
            serial.read.return_value = banner + b"OTA READY\r\nBIRCHVM OK\r\n"
            firmware.provision_ota("test", b"firmware", "abc")
        self.assertEqual(key.stat().st_size, 32)
        serial.write.assert_called_with(b"BO" + frame[2:] + key.read_bytes())
        self.assertNotIn(key.read_bytes(), (self.root / "boot.log").read_bytes())
        self.assertEqual((self.root / "ota.host").read_text(), "192.0.2.1")


if __name__ == "__main__":
    unittest.main()
