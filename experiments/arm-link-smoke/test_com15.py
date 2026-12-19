import os
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock, patch
import check_com15 as check


class PortTests(unittest.TestCase):
    def test_only_open_read_and_close(self):
        api = Mock(spec=["CreateFileW", "CloseHandle"])
        api.CreateFileW.return_value = 17
        check.probe(api)
        api.CreateFileW.assert_called_once_with(r"\\.\COM15", 0x80000000, 0, None, 3, 0, None)
        api.CloseHandle.assert_called_once_with(17)

    def test_adapter_filter(self):
        ok = SimpleNamespace(device="COM15", vid=0x1a86, pid=0x7523)
        check.require_adapter([ok])
        for ports in ([], [ok, ok], [SimpleNamespace(device="COM15", vid=1, pid=2)]):
            with self.assertRaises(ValueError):
                check.require_adapter(ports)

    def test_invalid_package(self):
        with self.assertRaises(ValueError):
            check.verify_file(Path(__file__))

    @unittest.skipUnless(os.name == "nt", "native Windows only")
    def test_native_bindings_and_access_denied(self):
        check.windows_api()
        api = Mock()
        api.CreateFileW.return_value = check.ctypes.c_void_p(-1).value
        with patch.object(check.ctypes, "get_last_error", return_value=5):
            with self.assertRaises(OSError) as err:
                check.probe(api)
        self.assertEqual(err.exception.winerror, 5)
        api.CloseHandle.assert_not_called()


class IdentityTests(unittest.TestCase):
    uid = bytes(range(12))

    def port(self, uid, locked=False, stale=False, wrong_version=False):
        port = Mock()
        buf = bytearray()
        version = b"\x060.9.10"
        def send(data):
            request = check.unpack(data[1:-1])
            kind, seq = request[:2]
            self.assertIn(kind, (1,2))
            if kind == 1:
                self.assertEqual(request[2:11], bytes([1])+bytes(8))
                payload = bytes([1,240,int(not locked)]) + version + b"\x01\x00"
            else:
                self.assertEqual(len(request),2)
                payload = (b"\x01x" if wrong_version else version)+bytes(8)+b"\x03ABC\x01"+uid
            if stale:
                seq ^= 1
            buf.extend(check.wire(bytes([kind|128,seq,0])+payload))
            return len(data)
        def read(n):
            result = bytes(buf[:3])
            del buf[:3]
            return result
        port.write.side_effect = send
        port.read.side_effect = read
        return port

    def test_uid_format_and_invalid_values(self):
        self.assertEqual(check.expected_uid("000G4 0R40M 30E20 9185G"), self.uid)
        for value in ("", "0"*20, "I"*20, "Z"*20, "Y"*19+"1"):
            with self.assertRaises(ValueError):
                check.expected_uid(value)

    def test_match_and_mismatch(self):
        for uid, match in [(self.uid,True), (self.uid[::-1],False)]:
            port = self.port(uid)
            self.assertEqual(check.identify(port,self.uid), match)
            self.assertEqual(port.write.call_count, 2)

    def test_no_info_if_locked(self):
        port = self.port(self.uid, locked=True)
        with self.assertRaisesRegex(ValueError,"locked"):
            check.identify(port,self.uid)
        self.assertEqual(port.write.call_count,1)

    def test_reject_invalid_identity(self):
        for uid in (b"", bytes(12), b"\xff"*12, self.uid[:-1]):
            with self.assertRaises(ValueError):
                check.identify(self.port(uid),self.uid)
        with self.assertRaises(ValueError):
            check.identify(self.port(self.uid,wrong_version=True),self.uid)

    def test_reject_stale_or_corrupt(self):
        for stale in (True,False):
            port = self.port(self.uid,stale=True)
            if not stale:
                port.read.side_effect = None
                port.read.return_value = b"\x03\x81\x11\x00"
            with patch.object(check.time, "monotonic", side_effect=[0]*20+[3]):
                with self.assertRaisesRegex(ValueError, "No matching" if stale else "Invalid serial"):
                    check.identify(port,self.uid)

    def test_crc_vector(self):
        self.assertEqual(check.binascii.crc_hqx(b"123456789",65535),0x29b1)
        self.assertIsNone(check.unpack(b"\x05bad"))
