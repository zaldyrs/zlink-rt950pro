import copy
import unittest

from candidate_review import REQUIRED_MANUAL_GATES, build_review


def evidence():
    return {
        "offline_only": True,
        "flash_authorized": False,
        "invalid_tags_preserved": True,
        "release": "NO-GO",
        "physical_startup": "NOT TESTED",
        "source_commit": "a".join(["a"] * 40),
        "sha256": "b" * 64,
        "transfer_sha256": "c" * 64,
        "btf_sha256": "d" * 64,
        "bytes": 21896,
        "padded_bytes": 22528,
        "btf_bytes": 23552,
        "candidate_board_prepare": "unresolved: stack-pointer alias is used",
        "candidate_clock_handoff": "unresolved: conditional control operation",
        "candidate_native_diagnostic": "unresolved: conditional control operation",
    }


class CandidateReviewTests(unittest.TestCase):
    def test_guarded_evidence_stays_blocked(self):
        result = build_review(evidence())
        self.assertEqual(result["candidate_class"], "guarded_offline_review_only")
        self.assertEqual(result["installation"]["status"], "BLOCKED")
        self.assertFalse(result["installation"]["candidate_is_installable"])
        self.assertFalse(result["installation"]["authorization_present"])
        self.assertEqual(result["installation"]["manual_gates"], list(REQUIRED_MANUAL_GATES))
        self.assertEqual(result["automatic_checks"]["unresolved_whole_path_entries"], [
            "candidate_board_prepare",
            "candidate_clock_handoff",
            "candidate_native_diagnostic",
        ])

    def test_rejects_missing_safeguards_and_bad_package_shape(self):
        for field, value in (
            ("offline_only", False),
            ("flash_authorized", True),
            ("invalid_tags_preserved", False),
            ("release", "GO"),
            ("physical_startup", "PASS"),
            ("source_commit", "not-a-commit"),
            ("sha256", "0" * 63),
            ("padded_bytes", 22527),
            ("btf_bytes", 24576),
            ("candidate_board_prepare", 240),
            ("candidate_clock_handoff", 8),
            ("candidate_native_diagnostic", 960),
        ):
            with self.subTest(field=field):
                mutated = copy.deepcopy(evidence())
                mutated[field] = value
                with self.assertRaises(ValueError):
                    build_review(mutated)


if __name__ == "__main__":
    unittest.main()
