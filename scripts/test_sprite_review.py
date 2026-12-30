"""Tests for the local sprite identification sheet."""

import unittest

import sprite_review as review


class SpriteReviewTests(unittest.TestCase):
    def test_palette_rows(self):
        rows = [row for _, _, row in review.catalog()]
        self.assertEqual(len(rows), 55)
        colors = [0] * 128
        colors[81:88] = rows[3].colors

        def matches(used):
            return review.matching_names(rows, tuple(colors), 5, used)

        self.assertEqual(matches({1, 7}), ["Green & Gold"])
        self.assertEqual(matches(set()), [])
        self.assertEqual(matches({1, 9}), [])
        colors[87] ^= 1
        self.assertEqual(matches({1}), [])

    def test_shared_world_colors_report_both_rows(self):
        rows = [row for group, _, row in review.catalog() if group == "MainPalette"]
        colors = [0] * 128
        colors[65:80] = rows[3].colors
        self.assertEqual(
            review.matching_names(rows, tuple(colors), 4, {1, 15}),
            ["Light · Violet & Leaf", "Dark · Violet & Leaf"],
        )

    def test_flute_boy_poses(self):
        frames, labels = review.read_frames("FLUTE_BOY_DRAW_FRAMES", 4)
        self.assertEqual(
            [[labels[part] for part in frame] for frame in frames[:2]],
            [
                ["Instrument or sleeve", "Body", "Head", "Body"],
                ["Instrument or sleeve", "Alternate foot", "Head", "Body"],
            ],
        )
        self.assertEqual(frames[:2], frames[2:])
        self.assertEqual(frames[0][0], (-1, -1, 0xBE, 10, 8))
        self.assertEqual(frames[0][1], frames[0][3])
        self.assertEqual(frames[1][1], (0, 8, 0xBF, 10, 8))

    def test_unnamed_frames_still_work(self):
        frames, labels = review.read_frames("FLUTE_AARDVARK_DRAW_FRAMES", 2)
        self.assertEqual(len(frames), 4)
        self.assertEqual(labels, {})

    def test_frame_dimensions(self):
        for actor, width, count in [
            ("BLIND", 7, 15),
            ("EVIL_BARRIER", 9, 5),
            ("UNCLE", 6, 8),
            ("STALFOS", 3, 12),
            ("KIKI", 2, 16),
        ]:
            table = actor + "_DRAW_FRAMES" + ("1" if actor == "KIKI" else "")
            frames, _ = review.read_frames(table, width)
            self.assertEqual(len(frames), count)
        with self.assertRaises(ValueError):
            review.read_frames("UNCLE_DRAW_FRAMES", 3)

    def test_variable_width_layout_without_capture(self):
        table = "HINOX_DRAW_FRAMES"
        frames, labels = review.read_frames(table)
        self.assertEqual(
            [len(f) for f in frames], [4] * 4 + [3] * 4 + [5] * 2 + [4] * 2
        )
        layout = review.review_data(table, frames, labels)
        self.assertIsNone(layout["matched"])
        for part in layout["parts"]:
            self.assertIsNone(part["palette"])
            self.assertEqual(part["pixels"], [])

    def test_all_table_layouts_preserve_order_and_repeated_parts(self):
        for name, match in review.animation_tables():
            with self.subTest(table=name):
                frames, labels = review.parse_animation(match)
                layout = review.review_data(name, frames, labels)
                parts = {
                    p["id"]: (p["x"], p["y"], int(p["tile"], 16), p["mask"], p["size"])
                    for p in layout["parts"]
                }
                self.assertEqual(
                    [
                        [parts[key] for key in layout["poses"][pose]]
                        for pose in layout["sequence"]
                    ],
                    frames,
                )

    @unittest.skipUnless(
        (review.SEEDS / "iter-294000.bin").exists(), "requires full ledger seed"
    )
    def test_match_later_hinox_frame(self):
        name = "HINOX_DRAW_FRAMES"
        result = review.review_data(
            name, *review.read_frames(name), review.SEEDS / "iter-294000.bin", 23, 7
        )
        self.assertEqual(result["matched"], 7)
        self.assertEqual(len(result["poses"][result["sequence"][7]]), 3)
        self.assertTrue(any(any(p["pixels"]) for p in result["parts"]))

    def test_requires_matching_visible_oam(self):
        frame = [(0, 0, 5, 0, 8), (1, -1, 6, 0x40, 16)]
        oam = bytearray(544)
        oam[:8] = bytes([10, 10, 5, 1, 11, 9, 6, 0x41])
        oam[512] = 8
        self.assertEqual(review.match_oam(oam, 0, frame), 1)
        for index in (4, 5, 6, 7, 512):
            invalid = oam.copy()
            invalid[index] ^= 1
            with self.assertRaises(ValueError):
                review.match_oam(invalid, 0, frame)
        oam[1], oam[5] = 240, 239
        with self.assertRaises(ValueError):
            review.match_oam(oam, 0, frame)

    @unittest.skipUnless(
        (review.SEEDS / "iter-474000.bin").exists(), "requires full ledger seed"
    )
    def test_grove_snapshot(self):
        result = review.build_review(
            "FLUTE_BOY_DRAW_FRAMES", 4, review.SEEDS / "iter-474000.bin", 116
        )
        self.assertEqual(result["sequence"], [0, 1, 0, 1])
        self.assertEqual(result["poses"], [list("ABCB"), list("ADCB")])
        for part in result["parts"]:
            self.assertEqual(part["paletteNames"], ["Green & Gold"])
            self.assertEqual((part["pack"], part["palette"]), (78, 5))
            self.assertEqual(len(part["pixels"]), part["size"] ** 2)
            self.assertIn(None, part["pixels"])
            self.assertTrue(any(part["pixels"]))


if __name__ == "__main__":
    unittest.main()
