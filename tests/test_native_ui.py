"""The interactive screens of the Rust `afk` (cli/src/term/screens.rs and the
modules after it) against afk_sh/ui.py, battle_view.py, panels.py and
progress.py. Every screen is drawn from the same save, clock and terminal
size on both sides; lines compare by text, colours and HD snapshot."""

import json
import random
import time
import types
import unittest
from unittest import mock

from tests.test_native_cli import RUST
from tests.test_native_term import Art, plain


def lines(rows):
    return plain(
        [
            [str(r), getattr(r, "colors", None)] + ([r.dots_state] if hasattr(r, "dots_state") else [])
            for r in rows
        ]
    )


def saves(now):
    """A new save, three offline spans and a late game with a full bag."""
    from afk_sh import engine as e

    random.seed(3)
    out = [e.new()]
    for hours in (0.2, 2, 9):
        g = e.new()
        g["stamp"] = now - hours * 3600
        e.sync(g, now)
        out.append(g)
    g = e.new()
    g["stamp"] = now - 30 * 3600
    g["level"] = [90] * len(g["level"])
    g["gold"] = 10**7
    e.sync(g, now)
    e.claim(g)
    e.open_boxes(g, 50)
    e.equip_best(g)
    out.append(g)
    return out


@unittest.skipUnless(RUST.is_file(), "cargo build --release --manifest-path cli/Cargo.toml")
class Screens(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.art = Art()
        cls.now = time.time()
        cls.saves = saves(cls.now)

    @classmethod
    def tearDownClass(cls):
        cls.art.close()

    def test_wheel(self):
        from afk_sh import wheel

        for prizes in (["10 mảnh"], ["1 sách", "2 mảnh", "1 sách", "rương Cổ"]):
            for w, h in ((43, 8), (60, 16), (74, 17), (110, 35)):
                for t in (0., .2, 1.3, 2.4, 2.6, 5.):
                    for coins in (0, 3):
                        want = lines(wheel.render(prizes, t, coins, w, h))
                        self.assertEqual(want, self.art("wheel.render", prizes, t, coins, w, h))

    def test_wheel_prizes(self):
        """Chibi or HD art for a hero, skin or pet prize, and the daily chest wheel."""
        from afk_sh import daily, events, wheel
        from afk_sh import engine as e

        sets = [
            ["Skin " + events.SKINS[3]["name"] + " · Iris", "100 vàng"],
            ["THÚ " + e.PETS[1], "10 bụi", "10 bụi"],
            ["TƯỚNG SIÊU HIẾM " + e.HERO[events.RARE[0]]],
            ["10 bụi"] * 12,
            ["TIẾN HÓA " + e.PETS[0]],
        ]
        for hd in (False, True):
            view = dict(self.saves[-1], _hd=hd)
            for prizes in sets:
                for t in (1.2, 5):
                    for w, h in ((100, 40), (60, 20), (45, 30), (72, 50)):
                        with mock.patch("time.monotonic", return_value=500.0):
                            want = lines(wheel.render(prizes, t, 2, w, h, game=view))
                        got = self.art("wheel.render", prizes, t, 2, w, h, False, None, None, False, view, 500.0)
                        self.assertEqual(want, got, (prizes, t, w, h, hd))
        title, again = "  RƯƠNG BOSS NGÀY   ·   2 quà", "  Enter đánh tầng tiếp   Esc về boss ngày"
        for prizes in (["Rương HUYỀN THOẠI", "5 ngọc", "5 ngọc"], ["Danh hiệu X", "Đá tinh ×3"]):
            for t in (0.5, 5):
                for w, h in ((100, 40), (60, 20), (45, 12)):
                    want = lines(wheel.render(prizes, t, 1, w, h, daily.SEGMENTS, daily.RANK, title, again, show_all=True))
                    self.assertEqual(want, self.art("wheel.render", prizes, t, 1, w, h, True, title, again, True, None, 0))

    def test_demo(self):
        from afk_sh import dots
        for pair in range(16):
            h = (pair + 4) % 10
            for frame in range(53):
                self.assertEqual(plain(dots.shot(h, pair, frame)), self.art("dots.shot", h, pair, frame, False))
        for frame in range(144):
            self.assertEqual(plain(dots.showcase_shot(frame)), self.art("dots.shot", 9, 6, frame, True))

    def panel_case(self, f, py, *a):
        with mock.patch("time.monotonic", return_value=500.0), mock.patch("time.time", return_value=self.now):
            want = py()
        want = plain(want) if isinstance(want, tuple) else lines(want)
        self.assertEqual(want, self.art(f, *a), (f, a[1:8]))

    def test_panels(self):
        """ui.panel for every plain page, panels.py, the filters and the forge."""
        from afk_sh import catalog, forge, panels, ui
        from afk_sh import engine as e

        sizes = ((100, 40), (80, 26), (72, 20), (60, 14), (120, 50), (90, 11), (50, 8))
        for g in (self.saves[0], self.saves[-1]):
            g = json.loads(json.dumps(g))
            results = g["bag"][:7]
            for m in ("c", "h", "i", "g", "o", "r", "f", "l", "?", "worn"):
                limit = {"worn": 10 * e.roster(g), "g": len(g["bag"]), "o": len(results), "h": e.roster(g), "r": 5, "f": 5}.get(m)
                for w, h in sizes:
                    for j in (0, 3, 11):
                        if limit is not None:
                            j = max(0, min(j, limit - 1))
                        for detail, scroll in ((False, 0), (True, 1)):
                            for extra in ({}, {"_hd": True}, {"_classic": True}) if m == "worn" else ({},):
                                v = dict(g, **extra)
                                self.panel_case(
                                    "ui.panel", lambda: ui.panel(v, m, j, results, w, h, detail, scroll),
                                    v, m, j, results, w, h, detail, scroll, self.now, 500.0, None,
                                )
            for w, h in sizes:
                self.panel_case("panels.stat_sheet", lambda: panels.stat_sheet(g, 13, w, h, 1), g, "", 13, None, w, h, False, 1, self.now, 500.0, None)
                self.panel_case("ui.menu", lambda: ui.menu(g, "h", 0, [], h), g, "h", 0, [], w, h, False, 0, self.now, 500.0, None)
                for f in ([0, -1, -1, -1], [-1, 2, -1, 0], [-1, -1, 1, 1]):
                    cat = catalog.Catalog()
                    cat.filters[:] = f
                    v = dict(g, _catalog=cat)
                    self.panel_case("ui.panel", lambda: ui.panel(v, "i", 2, [], w, h), g, "i", 2, [], w, h, False, 0, self.now, 500.0, f)
                    self.panel_case("catalog.panel", lambda: cat.panel(v, 1, h), g, "", 1, None, w, h, False, 0, self.now, 500.0, f)
                self.panel_case("catalog.grid", lambda: catalog.grid(g, 5, 2, w, h), g, "", 5, None, w, h, False, 2, self.now, 500.0, None)
                for item in g["bag"][:3]:
                    item = json.loads(json.dumps(item))
                    forge.attach(item)
                    self.panel_case(
                        "panels.forge_view", lambda: panels.forge_view(g, item, forge.options(item), 1, w, h),
                        g, "", 1, item, w, h, False, 0, self.now, 500.0, None,
                    )

    def test_activity_pages(self):
        """progress.panel and guide for every page of the activity menu."""
        import copy

        from afk_sh import endgame
        from afk_sh import events as ev
        from afk_sh import progress as pg

        rich = json.loads(json.dumps(self.saves[-1]))
        rich.update(record=120, best=60, owned=list(range(6)), coins=12, souls=3, fresh=["tower"], dust=5000, mission=None)
        ruins = copy.deepcopy(rich)
        random.seed(4)
        endgame.act(ruins, "ruins", 2, 1)
        cases = [self.saves[0], rich, dict(rich, _classic=True), dict(rich, _hd=True), dict(rich, mission=[3, 600.5, 1, 0]), ruins]
        pages = ["m"] + [p for p in pg.PAGES if p != "filter"]
        for g in cases:
            for m in pages:
                for w, h in ((100, 40), (72, 20), (60, 14), (95, 22), (50, 10)):
                    for j in (0, 2):
                        for page, guide in ((0, False), (1, False), (0, True)):
                            ev.CURSOR["j"] = 0
                            n = len(pg.menu_of(g)) if m == "m" else len(pg.rows(copy.deepcopy(g), m, 1)[1])
                            jj = max(0, min(j, n - 1))
                            v = copy.deepcopy(g)
                            with mock.patch("time.monotonic", return_value=500.0), mock.patch("time.time", return_value=self.now):
                                ev.CURSOR["j"] = jj
                                data = pg.rows(v, m, 1)
                                if guide and m != "m":
                                    want = pg.guide(v, m, 1, jj, w, h, data)
                                else:
                                    want = pg.panel(v, m, jj, 1, h, w, page, data)
                            got = self.art("progress.page", copy.deepcopy(g), m, jj, 1, w, h, page, guide, self.now, 500.0)
                            self.assertEqual(lines(want), got, (m, jj, w, h, page, guide))

    def test_replay(self):
        """replay.Replay.render over real activity fights, at every phase and size."""
        import copy

        from afk_sh import engine as e
        from afk_sh import progress as pg
        from afk_sh.replay import Replay

        g = json.loads(json.dumps(self.saves[-1]))
        g.update(record=120, best=60, frontier=120, owned=list(range(6)), coins=12, dust=5000, mission=None)
        random.seed(3)
        found = {}
        for m in ("daily", "tower", "rush", "mirror", "dungeon", "vault"):
            for j in (0, 1, 2):
                v, battles = copy.deepcopy(g), []
                with mock.patch("time.time", return_value=self.now):
                    msg = pg.act(v, m, j, 1, battles)
                if battles:
                    found[m] = (msg, battles, v)
                    break
        self.assertGreaterEqual(len(found), 5)
        for source, (msg, battles, v) in found.items():
            party = e.group(v, 3 if source == "tower" else 1)
            data = json.loads(json.dumps([[n, s, b, a, *(x[:1] or [None])] for n, s, b, a, *x in battles]))
            total = sum(x[3]["duration"] for x in battles)
            prizes = ["x"] if source == "daily" else []
            for hd, classic in ((False, False), (True, False), (False, True)):
                view = dict(party, _hd=hd, _classic=classic)
                for elapsed in (0.05, 2.5, total * 0.6, total + 1):
                    for w, h in ((120, 40), (90, 24), (60, 14), (50, 10)):
                        for floor, auto in ((0, False), (5, True)):
                            now = 100.0 + elapsed / 2
                            r = Replay(copy.deepcopy(battles), msg, source, view, 100.0, 2.0, prizes, False)
                            r.next_floor, r.auto = floor, auto
                            with mock.patch("time.monotonic", return_value=now):
                                want = lines(r.render(now, w, h))
                            got = self.art("replay.render", data, msg, source, view, 100.0, 2.0, prizes, False, floor, auto, 0, now, w, h)
                            self.assertEqual(want, got["lines"], (source, elapsed, w, h))
                            self.assertEqual([r.done, r.index, r.start, r.deadline], [got["done"], got["index"], got["start"], got["deadline"]])

    def studio_save(self):
        from afk_sh import events, kits

        g = json.loads(json.dumps(self.saves[-1]))
        g.update(record=90, best=60, frontier=90, owned=list(range(6)), dust=5000, prisms=40, coins=3, books=50)
        g["skins"] = [s["id"] for s in events.SKINS[:8]]
        g["pets"] = [1, 10, 0, 3, 0, 0, 0, 0, 0]
        g["pet"] = 1
        for h in g["owned"]:
            for sid in kits.ids(h)[:2]:
                kits.learn(g, h, sid)
        return g

    def test_studio_dialogs(self):
        """studio.Dialog render and keys, and the practice room."""
        import copy

        from afk_sh import kits, studio

        rich = self.studio_save()
        for g0 in (self.saves[0], rich, dict(rich, _classic=True), dict(rich, _hd=True)):
            for mode in ("reset", "branch", "theme", "pet", "skin", "skill"):
                for h in (0, 2):
                    rows = range(len(kits.ids(h))) if mode in ("skill", "branch") else range(3)
                    for row in rows:
                        if mode == "branch" and not kits.ids(h)[row].startswith("a"):
                            continue
                        for index in (0, 1):
                            for w, hh in ((100, 40), (60, 18), (170, 50)):
                                d = studio.Dialog(mode, h, row, 1 if mode == "branch" else 0, index)
                                try:
                                    with mock.patch("time.monotonic", return_value=500.0), mock.patch("time.time", return_value=self.now):
                                        want = lines(d.render(copy.deepcopy(g0), w, hh, 0.86))
                                except IndexError:
                                    continue  # a row past the end, never shown
                                got = self.art("studio.dialog", g0, mode, h, row, d.tier, index, w, hh, 0.86, self.now)
                                self.assertEqual(want, got, (mode, h, row, index, w, hh))
        keymap = {"esc": "\x1b"}
        for mode, h, row, tier in (("reset", 0, 0, 0), ("branch", 1, 1, 0), ("branch", 2, 0, 1), ("theme", 0, 0, 0), ("pet", 0, 1, 0)):
            for keys in (["\r"], ["right", "\r"], ["left", "left", "\r"], ["down", "esc"]):
                for g0 in (rich, dict(rich, dust=10)):
                    g, d, msg = copy.deepcopy(g0), studio.Dialog(mode, h, row, tier, 0), None
                    with mock.patch("time.time", return_value=self.now):
                        for k in keys:
                            msg = d.handle(keymap.get(k, k), g)
                            if msg is not None:
                                break
                    got = self.art("studio.dialog_keys", g0, mode, h, row, tier, 0, keys, self.now)
                    self.assertEqual({"msg": msg, "g": json.loads(json.dumps(g)), "index": d.index}, got, (mode, keys))
        for g0 in (self.saves[0], rich, dict(rich, _classic=True)):
            for seq in (["right", "right", "e", "k"], ["k", "e", "\r"], ["]", "[", "\r", "f", "\r", "\r"], ["down", "left", "\r", "r"]):
                for w, hh in ((100, 40), (57, 21)):
                    p, out = studio.Practice(copy.deepcopy(g0)), []
                    for n, k in enumerate(seq):
                        t = self.now + n * 0.7
                        with mock.patch("time.monotonic", return_value=t + 0.35), mock.patch("time.time", return_value=self.now):
                            closed = p.handle(keymap.get(k, k), t, False)
                            out.append({"closed": closed, "lines": lines(p.render(p.g, w, hh, t + 0.35))})
                    self.assertEqual(out, self.art("studio.practice", g0, seq, self.now, w, hh, False), (seq, w, hh))

    def test_studio_cards(self):
        """Loot cards, pet and skin reveals, breakthroughs and the welcome back screen."""
        import copy

        from afk_sh import colors as c
        from afk_sh import engine as e
        from afk_sh import events as ev
        from afk_sh import progress as pg
        from afk_sh import studio

        rich = self.studio_save()
        for items in (rich["bag"][:5], rich["bag"][3:9], [rich["bag"][-1]]):
            r = studio.loot_card(items, self.now)
            self.assertEqual([r.page, r.name, r.tint, r.end, r.rare, r.pet, r.detail], self.art("studio.loot_card", items, self.now))
        cases = ((dict(rich, skins=[1, 2]), rich["pets"], 1), (dict(rich, pets=[1, 10] + [0] * 7), [0, 9] + [0] * 7, 8), (rich, rich["pets"], 8))
        for g, pets, skins in cases:
            r = studio.acquired(g, "pets", pets, skins, self.now)
            want = None if r is None else [r.page, r.name, r.tint, r.end, r.rare, r.pet, r.detail]
            self.assertEqual(want, self.art("studio.acquired", g, "pets", pets, skins, self.now))
        for page in ("o", "forge", "pets"):
            for rare in (False, True):
                for w, hh in ((100, 40), (47, 12), (80, 19)):
                    for still in (False, True):
                        if page == "pets":
                            ev.CURSOR["j"] = 1
                            with mock.patch("time.monotonic", return_value=500.0):
                                rows = list(pg.panel(rich, "pets", 1, 1, hh, w, 0, pg.rows(rich, "pets", 1)))
                        else:
                            rows = [c.Painted("x" * 20, [None] * 20) for _ in range(min(hh, 15))]
                        payload = lines(rows)
                        choices = [list(r.choice) if hasattr(r, "choice") else None for r in rows]
                        card = studio.Reveal(page, "VIP · Gươm", c.RARITY[4] if rare else 117, self.now + 1, rare, 1 if page == "pets" else -1, "Lv5")
                        with mock.patch("time.monotonic", return_value=500.0):
                            card.draw(rows, w, hh, self.now, still)
                        got = self.art("studio.reveal", payload, page, card.name, card.tint, card.end, rare, card.pet, card.detail, w, hh, self.now, still, 500.0, None, 0, choices)
                        self.assertEqual(lines(rows), got, (page, rare, w, hh, still))
        for g0 in (dict(rich, breaks=[5] + [0] * 9), dict(rich, reborn=[1] + [0] * 9), dict(rich, breaks=[10] + [0] * 9, _classic=True)):
            for w, hh in ((100, 45), (60, 20), (39, 30)):
                for elapsed in (0.1, 0.5, 1.3):
                    shown = studio.Transformation(g0, 0, 0)
                    shown.end = self.now + 1.6 - elapsed
                    rows = [c.Painted("y" * 10, [None] * 10) for _ in range(5)]
                    payload = lines(rows)
                    shown.draw(rows, w, hh, self.now, False)
                    got = self.art("studio.reveal", payload, "ascend", "", 0, shown.end, True, -1, "", w, hh, self.now, False, 0, g0, 0, None)
                    self.assertEqual(lines(rows), got, (w, hh, elapsed))
        before = e.snapshot(rich)
        for gone in (400, 3600 * 20):
            g = copy.deepcopy(rich)
            with mock.patch("time.time", return_value=self.now):
                e.sync(g, g["stamp"] + gone)
            self.assertEqual(json.loads(json.dumps(e.snapshot(g))), self.art("studio.snapshot", g))
            for b in (before, dict(before, record=10)):
                self.assertEqual(lines(studio.welcome(g, b)), self.art("studio.welcome", g, json.loads(json.dumps(b))))

    def test_main_screen(self):
        """battle_view.combat and dashboard, with the HD snapshot of dots.py."""
        from afk_sh import battle_view as bv

        flags = (
            {},
            {"_hd": True},
            {"_hd": True, "boss": True, "team": [0, 1, 2]},
            {"_hd": True, "_foe": "ice", "boss": True},
            {"_classic": True},
            {"boss": True},
            {"gate": True, "loss": None},
        )
        sizes = ((100, 40), (80, 26), (72, 20), (60, 14), (120, 50), (200, 60), (90, 24), (50, 8))
        for k, g in enumerate(self.saves):
            for extra in flags:
                view = dict(g, **extra)
                for elapsed in (0.0, 1.0, 3.3, 7.1):
                    view["elapsed"] = elapsed
                    for w, h in sizes:
                        for still in (False, True):
                            with mock.patch("time.monotonic", return_value=500.0), mock.patch(
                                "time.time", return_value=self.now
                            ):
                                want = lines(bv.combat(view, w, h, 1, still))
                                board = lines(bv.dashboard(view, w, h))
                            where = (k, extra, elapsed, w, h, still)
                            self.assertEqual(want, self.art("ui.combat", view, w, h, 1, still, 500.0, self.now), where)
                            self.assertEqual(board, self.art("ui.dashboard", view, w, h, 1, still, 500.0, self.now), where)



@unittest.skipUnless(RUST.is_file(), "cargo build --release --manifest-path cli/Cargo.toml")
class Helpers(unittest.TestCase):
    """cli/src/term/uikit.rs against ui.buttons, pick, highlight and style on every page."""

    @classmethod
    def setUpClass(cls):
        cls.art = Art()
        cls.now = time.time()
        cls.saves = saves(cls.now)

    @classmethod
    def tearDownClass(cls):
        cls.art.close()

    def screens(self):
        import copy

        from afk_sh import events as ev
        from afk_sh import progress as pg
        from afk_sh import ui

        rich = json.loads(json.dumps(self.saves[-1]))
        rich.update(record=90, best=60, frontier=90, owned=list(range(6)), coins=3)
        for g in (self.saves[0], rich):
            for m in ["m"] + [p for p in pg.PAGES if p != "filter"]:
                for w, h in ((100, 40), (60, 20)):
                    ev.CURSOR["j"] = 0
                    with mock.patch("time.monotonic", return_value=500.0):
                        try:
                            data = pg.rows(copy.deepcopy(g), m, 1)
                            rows = pg.panel(copy.deepcopy(g), m, 0, 1, h, w, 0, data)
                        except Exception:  # a page this save cannot open
                            continue
                    yield g, m, list(rows) + [" M Hoạt động   H Tướng   Esc Về   [N] Tiếp", "  Enter chọn   Esc về"]
            for m in ("h", "i", "l", "?", "r", "f", "worn"):
                with mock.patch("time.monotonic", return_value=500.0):
                    yield g, m, list(ui.panel(copy.deepcopy(g), m, 0, [], 100, 40))

    def test_ui_helpers(self):
        from afk_sh import colors as c
        from afk_sh import config, ui

        def key(k):
            return "esc" if k == "\x1b" else k

        for g, m, rows in self.screens():
            payload = lines(rows)
            want = [[r, a, b, key(k)] for r, a, b, k in ui.buttons(rows)]
            self.assertEqual(want, self.art("ui.buttons", payload), m)
            choices = [list(r.choice) if hasattr(r, "choice") else None for r in rows]
            for y in range(0, len(rows), 2):
                for x in (2, 10, 30, 60):
                    for j in (0, 2):
                        with mock.patch("time.monotonic", return_value=500.0):
                            hit = ui.pick(rows, x, y, j, m, g)
                        got = self.art("ui.pick", payload, choices, x, y, j, m, g, self.now)
                        self.assertEqual(list(hit) if hit else None, got, (m, x, y, j))
            for n, row in enumerate(rows[:6]):
                self.assertEqual(lines([ui.highlight(row, 2, 9)]), [self.art("ui.highlight", lines([row])[0], 2, 9)])
            c.STILL = True
            try:
                for theme, ascii_only in (("color", False), ("color", True), ("monochrome", False)):
                    if theme not in config.themes:
                        continue
                    args = types.SimpleNamespace(theme=theme, ascii=ascii_only)
                    with mock.patch("time.monotonic", return_value=500.0):
                        want = ui.style(rows, args, 90)
                    self.assertEqual(want, self.art("ui.style", payload, ascii_only, theme, 90, 500.0), (m, theme))
            finally:
                c.STILL = False


if __name__ == "__main__":
    unittest.main()
