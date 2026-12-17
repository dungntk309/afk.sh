"""The browser adapter must produce ordinary AFK.sh saves."""

import base64
import hashlib
import json
import unittest
from unittest.mock import Mock, patch

from afk_sh import cloud, engine, mobile_pair, progress
from mobile.src import bridge


class Mobile(unittest.TestCase):
    def setUp(self):
        self.game = engine.new()

    def play(self, page="home", cmd=None, j=0, idx=-1, **extra):
        request = dict(page=page, hero=0, idx=idx, start=0, cmd=cmd, j=j, sub=0)
        request.update(extra)
        result = json.loads(bridge.run(json.dumps(self.game), json.dumps(request)))
        self.game = json.loads(result["save"])
        return result

    def test_away_and_inventory(self):
        now = self.game["stamp"] + 3600
        with patch("time.time", return_value=now):
            self.assertTrue(self.play()["away"])
            self.assertFalse(self.play()["away"])
            self.play(cmd="claim")
            self.assertEqual(engine.loot_count(self.game["pending"]), 0)
            n = engine.loot_count(self.game)
            self.play("bag", "open", 1)
            self.assertEqual(engine.loot_count(self.game), n - 1)
            self.assertTrue(self.play("item", idx=0)["view"]["options"])
            self.play("bag", "best")
            self.assertTrue(any(any(items) for items in self.game["gear"]))

    def test_practice_is_free(self):
        with patch("time.time", return_value=self.game["stamp"]):
            saved = self.play()["save"]
            result = self.play("training", "practice", 77, sub=2, element=1)
            self.assertTrue(result["view"]["replays"][0]["frames"])
            self.assertEqual(json.loads(saved), self.game)

    def test_activities(self):
        self.assertNotIn("panel", self.play("tower", "act")["view"])
        self.assertEqual(self.game["tower"], 0)
        self.game.update(record=100, owned=list(range(10)), unlocked=1)
        for name in progress.menu_of(self.game):
            if name != "reset":
                with self.subTest(name=name):
                    self.assertIn("panel", self.play(name)["view"])
        for name in ("tower", "dungeon", "daily", "mirror"):
            self.assertTrue(self.play(name, "act")["view"]["replays"])

    def test_cloud_history(self):
        payload = cloud.pack(self.game, [], "base")
        before = self.game.copy()
        upgraded = self.play("heroes", "up")["save"]
        packed = bridge.candidate(payload, 4, upgraded, "op")
        state, history, op = cloud.unpack(packed)
        self.assertEqual(op, "op")
        self.assertEqual(state["level"][0], 2)
        self.assertEqual(dict(cloud.revisions(state, history))[4], before)
        self.assertEqual(json.loads(json.loads(bridge.restore(packed))[0]), state)

    def test_pairing_link(self):
        remote = Mock(secret="c" * 64, url="https://demo.supabase.co", key="public")
        with self.assertRaises(ValueError):
            mobile_pair.issue(remote, "http://example.org")
        link = mobile_pair.issue(remote, "https://example.org/play/")
        project, key, ticket, pad = json.loads(base64.b64decode(link.split("#pair=")[1]))
        data = remote.request.call_args.args[1]
        self.assertEqual((project, key), ("demo", "public"))
        self.assertEqual(data["ticket_hash"], hashlib.sha256(ticket.encode()).hexdigest())
        self.assertNotIn(pad, str(data))
        self.assertEqual(int(data["masked"], 16) ^ int(pad, 16), int(remote.secret, 16))
