import json
import subprocess
import unittest

from afk_sh import chibi, dots


class FireFox(unittest.TestCase):
    def test_ansi_cycle(self):
        frames, _, fps = chibi.fire_fox()
        self.assertEqual((len(frames), fps), (48, 16))
        self.assertTrue(all(len(frame) == 24 * 24 for frame in frames))
        self.assertEqual(chibi.pet(0, False, 0), chibi.pet(0, False, 3))
        self.assertNotEqual(chibi.pet(0, False, 0), chibi.pet(0, False, .25))
        self.assertEqual(chibi.pet(0, True, 0), chibi.rows("p0:1", 0, 32))

    @unittest.skipUnless(dots.renderer(), "requires afk-render")
    def test_terminal_portrait(self):
        def request(ms):
            return json.dumps(dict(clock=ms, portrait=dict(hero=None, pet=0, evolved=False)))

        data = "".join(request(ms) + "\n" for ms in (0, 250, 3000))
        start, moving, loop = subprocess.check_output(
            [dots.renderer()], input=data.encode(), timeout=10
        ).splitlines()
        self.assertTrue(start.startswith(b"iVBOR"))
        self.assertNotEqual(start, moving)
        self.assertEqual(start, loop)
