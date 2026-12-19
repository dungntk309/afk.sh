import asyncio
import copy
import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from afk_sh import cloud, shared
from afk_sh import engine as e


class Server:
    def __init__(self):
        self.rev = 0
        self.payload = None
        self.offline = False
        self.drop = False

    def rpc(self, known, candidate=None):
        if self.offline:
            raise TimeoutError
        if known == self.rev and candidate:
            self.payload = candidate
            self.rev += 1
            if self.drop:
                self.drop = False
                raise TimeoutError
            return dict(revision=self.rev, ok=True)
        return dict(revision=self.rev, ok=False, payload=self.payload)


class Recovery(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        (root / "supabase.env").write_text(
            "SUPABASE_URL=https://fake.supabase.co\nSUPABASE_PUBLISHABLE_KEY=dummy"
        )
        (root / "pair.key").write_text("a" * 64)
        self.server = Server()
        for p in (
            patch.object(e, "HOME", root),
            patch.object(e, "SAVE", root / "party.json"),
            patch.object(cloud, "CONFIG", root),
            patch.object(cloud.Cloud, "rpc", self.server.rpc),
        ):
            p.start()
            self.addCleanup(p.stop)
        self.a = cloud.Cloud()
        self.assertTrue(self.a.write(e.new()))
        cloud.marker().write_text(self.a.identity)
        self.g = self.a.start()

    def test_slow_upload_does_not_lock_game_or_undo_later_keys(self):
        import threading

        async def run():
            party = shared.Party(False, self.a)
            started = asyncio.Event()
            release = threading.Event()
            loop = asyncio.get_running_loop()

            def delayed(*args):
                loop.call_soon_threadsafe(started.set)
                if not release.wait(3):
                    raise TimeoutError
                return self.server.rpc(*args)

            with patch.object(self.a, "rpc", delayed):
                await party.publish(dict(party.game, gold=71), background=True)
                task = asyncio.create_task(party.upload_pending())
                try:
                    await asyncio.wait_for(started.wait(), 1)
                    self.assertFalse(party.lock.locked())
                    async with party.lock:
                        await party.publish(dict(party.game, gold=42), background=True)
                    self.assertEqual(e.load()["gold"], 42)
                finally:
                    release.set()
                    await task
            self.assertEqual(party.game["gold"], 42)
            self.assertEqual(self.a.pending["base"]["gold"], 71)
            await party.upload_pending()
            self.assertEqual(cloud.Cloud().load()["gold"], 42)
            self.assertFalse(self.a.outbox.exists())

        asyncio.run(run())

    def test_background_lost_ack_and_next_key_survive_restart(self):
        party = shared.Party(False, self.a)
        asyncio.run(party.publish(dict(party.game, gold=72), background=True))
        self.server.drop = True
        asyncio.run(party.upload_pending())
        self.assertEqual(party.notice, shared.OFFLINE)
        asyncio.run(party.publish(dict(party.game, gold=51), background=True))
        self.assertEqual(cloud.Cloud().start()["gold"], 51)
        self.assertEqual(self.server.rev, 3)

    def test_background_conflict_preserves_local_action(self):
        party = shared.Party(False, self.a)
        b = cloud.Cloud()
        b.write(dict(b.load(), gold=22))
        asyncio.run(party.publish(dict(party.game, gold=33), background=True))
        asyncio.run(party.upload_pending())
        self.assertEqual(party.game["gold"], 22)
        (backup,) = e.HOME.glob("party-conflict-*.json")
        self.assertEqual(json.loads(backup.read_text())["gold"], 33)

    def test_offline_last_close_and_resume(self):
        async def run():
            party = shared.Party(False, self.a)
            self.server.offline = True
            with (
                patch.object(shared, "TCP", True),
                patch.object(party.live, "run", asyncio.Event().wait),
            ):
                job = asyncio.create_task(party.run())
                try:
                    while not shared.endpoint().exists():
                        if job.done():
                            await job
                        await asyncio.sleep(0.01)
                    port, token = json.loads(shared.endpoint().read_bytes())
                    reader, writer = await asyncio.open_connection("127.0.0.1", port)
                    writer.write(shared.encode(token) + shared.encode(["close", 0]))
                    self.assertIn("đã lưu", json.loads(await reader.readline()))
                    writer.close()
                    await writer.wait_closed()
                    await job
                finally:
                    job.cancel()
            self.assertTrue(self.a.outbox.exists())
            self.server.offline = False
            recovered = cloud.Cloud().start()
            self.assertEqual(recovered["seed"], self.g["seed"])
            self.assertFalse(self.a.outbox.exists())

        asyncio.run(asyncio.wait_for(run(), 5))

    def test_pending_blocks_logout(self):
        self.a.stage(self.g, dict(self.g, priority=1))
        with self.assertRaises(ValueError):
            cloud.command("off")
        self.assertTrue(cloud.marker().exists())

    def test_elapsed_checkpoint_cannot_undo_remote_action(self):
        b = cloud.Cloud()
        b.write(dict(b.load(), gold=80))
        self.a.stage(self.g, self.g, checkpoint=True)
        self.assertEqual(self.a.flush()["gold"], 80)
        self.assertEqual(self.server.rev, 2)

    def test_legacy_payload(self):
        import base64
        import zlib

        old = base64.b64encode(zlib.compress(json.dumps(self.g).encode()))
        self.assertEqual(cloud.unpack(old), (self.g, [], None))

    def test_offline_restart_and_replay(self):
        p = shared.Party(False, self.a)
        target = dict(p.game, priority=2)
        self.server.offline = True
        self.assertIn("đã lưu", asyncio.run(p.publish(target)))
        self.assertEqual(e.load()["priority"], 2)
        p = shared.Party(False, cloud.active())
        self.assertEqual(p.game["priority"], 2)
        asyncio.run(p.publish(dict(p.game, filter=1)))
        self.server.offline = False
        asyncio.run(p.flush())
        self.assertFalse(self.a.outbox.exists())
        state = cloud.Cloud().load()
        self.assertEqual((state["priority"], state["filter"]), (2, 1))

    def test_offline_open_cached(self):
        self.server.offline = True
        self.assertEqual(cloud.Cloud().start(), self.g)

    def test_lost_ack(self):
        self.server.drop = True
        self.a.stage(self.g, dict(self.g, priority=2))
        with self.assertRaises(TimeoutError):
            self.a.flush()
        self.assertEqual(cloud.Cloud().start()["priority"], 2)
        self.assertEqual(self.server.rev, 2)

    def test_independent_edits(self):
        b = cloud.Cloud()
        latest = b.load()
        b.write(dict(latest, effects="low"))
        self.a.stage(self.g, dict(self.g, priority=2))
        g = self.a.flush()
        self.assertEqual((g["priority"], g["effects"]), (2, "low"))
        self.assertEqual(self.server.rev, 3)

    def test_conflict_preserves_both(self):
        b = cloud.Cloud()
        latest = b.load()
        b.write(dict(latest, gold=22))
        self.a.stage(self.g, dict(self.g, gold=33))
        self.assertEqual(self.a.flush()["gold"], 22)
        (path,) = e.HOME.glob("party-conflict-*.json")
        self.assertEqual(json.loads(path.read_text())["gold"], 33)
        self.assertEqual(self.server.rev, 2)

    def test_parallel_upgrades(self):
        left, right = copy.deepcopy(self.g), copy.deepcopy(self.g)
        e.upgrade(left, 0)
        e.upgrade(right, 1)
        b = cloud.Cloud()
        b.load()
        b.write(right)
        self.a.stage(self.g, left)
        merged = self.a.flush()
        e.upgrade(right, 0)
        for field in ("gold", "xp", "level", "peak"):
            self.assertEqual(merged[field], right[field])

    def test_no_overspend_or_double_upgrade(self):
        left, right = copy.deepcopy(self.g), copy.deepcopy(self.g)
        e.upgrade(left, 0)
        e.upgrade(right, 1)
        right["gold"] = 0
        self.assertIsNone(cloud.reconcile(self.g, left, right))
        self.assertIsNone(cloud.reconcile(self.g, left, left))

    def test_restore(self):
        initial = copy.deepcopy(self.g)
        for n in range(1, 16):
            self.assertTrue(self.a.write(dict(self.g, gold=n)))
        b = cloud.Cloud()
        state = b.load()
        history = dict(cloud.revisions(state, b.history))
        self.assertEqual(len(history), 12)
        self.assertEqual(history[9]["gold"], 8)
        self.assertEqual(history[9]["bag"], initial["bag"])
        with self.assertRaises(ValueError):
            cloud.command("restore", 9)
        cloud.command("restore", 9, True)
        self.assertEqual(b.load()["gold"], 8)
        self.assertEqual(self.server.rev, 17)

    def test_manual_save_and_retry(self):
        p = shared.Party(False, self.a)
        self.assertIn("Local & Cloud", asyncio.run(p.save_now()))
        self.assertEqual(self.server.rev, 2)
        self.assertEqual(p.version, 0)
        self.server.offline = True
        asyncio.run(p.publish(dict(p.game, priority=2)))
        self.assertIn("Chờ đồng bộ", asyncio.run(p.save_now()))
        self.assertEqual(e.load()["priority"], 2)
        self.assertFalse(self.a.pending["checkpoint"])
        self.server.offline = False
        self.assertIn("Local & Cloud", asyncio.run(p.save_now()))
        self.assertEqual(cloud.Cloud().load()["priority"], 2)
        self.assertFalse(self.a.outbox.exists())

    def test_manual_save_disk_error(self):
        p = shared.Party(False, self.a)
        with patch.object(e, "save", side_effect=OSError):
            self.assertIn("Không lưu được", asyncio.run(p.save_now()))
        self.assertEqual(self.server.rev, 1)

    def test_checkpoint_keeps_version(self):
        p = shared.Party(False, self.a)
        asyncio.run(p.publish(p.game, checkpoint=True))
        self.assertEqual(p.version, 0)

    def test_references(self):
        s = shared.Session.__new__(shared.Session)
        s.version = 1
        s.pending = None
        self.g["bag"] = [[0, 1, 1]]
        item = self.g["bag"][0]
        s.call = lambda data: [1, copy.deepcopy(self.g), None, "", False]
        s.frame(self.g)
        self.assertIs(item, self.g["bag"][0])


class Reopen(unittest.TestCase):
    def test_loopback_reopen(self):
        with (
            tempfile.TemporaryDirectory() as tmp,
            patch.object(e, "HOME", Path(tmp)),
            patch.object(e, "SAVE", Path(tmp) / "party.json"),
            patch.dict(os.environ, AFK_TRANSPORT="tcp"),
            patch.object(shared, "TCP", True),
        ):
            for i in range(4):
                s = shared.Session()
                game = {}
                try:
                    s.frame(game)
                    if i:
                        self.assertEqual(game["priority"], 1)
                    s.frame(game, "begin")
                    game["priority"] = 1
                    s.frame(game)
                finally:
                    s.close()
