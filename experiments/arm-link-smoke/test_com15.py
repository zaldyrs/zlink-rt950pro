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
