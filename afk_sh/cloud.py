"""One private save with revision-checked writes and a persistent local outbox."""

import base64
import copy
import hashlib
import http.client
import json
import os
import re
import secrets
import shutil
import tempfile
import time
import urllib.error
import urllib.request
import zlib
from pathlib import Path

from afk_sh import engine as e

CONFIG = Path.home() / ".config/afk-sh"


def marker():
    return e.HOME / ".cloud"


def active():
    if marker().exists():
        remote = Cloud()
        if marker().read_text() != remote.identity:
            raise ValueError("Sai project hoặc khóa ghép máy")
        return remote


def atomic(path, data):
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as f:
        tmp = Path(f.name)
        f.write(json.dumps(data, ensure_ascii=False, separators=(",", ":")).encode())
        f.flush()
        os.fsync(f.fileno())
    tmp.replace(path)


def encode(game):
    return json.dumps(game, ensure_ascii=False, separators=(",", ":")).encode()


def _core():
    """afk-core's store (core/src/store.rs) when the backend uses it, else None."""
    from afk_sh import arena

    if arena.BACKEND == "python":
        return None
    from afk_sh import native

    return native if native.has_store() else None


def _rust(request, *values):
    native = _core()
    if native is None or not all(native.plain(v) for v in values):
        return None
    return native.store(request)


def pack(game, history, op):
    out = _rust(dict(do="pack", game=game, history=history, op=op), game, history, op)
    if out is not None:
        if _verifying():
            _same_payload(reference_pack(game, history, op), out["payload"])
        return out["payload"]
    return reference_pack(game, history, op)


def reference_pack(game, history, op):
    # Store reverse patches. Restoring a revision never rewinds the CAS counter.
    value = dict(game, _afk_sync={"op": op, "history": history})
    return base64.b64encode(zlib.compress(encode(value))).decode()


def _verifying():
    from afk_sh import arena

    return arena.BACKEND == "verify"


def _same_payload(want, got):
    """Two payloads hold the same save (zlib streams may differ byte for byte)."""
    a = json.loads(zlib.decompress(base64.b64decode(want)))
    b = json.loads(zlib.decompress(base64.b64decode(got)))
    _same_history(a.get("_afk_sync", {}).get("history", []), b.get("_afk_sync", {}).get("history", []))
    a.pop("_afk_sync", None), b.pop("_afk_sync", None)
    if a != b:
        raise AssertionError("afk-core cloud payload differs from the reference")


def _same_history(a, b):
    """History rows match; the added keys are a set in the reference."""
    if [r[:2] + [sorted(r[2])] + r[3:] for r in a] != [r[:2] + [sorted(r[2])] + r[3:] for r in b]:
        raise AssertionError("afk-core cloud history differs from the reference")


def prepare_write(game, head, rev, history, previous, op=None):
    """Build the same revision history for terminal and mobile clients."""
    op = op or secrets.token_hex(16)
    out = _rust(
        dict(do="prepare_write", game=game, head=head, rev=rev, history=list(history),
             previous=previous, op=op),
        game, head, rev, list(history), previous,
    )
    if out is not None:
        if _verifying():
            want = reference_prepare_write(game, head, rev, history, previous, op)
            _same_payload(want[0], out["payload"])
            _same_history(json.loads(json.dumps(want[1])), out["history"])
        return out["payload"], out["history"], out["op"]
    return reference_prepare_write(game, head, rev, history, previous, op)


def reference_prepare_write(game, head, rev, history, previous, op=None):
    history = list(history)
    if head:
        patch = {k: v for k, v in head.items() if k not in game or game[k] != v}
        history.insert(0, [rev, patch, list(game.keys() - head.keys()), previous])
    history = history[:12]
    op = op or secrets.token_hex(16)
    payload = pack(game, history, op)
    while history and (len(payload) > 3500000 or len(encode(history)) > 20000000):
        history.pop()
        payload = pack(game, history, op)
    return payload, history, op


def unpack(payload):
    out = _rust(dict(do="unpack", payload=payload), payload)
    if out is not None and not out.get("error"):
        if _verifying():
            want = reference_unpack(payload)
            if want[0] != out["game"] or want[2] != out["op"]:
                raise AssertionError("afk-core unpack differs from the reference")
        return out["game"], out["history"], out["op"]
    return reference_unpack(payload)  # errors are raised by the reference, with its text


def reference_unpack(payload):
    try:
        dec = zlib.decompressobj()
        raw = dec.decompress(base64.b64decode(payload, validate=True), 32 << 20)
        if not dec.eof:
            raise ValueError("Save cloud quá lớn hoặc bị cắt")
        game = json.loads(raw)
    except zlib.error:
        raise ValueError("Save cloud lỗi") from None
    meta = game.pop("_afk_sync", {})
    if game["hardcore"] or game["version"] != e.new()["version"]:
        raise ValueError("Save khác phiên bản hoặc chế độ")
    return game, meta.get("history", []), meta.get("op")


def revisions(game, history):
    for rev, patch, added, op in history:
        game = dict(game, **patch)
        for key in added:
            game.pop(key, None)
        yield rev, game


def replay_upgrade(base, local, latest):
    """Recognize a single upgrade by replaying it, then pay from the current wallet."""
    heroes = [i for i, n in enumerate(base["level"]) if local["level"][i] > n]
    if len(heroes) != 1 or local["stamp"] != base["stamp"]:
        return None
    h = heroes[0]
    if latest["level"][h] != base["level"][h] or h not in e.owned(latest):
        return None
    expected = copy.deepcopy(base)
    result = copy.deepcopy(latest)
    e.sync(result, max(local["stamp"], latest["stamp"]))
    if result["level"][h] != base["level"][h]:
        return None
    count = local["level"][h] - base["level"][h]
    if count > 10000:
        return None
    for _ in range(count):
        e.upgrade(expected, h)
        e.upgrade(result, h)
    if result["level"][h] != local["level"][h]:
        return None
    for key in expected.keys() | local.keys():
        if key not in {"_when", "history", "log"} and expected.get(key) != local.get(key):
            return None
    if local["log"] != base["log"] and local["log"]:
        e.log(result, local["log"][-1])
    result.pop("_when", None)
    return result


def reconcile(base, local, latest):
    """Replay only independent edits. Never infer inventory or currency arithmetic."""
    if base["seed"] != latest["seed"] or base["seed"] != local["seed"]:
        return None
    upgrade = replay_upgrade(base, local, latest)
    if upgrade is not None:
        return upgrade
    base, local, latest = map(copy.deepcopy, (base, local, latest))
    stamp = max(local["stamp"], latest["stamp"])
    for state in (base, local, latest):
        e.sync(state, stamp)
        state.pop("_when", None)
    cosmetic = {
        "compact",
        "effects",
        "hide_battle",
        "priority",
        "filter",
        "auto",
        "gate",
        "dungeon_tab",
        "mark_pick",
    }
    messages = {"log", "history"}
    volatile = {"elapsed"}
    # Only the time accumulator may differ by a rounding error.
    for state in (base, local, latest):
        state["pending"]["seconds"] = round(state["pending"]["seconds"], 5)

    def changed(g):
        return {k for k in base.keys() | g.keys() if base.get(k) != g.get(k)}

    left, right = changed(local), changed(latest)
    if (left - cosmetic - messages - volatile) and (right - cosmetic - messages - volatile):
        return None
    if any(local.get(k) != latest.get(k) for k in (left & right) - messages - volatile):
        return None
    # Keep the simulation and all its dependent fields together.
    source, target = (latest, local) if left - cosmetic - messages - volatile else (local, latest)
    for key in changed(source) & cosmetic:
        target[key] = source[key]
    if source["log"] != base["log"] and source["log"]:
        e.log(target, source["log"][-1])
    return target


class Direct(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args):
        return None


class Cloud:
    rev = 0
    head = None
    op = None
    history = ()
    pending = None
    sending = None
    notice = ""

    def __init__(self):
        env = {}
        for line in (CONFIG / "supabase.env").read_text().splitlines():
            name, _, value = line.partition("=")
            env[name.strip()] = value.strip().strip("'\"")
        self.url = env["SUPABASE_URL"].rstrip("/")
        self.key = env["SUPABASE_PUBLISHABLE_KEY"]
        self.secret = (CONFIG / "pair.key").read_text().strip()
        if not re.fullmatch(r"https://[a-z0-9]+\.supabase\.co", self.url):
            raise ValueError("Kiểm tra SUPABASE_URL")
        if not re.fullmatch("[a-f0-9]{64}", self.secret):
            raise ValueError("Kiểm tra pair.key")
        self.identity = hashlib.sha256((self.url + self.secret).encode()).hexdigest()
        self.last = time.monotonic()
        self.cache = e.HOME / ".cloud-cache"
        self.outbox = e.HOME / ".cloud-pending"

    def rpc(self, known, candidate=None):
        data = dict(pairing=self.secret, known=known, candidate=candidate)
        return self.request("afk_sync", data)

    def request(self, name, data):
        # AFK_CLOUD_ENDPOINT: tests point both CLIs at a local server.
        base = os.environ.get("AFK_CLOUD_ENDPOINT") or self.url
        req = urllib.request.Request(
            base + "/rest/v1/rpc/" + name,
            encode(data),
            {"apikey": self.key, "Content-Type": "application/json"},
        )
        try:
            with urllib.request.build_opener(Direct).open(req, timeout=6) as res:
                return json.load(res)
        except http.client.HTTPException as err:
            raise OSError("Kết nối Supabase bị ngắt") from err
        except urllib.error.HTTPError as err:
            raise OSError(f"Supabase HTTP {err.code} • kiểm tra SQL và pair.key") from None

    def read(self, known):
        result = self.rpc(known)
        return result if result["revision"] != known else None

    def accept(self, result):
        if not result or not result.get("payload"):
            raise ValueError("Cloud trống • chạy afk cloud init trên máy có save")
        game, history, op = unpack(result["payload"])
        e.team_cp(game)
        e.encounter(game)
        self.head = copy.deepcopy(game)
        self.history, self.op = history, op
        self.rev = result["revision"]
        self.last = time.monotonic()
        return game

    def load(self):
        return self.accept(self.read(-1))

    def send_write(self, game, op):
        """Perform the RPC without modifying the live revision or outbox."""
        payload, history, op = prepare_write(
            game, self.head, self.rev, self.history, self.op, op
        )
        return self.rpc(self.rev, payload), history, op

    def accept_write(self, game, result, history, op):
        if result["ok"]:
            self.rev = result["revision"]
            self.last = time.monotonic()
            self.head = copy.deepcopy(game)
            self.history, self.op = history, op
        else:
            self.conflicting = result
        return result["ok"]

    def write(self, game, op=None):
        return self.accept_write(game, *self.send_write(game, op))

    def checkpoint(self):
        atomic(
            self.cache,
            dict(
                identity=self.identity,
                revision=self.rev,
                payload=pack(self.head, self.history, self.op),
            ),
        )

    def start(self):
        if self.cache.exists():
            data = json.loads(self.cache.read_bytes())
            if data["identity"] == self.identity:
                self.accept(data)
        if self.outbox.exists():
            self.pending = json.loads(self.outbox.read_bytes())
            if self.pending["identity"] != self.identity:
                raise ValueError("Có save chờ đồng bộ của đội khác")
        try:
            if self.pending:
                return self.flush()
            game = self.load()
            self.checkpoint()
            return game
        except OSError:
            self.notice = "Offline • lưu trên máy, đang thử lại"
            if self.pending:
                return copy.deepcopy(self.pending["game"])
            if self.head:
                return copy.deepcopy(self.head)
            if e.SAVE.exists():
                return e.load()
            raise

    def stage(self, before, game, checkpoint=False):
        # Coalesce offline actions into one recoverable snapshot.
        prior = self.pending
        if prior and prior.get("checkpoint"):
            prior = None
        data = dict(
            identity=self.identity,
            rev=prior["rev"] if prior else self.rev,
            base=prior["base"] if prior else before,
            game=game,
            op=secrets.token_hex(16),
            checkpoint=checkpoint,
        )
        if prior:
            # If the previous upload was committed but its acknowledgement was
            # lost, our newer local snapshot already includes that operation.
            data["parent"] = prior.get("parent") or self.sending
        atomic(self.outbox, data)
        self.pending = copy.deepcopy(data)

    def flush(self):
        item = self.pending
        if not item:
            return None
        if self.rev != item["rev"] or not self.head:
            self.load()
        candidate = item["game"]
        self.notice = ""
        for _ in range(3):
            if item["op"] in [self.op, *(row[3] for row in self.history)]:
                break  # the server committed before a lost response
            parent_committed = (
                self.op and self.op == item.get("parent") and self.rev == item["rev"] + 1
            )
            if self.rev != item["rev"] and not parent_committed:
                if item.get("checkpoint"):
                    break  # A newer snapshot already includes the same elapsed time.
                candidate = reconcile(item["base"], item["game"], self.head)
                if candidate is None:
                    path = e.HOME / f"party-conflict-{time.time_ns()}.json"
                    atomic(path, item["game"])
                    self.notice = f"Xung đột • giữ bản máy tại {path.name}"
                    break
            if self.write(candidate, item["op"]):
                break
            self.accept(self.conflicting)
        else:
            raise OSError("Đang có thay đổi từ máy khác")
        self.checkpoint()
        self.outbox.unlink(missing_ok=True)
        self.pending = self.sending = None
        return copy.deepcopy(self.head)


def command(action, revision=None, yes=False):
    pending = e.HOME / ".cloud-pending"
    if action == "off":
        if pending.exists():
            raise ValueError("Còn dữ liệu chưa đồng bộ • chạy afk cloud sync trước")
        marker().unlink(missing_ok=True)
        print("Đã chuyển về local • giữ nguyên save trên cloud")
        return
    if action == "setup":
        CONFIG.mkdir(mode=0o700, parents=True, exist_ok=True)
        path = CONFIG / "pair.key"
        if not path.exists():
            with open(path, "x", opener=lambda p, f: os.open(p, f, 0o600)) as out:
                out.write(secrets.token_hex(32))
        digest = hashlib.sha256(path.read_text().strip().encode()).hexdigest()
        print(Path(__file__).with_name("cloud.sql").read_text().replace("VERIFIER", digest))
        print(Path(__file__).with_name("pair.sql").read_text())
        return
    remote = active()
    if action == "status":
        for conflict in sorted(e.HOME.glob("party-conflict-*.json")):
            print("Bản xung đột", conflict)
        print(
            "Cloud" if remote else "Local",
            "•",
            "Chờ gửi" if pending.exists() else "Không có hàng đợi",
        )
        print("Supabase revision", (remote or Cloud()).rpc(-1)["revision"])
        return
    if action in ("history", "restore", "sync"):
        if not remote:
            raise ValueError("Cloud chưa bật")
        if action == "sync":
            state = remote.start()
            if remote.pending or remote.notice.startswith("Offline"):
                raise OSError("Chưa đồng bộ được • đã giữ bản local")
            e.save(state)
            print(remote.notice or f"Đã đồng bộ revision {remote.rev}")
            return
        current = remote.load()
        versions = dict(revisions(current, remote.history))
        if action == "history":
            for n, g in [(remote.rev, current), *versions.items()]:
                print(
                    n,
                    time.strftime("%F %T", time.localtime(g["stamp"])),
                    "• Ải",
                    g["stage"],
                    "• Vàng",
                    g["gold"],
                )
            return
        if pending.exists() or not yes or revision not in versions:
            raise ValueError("Cần hàng đợi trống và afk cloud restore REV --yes")
        atomic(e.HOME / f"party-before-restore-{time.time_ns()}.json", current)
        state = versions[revision]
        state["stamp"] = time.time()
        if not remote.write(state):
            raise ValueError("Cloud vừa thay đổi • kiểm tra lại lịch sử")
        remote.checkpoint()
        e.save(state)
        print("Đã khôi phục", revision, "• revision mới", remote.rev)
        return
    if remote or pending.exists():
        raise ValueError("Cloud đã bật hoặc còn bản chờ gửi")
    remote = Cloud()
    if e.SAVE.exists():
        backup = e.HOME / f"party-before-cloud-{time.time_ns()}.json"
        shutil.copy2(e.SAVE, backup)
        print("Backup", backup)
    if action == "init":
        if not e.SAVE.exists():
            raise ValueError("Chưa có save local")
        if not remote.write(e.load()):
            raise ValueError("Cloud đã có save • dùng afk cloud join để tải về")
    else:
        e.save(remote.load())
    remote.checkpoint()
    marker().write_text(remote.identity)
    print("Đã bật cloud • revision", remote.rev)
