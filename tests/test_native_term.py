"""The terminal drawing code of the Rust `afk` (cli/src/term/) against the
afk_sh modules it ports. `afk __art` answers one JSON call per line; every
case runs on both sides with the same clock and arguments."""

import itertools
import json
import random
import subprocess
import unittest
from unittest import mock

from tests.test_native_cli import ROOT, RUST


def plain(x):
    return json.loads(json.dumps(x))


class Art:
    """One `afk __art` process for a whole test class."""

    def __init__(self):
        self.p = subprocess.Popen(
            [str(RUST), "__art"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, cwd=ROOT,
            text=True, encoding="utf8",
        )

    def __call__(self, f, *a):
        self.p.stdin.write(json.dumps({"f": f, "a": list(a)}, ensure_ascii=False) + "\n")
        self.p.stdin.flush()
        out = json.loads(self.p.stdout.readline())
        if "error" in out:
            raise AssertionError(f"{f}{a}: {out['error']}")
        return out["ok"]

    def close(self):
        self.p.stdin.close()
        self.p.wait(10)


@unittest.skipUnless(RUST.is_file(), "cargo build --release --manifest-path cli/Cargo.toml")
class Term(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.art = Art()

    @classmethod
    def tearDownClass(cls):
        cls.art.close()

    def same(self, f, py, *a):
        rs = self.art(f, *a)
        self.assertEqual(plain(py), rs, f"{f}{tuple(a)}")

    def test_chibi(self):
        from afk_sh import chibi, engine

        for h in range(len(engine.HERO)):
            for skin in (None, 2*h, 2*h+1):
                for t, size in ((0, 32), (0.49, 16), (2.64, 24)):
                    gear = (3, None, 7, 11) if t else ()
                    args = h, skin, t, size, gear
                    self.same("chibi.hero", chibi.hero(*args), *args)
                for route, step, width, height in ((0, 0, 128, 20), (1, 3, 51, 9), (2, 7, 70, 14)):
                    args = h, skin, route, step, width, height, gear
                    rows = [(str(r), r.colors) for r in chibi.trail(*args)]
                    self.same("chibi.trail", rows, *args)
        for k in range(len(engine.PETS)):
            for evolved in (0, 1):
                for t in (0, 0.52, 1.33):
                    args = k, evolved, t, 24
                    self.same("chibi.pet", chibi.pet(*args), *args)

    def test_colors(self):
        from afk_sh import colors as c

        for n in [0, 15, 16, 17, 100, 231, 232, 240, 255, 256, (16, True), (200, False, 17)]:
            for k in (-2, -1, 0, 1, 3):
                self.same("colors.shade", c.shade(n, k), n, k)
        rnd = random.Random(4)
        pool = [None, 1, 203, (114, True), (117, False), (17, True, 231), "focus"]
        for _ in range(200):
            text = "".join(rnd.choice("ab ▀█#·Lv") for _ in range(rnd.randrange(0, 12)))
            tints = [rnd.choice(pool) for _ in range(rnd.randrange(0, 14))]
            self.same("colors.paint", c.paint(text, list(tints)), text, tints)
        for r, i, n, t in itertools.product(range(6), (0, 3, 9), (4, 11), (0, 0.37, 12.9, 1234.5)):
            with mock.patch.object(c, "STILL", False):
                self.same("colors.shine", c.shine(r, i, n, t), r, i, n, t)
        lines = [
            "AFK.sh · Phím tắt",
            " ĐỘI HÌNH  LC 12,345",
            "  Iris   Lv12  ATK 300 HP 2,000",
            " › Bram Huyền thoại kiếm  [E] Mặc",
            "  [Q] Thoát  Esc Đóng  ↑↓ Chọn  ←→ Trang  Tab  1–3  A/B  ?  x",
            "  Thần thoại · Sử thi · Thường · Hiếm · Tốt",
            "  ↑ tốt hơn × kém hơn",
            "BOSS LC EXP",
            "  RƯƠNG GỖ & BẠC  mở ngay",
            "[ABCDEF] [abc] [] [a b]",
            "Kael, Nox và Vex_ Runa2 Mira",
            "  Lv 5 Kẻ Diệt Rồng tiến lên",
        ]
        titles = c.TITLES
        lines += [f"  Danh hiệu {t} của bạn" for t in titles[:6]]
        for line, n, last, still, t in itertools.product(lines, (0, 2), (False, True), (False, True), (0, 3.3)):
            with mock.patch.object(c, "STILL", still), mock.patch.object(c.time, "monotonic", lambda: t):
                py = c.rich(line, n, last)
            self.same("colors.rich", py, line, n, last, still, t)
        text = f"Áo {titles[1]} x"
        painted = c.Painted(text, [(203, True)] * 5 + [None] * (len(text) - 5))
        with mock.patch.object(c.time, "monotonic", lambda: 7.25):
            py = c.rich(painted, 3, False)
        self.same("colors.rich", py, [str(painted), painted.colors], 3, False, False, 7.25)

    def test_motion(self):
        from afk_sh import motion

        for h in range(10):
            for ms in range(-400, 260, 17):
                self.same("motion.sample", list(motion.sample(h, ms)), h, ms)
                rig, height, travel = motion.special(h, ms)
                self.same("motion.special", [list(rig), height, travel], h, ms)
                for n, phase in ((0, 0), (2, 3), (4, 7)):
                    self.same("motion.trail_point", motion.trail_point(h, n, rig, phase), h, n, list(rig), phase)

    def test_sprites(self):
        from afk_sh import motion, pixel

        rnd = random.Random(9)
        cases = 0
        for h in range(10):
            for n in range(5):
                for size in ((24, 24), (16, 18), (32, 40), (48, 72), (30, 16)):
                    for _ in range(3):
                        skin = rnd.choice([None, None, 0, 1, 5, 11, 17])
                        uniform = rnd.choice([0, 0, 1, 2])
                        gear = tuple(rnd.choice([None, 0, 2, 4, 5]) for _ in range(4))
                        phase, cast = rnd.randrange(8), rnd.choice([-1, 0, 1, 2, 3])
                        kneel = rnd.random() < 0.15
                        args = (h, n, *size, skin, uniform, gear, phase, cast, kneel)
                        self.same("pixel.portrait", pixel.portrait(*args), *args[:6], list(gear), phase, cast, kneel)
                        cases += 1
                # the plain rig, without a pose
                for height in (24, 40, 72):
                    for cast in (-1, 0, 3):
                        args = (h, n, 48, height, None if n % 2 else 3, n % 3, (None, 4, 5, None), n + 2, cast)
                        self.same("pixel.sprite", pixel.sprite(*args), *args[:6], list(args[6]), *args[7:], False, None, False)
                rig = motion.special(h, -200 + 40 * n)[0]
                args = (h, n, 96, 72, None, 0, (5, None, 4, 2), 1, 1)
                py = pixel.sprite(*args, False, pose=rig, prop=motion.prop)
                self.same("pixel.sprite", py, *args[:6], list(args[6]), *args[7:], False, list(rig), True)
        self.assertGreater(cases, 700)

    def test_rows(self):
        from afk_sh import engine as e
        from afk_sh import pixel

        g = e.new()
        g["gear"][0][0] = [0, 0, 5, 1, 2]
        g["gear"][0][1] = [0, 1, 4, 1, 2]
        g["uniform"] = {"1": 2}
        for extra in ({}, {"_still": True}, {"_motion_preview": True}, {"_motion_preview": True, "effects": "low"}):
            state = {**g, **extra}
            for h, t, size in ((0, 0.5, (24, 24)), (1, 3.9, (16, 18)), (4, 12.31, (32, 40))):
                py = pixel.rows(state, h, 2, None, t, size, 1, False)
                self.same("pixel.rows", py, plain(state), h, 2, None, t, list(size), 1, False)


if __name__ == "__main__":
    unittest.main()


def battle_saves(seed, count):
    """Random parties, stages and options; the same on both sides."""
    from afk_sh import engine as e

    rnd = random.Random(seed)
    for _ in range(count):
        g = e.new()
        g["stage"] = rnd.choice([1, 5, 10, 23, 37, 44, 61, 66, 70, 88, 99])
        g["boss"] = rnd.random() < 0.45
        g["level"] = [rnd.randrange(1, 140) for _ in g["level"]]
        g["team"] = rnd.sample(range(10), 3)
        if rnd.random() < 0.3:
            g["team"][2] = -1
        if rnd.random() < 0.5:
            g["pet"] = rnd.randrange(len(g["pets"]))
            g["pets"][g["pet"]] = rnd.choice([1, 10])
        g["effects"] = rnd.choice(["low", "normal", "ultra", "ultra"])
        for flag, share in (("_classic", 0.2), ("_still", 0.15)):
            if rnd.random() < share:
                g[flag] = True
        if rnd.random() < 0.4:
            g["breaks"] = [rnd.randrange(0, 21) for _ in g["level"]]
        if rnd.random() < 0.25:
            g["reborn"] = [rnd.randrange(0, 3) for _ in g["level"]]
        if rnd.random() < 0.3:
            g["appearance"] = {str(h): rnd.choice([None, *range(18)]) for h in g["team"] if h >= 0}
        if g["boss"] and rnd.random() < 0.3:
            g["_foe"] = rnd.choice(["fire", "ice", "bolt", "holy", "rune", "serpent"])
        yield g


@unittest.skipUnless(RUST.is_file(), "cargo build --release --manifest-path cli/Cargo.toml")
class Battle(unittest.TestCase):
    """battle_view.scene and bigscene.scene with choreography, vfx and scenery."""

    @classmethod
    def setUpClass(cls):
        cls.art = Art()

    @classmethod
    def tearDownClass(cls):
        cls.art.close()

    def test_scenes(self):
        from afk_sh import battle_view as bv
        from afk_sh import bigscene
        from afk_sh import engine as e

        sizes = [(False, 100, 30), (False, 64, 20), (True, 120, 34), (True, 170, 50), (True, 92, 26)]
        for g in battle_saves(11, 36):
            duration = e.encounter(g)["duration"]
            rnd = random.Random(g["stage"])
            for t in (0.0, 0.25, rnd.uniform(0, duration), rnd.uniform(0, duration), duration):
                g["elapsed"] = round(t, 3)
                a, f, recent = bv.state(g)
                for big, w, h in sizes:
                    now = 100 + t
                    if big:
                        rows = bigscene.scene(g, a, f, recent, w, 1, now, h)
                    else:
                        rows = bv.scene(g, a, f, recent, w, 1)
                    want = plain([[str(r), r.colors] for r in rows])
                    got = self.art("battle.scene", g, w, h, now, 1, big)
                    self.assertEqual(want, got, (g["stage"], g["boss"], g["team"], t, big, w, h))

    def test_effects(self):
        """Times just around each event: attack poses, skill recipes, hit marks."""
        from afk_sh import battle_view as bv
        from afk_sh import bigscene
        from afk_sh import engine as e

        for g in battle_saves(5, 14):
            g.pop("_still", None)
            g["effects"] = "ultra"
            frames = e.encounter(g)["frames"]
            for event in frames[1:: max(1, len(frames) // 12)]:
                for dt in (-0.3, 0.05, 0.2, 0.45):
                    g["elapsed"] = round(event.at + dt, 3)
                    if g["elapsed"] < 0:
                        continue
                    a, f, recent = bv.state(g)
                    for big, w, h in ((True, 170, 50), (True, 120, 34), (False, 100, 30)):
                        now = 50 + g["elapsed"]
                        if big:
                            rows = bigscene.scene(g, a, f, recent, w, 1, now, h)
                        else:
                            rows = bv.scene(g, a, f, recent, w, 1)
                        want = plain([[str(r), r.colors] for r in rows])
                        got = self.art("battle.scene", g, w, h, now, 1, big)
                        self.assertEqual(want, got, (g["stage"], g["team"], g["elapsed"], big, w))

    def test_portraits(self):
        from afk_sh import colors as c
        from afk_sh import field_art, foes, showcase

        with mock.patch.object(c, "STILL", False):
            for h, skin, t in itertools.product(range(10), (None, 0, 1, 5, 9, 13, 16, 17), (0, 0.4, 3.1, 7.77)):
                for rarity, bare, reborn, uniform in ((-1, False, 0, 0), (2, False, 2, 1), (0, True, 1, 2)):
                    gear = {"weapon": 5, "helm": 3} if reborn else {}
                    rows = showcase.hero(h, skin, t, rarity, bare, reborn, dict(gear), uniform)
                    self.assertEqual(plain(rows), self.art("showcase.hero", h, skin, t, rarity, bare, reborn, gear, uniform))
            for k, evolved, t, owned in itertools.product(range(9), (False, True), (0, 1.3, 5.55), (True, False)):
                self.assertEqual(plain(showcase.pet(k, evolved, t, owned)), self.art("showcase.pet", k, evolved, t, owned))
        for key, t, phase in itertools.product(foes.FOES, (0, 0.5, 3.2), (1, 2)):
            self.assertEqual(plain(foes.big(key, t, phase)), self.art("foes.big", key, t, phase))
        for phase, strike, rage in itertools.product(range(8), (False, True), (False, True)):
            self.assertEqual(plain(field_art.bear(phase, strike, rage)), self.art("field_art.bear", phase, strike, rage))
        for width in (60, 118, 176):
            self.assertEqual(plain(field_art.valley(width)), self.art("field_art.valley", width))
