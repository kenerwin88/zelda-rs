import io
import tempfile
import unittest
from pathlib import Path

from compare_frames import FIELDS, RECORD, STREAMS, digests, verify


class FrameComparison(unittest.TestCase):
    def setUp(self):
        root = tempfile.TemporaryDirectory()
        self.addCleanup(root.cleanup)
        self.report = Path(root.name) / "run"
        self.report.mkdir()
        self.cache = Path(root.name) / "cache"
        self.manifest = "\t".join(("start", "end_exclusive", *STREAMS)) + "\n"
        self.data = bytes(2 * RECORD.size)
        for start in (0, 2):
            (self.report / f"{start}.bin").write_bytes(self.data)
            hashes = "\t".join(digests(self.data).values())
            self.manifest += f"{start}\t{start + 2}\t{hashes}\n"
        self.path = self.report / "2.bin"

    def compare(self):
        return verify(io.StringIO(self.manifest), self.report, self.cache)

    def test_each_field_at_first_frame_after_seed(self):
        self.assertEqual(self.compare(), 4)
        for i, field in enumerate(FIELDS):
            with self.subTest(field=field):
                values = [0] * len(FIELDS)
                values[i] = 1
                self.path.write_bytes(RECORD.pack(*values) + bytes(RECORD.size))
                with self.assertRaisesRegex(ValueError, rf"frame 2 .*{field} expected"):
                    self.compare()
                self.assertEqual((self.cache / "2.bin").read_bytes(), self.data)

    def test_multiple_changes_at_last_frame(self):
        self.compare()
        self.path.write_bytes(self.data[:-16] + bytes([1]) * 16)
        with self.assertRaisesRegex(ValueError, "frame 3 .*ppu expected .*rgba expected"):
            self.compare()

    def test_cold_or_corrupted_cache_cannot_authorize_a_mismatch(self):
        self.path.write_bytes(self.data[:-1] + b"x")
        for _ in range(2):
            with self.assertRaisesRegex(ValueError, "rgba\\nno verified frame cache"):
                self.compare()
            (self.cache / "2.bin").write_bytes(self.path.read_bytes())

    def test_missing_short_and_extra_reports(self):
        self.path.unlink()
        with self.assertRaisesRegex(ValueError, "missing"):
            self.compare()
        self.path.write_bytes(self.data[:-1])
        with self.assertRaisesRegex(ValueError, "expected 96 bytes"):
            self.compare()
        self.path.write_bytes(self.data)
        (self.report / "4.bin").touch()
        with self.assertRaisesRegex(ValueError, "extra files"):
            self.compare()


if __name__ == "__main__":
    unittest.main()
