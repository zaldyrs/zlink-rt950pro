import unittest
from qualification_report import extract

RUST = "test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out\n"
class Counts(unittest.TestCase):
    def test_counts_all_suites_and_skips(self):
        r = extract(RUST + "test result: ok. 0 passed; 0 failed; 0 ignored;", ["Ran 4 tests in 0.010s\n\nOK (skipped=1)\n"])
        self.assertEqual(r, {"passed": 5, "failed": 0, "skipped": 2, "rust_passed": 2, "python_passed": 3})
    def test_missing_and_failed_log_rejected(self):
        for rust, logs in [("", ["Ran 1 test in 0.1s\nOK\n"]), (RUST, ["truncated"]), (RUST, ["Ran 1 test in 0.1s\nFAILED (failures=1)\n"])]:
            with self.assertRaises(ValueError): extract(rust, logs)
    def test_rust_failure_is_reported(self):
        r = extract("test result: FAILED. 1 passed; 2 failed; 0 ignored;", ["Ran 1 test in 0.01s\nOK\n"])
        self.assertEqual(r["failed"], 2)
    def test_bad_skip_count_rejected(self):
        with self.assertRaises(ValueError): extract(RUST, ["Ran 1 test in 0.1s\nOK (skipped=2)\n"])
if __name__ == "__main__": unittest.main()
