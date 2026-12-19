import unittest
from verify_reference_layout import ELF, inspect
from extract_guarded import extract_guarded, report

REQUIRES_REFERENCE_ELF = "requires generated ARM reference-layout ELF"

@unittest.skipUnless(ELF.is_file(), REQUIRES_REFERENCE_ELF)
class GuardedExtractionTests(unittest.TestCase):
    def test_real_elf_keeps_guards_and_cannot_pass_preflight(self):
        data=ELF.read_bytes()
        result=report(data)
        self.assertFalse(result["flash_authorized"])
        self.assertTrue(result["invalid_tags_preserved"])
        self.assertGreater(result["bytes"],2048)
    def test_mutated_tag_rejected(self):
        data=ELF.read_bytes(); s=inspect(data)[b".invalid_tag_b"]
        bad=bytearray(data);bad[s[4]]=1
        with self.assertRaises(ValueError): extract_guarded(bytes(bad))
