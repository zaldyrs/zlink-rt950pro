import hashlib
import importlib.util
import json
import pathlib
import tempfile
import unittest

path = pathlib.Path(__file__).resolve().parent / "verify_boot_logo.py"
spec = importlib.util.spec_from_file_location("verify_boot_logo", path)
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)


class BootLogoEvidenceTests(unittest.TestCase):
    def files(self):
        directory = tempfile.TemporaryDirectory()
        root = pathlib.Path(directory.name)
        source = root / "source.png"
        prepared = root / "logo.rgb565"
        manifest = root / "logo.json"
        source.write_bytes(b"source")
        prepared.write_bytes(bytes([0x5a]) * checker.BYTES)
        record = {
            "schema": 1,
            "source": {"sha256": hashlib.sha256(source.read_bytes()).hexdigest()},
            "target": {
                "width": checker.WIDTH,
                "height": checker.HEIGHT,
                "pixel_format": "RGB565_BE",
                "fit": "contain",
                "bytes": checker.BYTES,
                "sha256": hashlib.sha256(prepared.read_bytes()).hexdigest(),
            },
        }
        manifest.write_text(json.dumps(record), encoding="utf-8")
        return directory, source, prepared, manifest

    def test_valid_evidence(self):
        directory, source, prepared, manifest = self.files()
        with directory:
            self.assertEqual(checker.verify(source, prepared, manifest)["schema"], 1)

    def test_digest_geometry_and_contract_mutations_reject(self):
        for mutation in ("source", "prepared", "width", "format", "fit", "bytes", "json"):
            with self.subTest(mutation=mutation):
                directory, source, prepared, manifest = self.files()
                with directory:
                    if mutation == "source":
                        source.write_bytes(b"changed")
                    elif mutation == "prepared":
                        prepared.write_bytes(prepared.read_bytes()[:-1])
                    elif mutation == "json":
                        manifest.write_text("{", encoding="utf-8")
                    else:
                        record = json.loads(manifest.read_text(encoding="utf-8"))
                        if mutation == "width":
                            record["target"]["width"] = 239
                        elif mutation == "format":
                            record["target"]["pixel_format"] = "RGB565_LE"
                        elif mutation == "fit":
                            record["target"]["fit"] = "cover"
                        else:
                            record["target"]["bytes"] -= 2
                        manifest.write_text(json.dumps(record), encoding="utf-8")
                    with self.assertRaises(checker.InvalidLogo):
                        checker.verify(source, prepared, manifest)


if __name__ == "__main__":
    unittest.main()
