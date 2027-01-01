import unittest

from room_object_review import contains, picture


class RoomObjectReviewTests(unittest.TestCase):
    def test_tile_palette_planes_and_flips(self):
        data = bytearray(65536 + 512)
        # Color 9 uses planes 0 and 3 in SNES 4bpp format.
        data[0] = data[17] = 128
        data[65536 + 2 * (16 + 9)] = 31
        for flags, point in [(0, (0, 0)), (0x4000, (7, 0)),
                             (0x8000, (0, 7)), (0xc000, (7, 7))]:
            with self.subTest(flags=flags):
                image = picture([(3, 3, flags | 0x400)], data, 0)
                self.assertEqual(image.getpixel(point), (255, 0, 0, 255))
                self.assertEqual(image.getchannel("A").histogram()[0], 63)

    def test_pattern_requires_aligned_words_in_the_same_row(self):
        pattern = [(3, 4, 1), (4, 4, 2)]
        for offset, expected in [(124, True), (125, False), (126, False), (128, True)]:
            tilemap = bytearray(8192)
            tilemap[offset:offset + 4] = bytes([1, 0, 2, 0])
            self.assertEqual(contains(pattern, tilemap), expected)


if __name__ == "__main__":
    unittest.main()
