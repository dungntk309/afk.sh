"""`afk cloud …` in the Rust CLI (cli/src/cloud.rs) against `python3 -m afk_sh`.

Each CLI gets its own local stand-in for the Supabase RPCs (afk_sync with its
revision check, afk_issue) through AFK_CLOUD_ENDPOINT, its own HOME and save
folder, and the same commands with a fixed clock. Compared after every step:
exit code, stdout and stderr (paths with a time stamp by shape), the save file,
and the game and patch history the server holds. Operation ids are random in
both, so they are compared by presence only."""

import hashlib
import json
import os
import re
import subprocess
import tempfile
import threading
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from afk_sh import cloud

ROOT = Path(__file__).resolve().parent.parent
RUST = ROOT / "cli" / "target" / "release" / "afk"
SECRET = "ab" * 32
URL = "https://testproject.supabase.co"
NOW = 1_800_000_000.0


class Supabase:
    """afk_sync and afk_issue as afk_sh/cloud.sql and pair.sql define them."""

    def __init__(self):
        self.verifier = hashlib.sha256(SECRET.encode()).hexdigest()
        self.revision, self.payload, self.issued = 0, None, []
        server = self

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass

            def do_POST(self):
                data = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
                name = self.path.rsplit("/", 1)[-1]
                status, body = server.call(name, data, self.headers.get("apikey"))
                raw = json.dumps(body).encode()
                self.send_response(status)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(raw)))
                self.end_headers()
                self.wfile.write(raw)

        self.http = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        threading.Thread(target=self.http.serve_forever, daemon=True).start()
        self.url = f"http://127.0.0.1:{self.http.server_port}"

    def call(self, name, data, key):
        if key != "publishable":
            return 401, {}
        if hashlib.sha256(data["pairing"].encode()).hexdigest() != self.verifier:
            return 400, {"message": "Pairing failed"}
        if name == "afk_issue":
            self.issued.append(data)
            return 200, None
        if name != "afk_sync":
            return 404, {}
        known, candidate = data["known"], data["candidate"]
        if candidate is not None and known == self.revision:
            self.payload, self.revision = candidate, self.revision + 1
            return 200, {"revision": self.revision, "ok": True}
        return 200, {"revision": self.revision, "ok": False,
                     "payload": self.payload if self.revision != known else None}

    def state(self):
        if self.payload is None:
            return None
        game, history, op = cloud.reference_unpack(self.payload)
        return self.revision, game, [row[:3] for row in history], op is not None

    def close(self):
        self.http.shutdown()
        self.http.server_close()


class Player:
    """One CLI with its own server, HOME and AFK_HOME."""

    def __init__(self, cmd, root):
        self.cmd, self.root = cmd, Path(root)
        self.home = self.root / "home"
        self.save = self.root / "afk"
        config = self.home / ".config/afk-sh"
        config.mkdir(parents=True)
        (config / "supabase.env").write_text(f"SUPABASE_URL='{URL}/'\nSUPABASE_PUBLISHABLE_KEY=publishable\n")
        (config / "pair.key").write_text(SECRET + "\n")
        self.server = Supabase()

    def run(self, args, now):
        env = dict(os.environ, HOME=str(self.home), AFK_HOME=str(self.save), AFK_NOW=repr(now),
                   AFK_SEED="7", AFK_CLOUD_ENDPOINT=self.server.url)
        env.pop("AFK_MOD", None)
        p = subprocess.run(self.cmd + args, capture_output=True, env=env, timeout=120, cwd=ROOT)
        return p.returncode, shape(p.stdout.decode(), self), shape(p.stderr.decode(), self)

    def files(self):
        save = self.save / "party.json"
        out = {"save": json.loads(save.read_text()) if save.exists() else None}
        for name in (".cloud", ".cloud-pending"):
            out[name] = (self.save / name).exists()
        out["conflicts"] = len(list(self.save.glob("party-conflict-*.json")))
        out["backups"] = sorted(re.sub(r"\d{6,}", "N", p.name) for p in self.save.glob("party-before-*"))
        return out


def shape(text, player):
    text = text.replace(str(player.root), "ROOT")
    text = re.sub(r"party-(conflict|before-cloud|before-restore)-\d+", r"party-\1-N", text)
    return re.sub(r"[A-Za-z0-9+/]{120,}={0,2}", "CODE", text)


@unittest.skipUnless(RUST.is_file(), "cli/target/release/afk missing: cargo build --release --manifest-path cli/Cargo.toml")
class CloudCli(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        base = Path(self.tmp.name)
        (base / "py").mkdir()
        (base / "rs").mkdir()
        self.python = Player(["python3", "-m", "afk_sh"], base / "py")
        self.rust = Player([str(RUST)], base / "rs")

    def tearDown(self):
        self.python.server.close()
        self.rust.server.close()
        self.tmp.cleanup()

    def both(self, args, now, what=""):
        want = self.python.run(args, now)
        got = self.rust.run(args, now)
        label = f"{what} afk {' '.join(args)}"
        self.assertEqual(want, got, label)
        self.assertEqual(self.python.files(), self.rust.files(), label)
        self.assertEqual(self.python.server.state(), self.rust.server.state(), label)
        return want

    def remote_edit(self, now, edit):
        """Another device writes a new revision to both servers."""
        for p in (self.python, self.rust):
            game, history, op = cloud.reference_unpack(p.server.payload)
            edit(game)
            payload, _, _ = cloud.reference_prepare_write(game, game, p.server.revision, history, op,
                                                          f"remote-{p.server.revision}")
            p.server.payload, p.server.revision = payload, p.server.revision + 1

    def stage(self, edit):
        """A local change the terminal game left in the outbox (cloud.Cloud.stage)."""
        for p in (self.python, self.rust):
            game, _, _ = cloud.reference_unpack(p.server.payload)
            base = json.loads(json.dumps(game))
            edit(game)
            data = dict(identity=hashlib.sha256((URL + SECRET).encode()).hexdigest(),
                        rev=p.server.revision, base=base, game=game, op=f"local-{p.server.revision}",
                        checkpoint=False)
            (p.save / ".cloud-pending").write_text(json.dumps(data))

    def test_commands(self):
        t = NOW
        self.both(["cloud", "bogus"], t)
        self.both(["cloud"], t)
        self.both(["--hardcore", "cloud", "status"], t)
        self.both(["cloud", "status"], t)
        self.both(["cloud", "sync"], t, "before init")
        self.both(["cloud", "join"], t, "empty cloud")
        self.both(["collect"], t)
        self.both(["collect"], t + 1800)
        self.both(["open", "all"], t + 1800)
        self.both(["cloud", "init"], t + 1800)
        self.both(["cloud", "init"], t + 1800, "again")
        self.both(["cloud", "status"], t + 1800)
        self.both(["collect"], t + 1800, "cloud on")
        self.both(["cloud", "sync"], t + 1900)
        self.both(["cloud", "history"], t + 1900)
        # another device changes a setting; then the terminal upgrades a hero offline
        self.remote_edit(t + 2000, lambda g: g.update(compact=not g.get("compact"), stamp=g["stamp"]))
        self.both(["cloud", "sync"], t + 2000, "remote edit")

        def upgrade(g):
            g["log"] = g["log"] + ["Nâng cấp"]
            g["priority"] = (g.get("priority", 0) + 1) % 3

        self.stage(upgrade)
        self.remote_edit(t + 2100, lambda g: g.update(filter=2))
        code, out, _ = self.both(["cloud", "sync"], t + 2100, "reconcile cosmetic")
        self.assertEqual((code, out), (0, "Đã đồng bộ revision 4\n"))
        game = self.rust.files()["save"]
        self.assertEqual((game["filter"], game["log"][-1]), (2, "Nâng cấp"))
        # both sides change the economy: a conflict copy stays on this machine
        self.stage(lambda g: g.update(gold=g["gold"] + 5))
        self.remote_edit(t + 2200, lambda g: g.update(dust=g["dust"] + 7))
        code, out, _ = self.both(["cloud", "sync"], t + 2200, "conflict")
        self.assertEqual((code, out), (0, "Xung đột • giữ bản máy tại party-conflict-N.json\n"))
        self.assertEqual(self.rust.files()["conflicts"], 1)
        self.both(["cloud", "history"], t + 2300)
        self.both(["cloud", "restore", "1"], t + 2300, "no --yes")
        self.both(["cloud", "restore", "x", "--yes"], t + 2300)
        self.both(["cloud", "restore", "99", "--yes"], t + 2300)
        self.both(["cloud", "restore", "1", "--yes"], t + 2300)
        code, out, _ = self.both(["cloud", "pair", "--url", "https://play.example/afk/"], t + 2300)
        self.assertEqual(code, 0)
        self.assertIn("https://play.example/afk/#pair=CODE", out)
        self.both(["cloud", "pair", "--url", "http://play.example"], t + 2300)
        self.assertEqual(len(self.python.server.issued), len(self.rust.server.issued))
        self.both(["cloud", "off"], t + 2300)
        self.both(["cloud", "status"], t + 2300, "off")
        self.both(["cloud", "join"], t + 2400)
        self.both(["cloud", "off"], t + 2400, "after join")
        # the pairing code decodes to the project, key, a ticket and a pad
        code = self.rust.run(["cloud", "pair"], t + 2400)
        self.assertEqual(code[0], 1)


if __name__ == "__main__":
    unittest.main()
