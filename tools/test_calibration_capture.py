import importlib.util
import pathlib
import subprocess
import sys
import tempfile
import unittest

path = pathlib.Path(__file__).resolve().parent / "verify_calibration_capture.py"
spec = importlib.util.spec_from_file_location("verify_calibration_capture", path)
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)


class CalibrationCaptureTests(unittest.TestCase):
    def test_matching_nonblank_data(self):
        data = bytes(range(256)) * 16
        self.assertIsNone(checker.check_captures(data, data))

    def test_blank_wrong_size_and_mismatch_are_rejected(self):
        data = bytes(range(256)) * 16
        for first, second in [(bytes(4096), bytes(4096)), (bytes([255]) * 4096, bytes([255]) * 4096),
                              (data[:-1], data[:-1]), (data + b"x", data + b"x"),
                              (data, data[:-1] + b"x")]:
            with self.subTest(length=len(first)):
                with self.assertRaises(checker.InvalidCapture):
                    checker.check_captures(first, second)

    def test_same_file_is_rejected_by_cli(self):
        with tempfile.TemporaryDirectory() as directory:
            file = pathlib.Path(directory) / "synthetic.bin"
            file.write_bytes(bytes(range(256)) * 16)
            result = subprocess.run([sys.executable, "-B", str(path), str(file), str(file)],
                                    capture_output=True, text=True, check=False)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("two distinct files", result.stderr)

    def test_distinct_matching_files_are_not_modified(self):
        with tempfile.TemporaryDirectory() as directory:
            first = pathlib.Path(directory) / "first.bin"
            second = pathlib.Path(directory) / "second.bin"
            data = bytes(range(256)) * 16
            first.write_bytes(data)
            second.write_bytes(data)
            result = subprocess.run([sys.executable, "-B", str(path), str(first), str(second)],
                                    capture_output=True, text=True, check=False)
            self.assertEqual(result.returncode, 0)
            self.assertEqual(first.read_bytes(), data)
            self.assertEqual(second.read_bytes(), data)


if __name__ == "__main__":
    unittest.main()
