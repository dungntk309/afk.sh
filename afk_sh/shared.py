"""One local writer per save directory with independent terminal renderers."""

import asyncio
import json
import os
import secrets
import socket
import subprocess
import sys
import threading
import time
from contextlib import nullcontext
from pathlib import Path

from afk_sh import cli
from afk_sh import engine as e
from afk_sh.cloud import active, atomic
from afk_sh.realtime import Realtime

TCP = os.name == "nt" or os.getenv("AFK_TRANSPORT") == "tcp"
OFFLINE = "Chưa gửi được lên cloud • đã lưu trên máy, sẽ thử lại"


def endpoint():
    return e.HOME / ("party.port" if TCP else "party.sock")


def encode(data):
    return json.dumps(data, ensure_ascii=False, separators=(",", ":")).encode() + b"\n"


class Party:
    def __init__(self, hardcore, remote):
        self.remote = remote
        self.live = Realtime(remote) if remote else None
        self.game = remote.start() if remote else e.load()
        self.game["hardcore"] = hardcore
        self.before = e.snapshot(self.game)
        self.version = 0
        self.saved = time.monotonic()
        self.clients = 0
        self.lock = asyncio.Lock()
        self.upload = asyncio.Lock()
        self.done = asyncio.Event()
        self.notice = remote.notice if remote else ""
        self.token = secrets.token_hex(32)
        self.stopping = False

    def tick(self):
        e.sync(self.game, time.time())
        if time.monotonic() - self.saved >= 10:
            self.save()

    def save(self):
        e.save(self.game)
        self.saved = time.monotonic()

    async def refresh(self):
        remote = self.remote
        while True:
            try:
                timeout = 3 if remote.pending or not self.live.ws else 30
                try:
                    await asyncio.wait_for(self.live.wake.wait(), timeout)
                except asyncio.TimeoutError:
                    pass
                self.live.wake.clear()
                if self.stopping:
                    return
                if remote.pending:
                    async with self.upload:
                        await self.upload_pending()
                    continue
                observed = remote.rev
                result = await asyncio.to_thread(remote.read, observed)
                async with self.lock:
                    if remote.pending or remote.rev != observed:
                        continue
                    if self.stopping:
                        return
                    if result:
                        previous = self.game
                        self.game = remote.accept(result)
                        remote.checkpoint()
                        # Do not invalidate a menu on an idle checkpoint.
                        stamp = max(previous["stamp"], self.game["stamp"])
                        e.sync(previous, stamp)
                        e.sync(self.game, stamp)
                        if any(
                            previous.get(k) != self.game.get(k)
                            for k in previous.keys() | self.game.keys()
                            if k not in {"_when", "elapsed", "pending"}
                        ):
                            self.version += 1
                        self.save()
                    if not self.notice.startswith("Xung đột"):
                        self.notice = ""
                    if time.monotonic() - remote.last >= 300:
                        await self.publish(self.game, checkpoint=True, background=True)
            except (OSError, ValueError, KeyError):
                self.notice = "Cloud mất kết nối • đang thử lại"

    async def upload_pending(self):
        """Send an immutable outbox snapshot without holding the gameplay lock."""
        remote = self.remote
        async with self.lock:
            item = remote.pending
            if self.stopping or not item:
                return
            if item["rev"] != remote.rev or not remote.head:
                await self.flush()
                return
            remote.sending = item["op"]
        try:
            reply = await asyncio.to_thread(remote.send_write, item["game"], item["op"])
        except OSError:
            self.notice = OFFLINE
            return
        async with self.lock:
            remote.sending = None
            if not remote.accept_write(item["game"], *reply):
                # Preserve existing reconciliation and conflict backups.
                remote.accept(remote.conflicting)
                await self.flush()
                return
            remote.checkpoint()
            if remote.pending is item:
                remote.outbox.unlink(missing_ok=True)
                remote.pending = None
            else:
                # More keys arrived while sending. Rebase the durable queue
                # onto our acknowledged revision, never replace the live game.
                newer = dict(remote.pending, rev=remote.rev, base=item["game"], parent=None)
                atomic(remote.outbox, newer)
                remote.pending = newer
                self.live.wake.set()
            self.notice = remote.notice = ""
        await self.live.notify()

    async def flush(self):
        remote = self.remote
        try:
            op = remote.pending["op"]
            state = await asyncio.to_thread(remote.flush)
            if state is not None:
                if remote.op != op or state != self.game:
                    self.version += 1
                self.game = state
                self.tick()
                self.save()
                self.notice = remote.notice
                await self.live.notify()
        except (OSError, ValueError, KeyError):
            self.notice = OFFLINE
        return self.notice

    async def publish(self, candidate, checkpoint=False, *, background=False):
        candidate.pop("_when", None)
        candidate.pop("_away", None)
        remote = self.remote
        queued = remote and remote.pending
        if remote:
            remote.stage(self.game, candidate, checkpoint)

        self.game = candidate
        if not checkpoint:
            self.version += 1
        self.save()
        if remote:
            if background:
                self.live.wake.set()
                return ""
            if queued and not checkpoint:
                return OFFLINE
            return await self.flush()
        return ""

    async def save_now(self):
        """Called under the party lock after tick, never from a stale UI snapshot."""
        try:
            self.save()
        except OSError:
            return "⚠ Không lưu được trên máy • kiểm tra ổ đĩa"
        if not self.remote:
            return "✓ Đã lưu Local"
        try:
            if self.remote.pending:
                warning = await self.flush()
            elif self.notice.startswith("Xung đột"):
                return self.notice
            else:
                warning = await self.publish(self.game, checkpoint=True)
        except OSError:
            return "⚠ Đã lưu Local • không ghi được hàng đợi cloud"
        if self.remote.pending:
            return "⚠ Đã lưu Local • Chờ đồng bộ Cloud"
        return warning or "✓ Đã lưu Local & Cloud"

    async def client(self, reader, writer):
        if TCP:
            try:
                key = await asyncio.wait_for(reader.readline(), 3)
                if not secrets.compare_digest(key, encode(self.token)):
                    writer.close()
                    return
            except (OSError, ValueError, asyncio.TimeoutError):
                writer.close()
                return
        if self.stopping:
            writer.close()
            return
        self.clients += 1
        acknowledged = False
        try:
            while line := await reader.readline():
                op, version = json.loads(line)
                # Explicit saves and final close wait for any in-flight RPC.
                async with self.upload if op == "save" else nullcontext(), self.lock:
                    self.tick()
                    if op == "save":
                        writer.write(encode(await self.save_now()))
                        await writer.drain()
                        continue
                    if op == "close":
                        acknowledged = True
                        break
                    compact = isinstance(version, list) and len(version) == 2
                    if compact:
                        version, length = version
                    conflict = op == "begin" and version != self.version
                    state = self.game
                    # Between actions a tick can only append boss loot. A version
                    # change or a different length requires the full inventory.
                    if compact and version == self.version and length == len(state["bag"]):
                        state = dict(state)
                        del state["bag"]
                    writer.write(encode([self.version, state, self.before, self.notice, conflict]))
                    self.before = None
                    await writer.drain()
                    if op == "begin" and not conflict:
                        change = json.loads(await asyncio.wait_for(reader.readline(), 10))
                        error = (
                            await self.publish(change, background=True) if change is not None else ""
                        )
                        writer.write(encode([self.version, error]))
                        await writer.drain()
        except (ConnectionError, ValueError, asyncio.TimeoutError):
            pass
        finally:
            self.clients -= 1
            last = not self.clients
            try:
                if last:
                    self.stopping = True
                    self.server.close()
                    endpoint().unlink(missing_ok=True)
                    async with self.upload, self.lock:
                        self.save()
                        if self.remote:
                            if self.remote.pending:
                                await self.flush()
                            elif not self.notice.startswith("Xung đột"):
                                await self.publish(self.game, checkpoint=True)
                if acknowledged:
                    writer.write(encode(self.notice))
                    await writer.drain()
            finally:
                writer.close()
                if last:
                    self.done.set()

    async def run(self):
        endpoint().unlink(missing_ok=True)
        if TCP:
            self.server = await asyncio.start_server(self.client, "127.0.0.1", 0, limit=8 << 20)
            atomic(endpoint(), [self.server.sockets[0].getsockname()[1], self.token])
        else:
            self.server = await asyncio.start_unix_server(
                self.client, path=endpoint(), limit=8 << 20
            )
        async with self.server:
            tasks = []
            if self.remote:
                tasks = [asyncio.create_task(self.refresh()), asyncio.create_task(self.live.run())]
            try:
                try:
                    await asyncio.wait_for(self.done.wait(), 30)
                except asyncio.TimeoutError:
                    if self.clients or self.stopping:
                        await self.done.wait()
            finally:
                for task in tasks:
                    task.cancel()
                await asyncio.gather(*tasks, return_exceptions=True)
                endpoint().unlink(missing_ok=True)


def connect():
    sock = socket.socket(socket.AF_INET if TCP else socket.AF_UNIX)
    sock.settimeout(30)
    try:
        if TCP:
            port, token = json.loads(endpoint().read_bytes())
            sock.connect(("127.0.0.1", port))
            sock.sendall(encode(token))
        else:
            sock.connect(str(endpoint()))
        return sock
    except BaseException:
        sock.close()
        raise


def launch(hardcore):
    env = os.environ.copy()
    if env.get("AFK_MOD"):
        env["AFK_MOD"] = str(Path(env["AFK_MOD"]).resolve())
    binary = Path(__file__).resolve().parent / "bin" / "afk"
    if not binary.is_file():
        binary = Path(__file__).resolve().parents[1] / "cli/target/release/afk"
    command = [sys.executable, "-m", "afk_sh.shared"]
    if (
        os.name != "nt"
        and not env.get("AFK_MOD")
        and env.get("AFK_CORE") not in ("python", "verify")
        and binary.is_file()
        and os.access(binary, os.X_OK)
    ):
        command = [str(binary), "__shared"]
    return subprocess.Popen(
        [*command, str(e.HOME.resolve()), str(int(hardcore))],
        env=env,
        cwd=Path(__file__).resolve().parents[1],
        start_new_session=os.name != "nt",
        creationflags=subprocess.CREATE_NO_WINDOW if os.name == "nt" else 0,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )


class Session:
    def __init__(self, hardcore=False):
        proc = None
        retry = 0
        deadline = time.monotonic() + 30
        while True:
            try:
                self.sock = connect()
                break
            except (FileNotFoundError, ConnectionRefusedError, ConnectionResetError):
                if time.monotonic() >= deadline:
                    raise SystemExit("Không kết nối được AFK daemon")
                if proc and proc.poll() is not None:
                    error = proc.stderr.read().decode(errors="replace").strip()
                    proc.stderr.close()
                    if proc.returncode not in (0, 75):
                        raise SystemExit(error or "Daemon chưa sẵn sàng")
                    proc = None
                if not proc and time.monotonic() >= retry:
                    proc = launch(hardcore)
                    retry = time.monotonic() + 0.4
                time.sleep(0.05)
        if proc:
            proc.stderr.close()
            threading.Thread(target=proc.wait, daemon=True).start()
        self.stream = self.sock.makefile("rb")
        self.version = -1
        self.pending = None
        self.notice = ""

    def call(self, data):
        self.sock.sendall(encode(data))
        line = self.stream.readline()
        if not line:
            raise ConnectionError("Daemon đã đóng • mở lại afk")
        return json.loads(line)

    def save_now(self):
        result = self.call(["save", self.version])
        if not isinstance(result, str):
            return "Đóng các phiên afk cũ rồi mở lại để dùng F5"
        return result

    def frame(self, game, op="get"):
        previous = self.version
        error = ""
        request = self.version
        # An older daemon ignores the extra get metadata. Only send it on
        # begin once the daemon has demonstrated support for compact responses.
        if (op == "get" or getattr(self, "compact", False)) and self.pending is None and "bag" in game:
            request = [self.version, len(game["bag"])]
        if self.pending is not None:
            changed = self.pending != encode(game)
            self.pending = None
            self.version, error = self.call(game if changed else None)
            previous = request = self.version
        self.version, state, before, notice, conflict = self.call([op, request])
        if "bag" not in state:
            self.compact = True
            state["bag"] = game["bag"]
        # Preserve item references used by the forge, inventory and loot cards.
        for field in ("bag", "gear"):
            if field in game and game[field] == state[field]:
                state[field] = game[field]
        game.clear()
        game.update(state)
        if before:
            summary = e.away(before, game)
            if summary:
                game["_away"] = (summary, before)
        if op == "begin" and not conflict:
            self.pending = encode(game)
        self.notice = error or ("Đội vừa thay đổi • thử lại" if conflict else notice)
        return conflict or self.version != previous or error.startswith("Xung đột")

    def close(self):
        if self.sock.fileno() < 0:
            return
        try:
            if self.pending is not None:
                self.call(None)
            message = self.call(["close", self.version])
            if message:
                print(message, file=sys.stderr)
        except (OSError, ValueError):
            print("Không xác nhận được lần lưu cuối • kiểm tra afk cloud status", file=sys.stderr)
        finally:
            self.stream.close()
            self.sock.close()


class SharedGame(dict):
    shared = True


def play(args):
    from afk_sh import ui

    session = Session(args.hardcore)
    try:
        game = SharedGame()
        session.frame(game)
        args.session = session
        ui.main(game, args)
    finally:
        session.close()


if __name__ == "__main__":
    os.umask(0o077)
    e.HOME = Path(sys.argv[1])
    e.SAVE = e.HOME / "party.json"
    try:
        handle = cli.lock()
    except SystemExit:
        sys.exit(75)
    with handle:
        try:
            asyncio.run(Party(bool(int(sys.argv[2])), active()).run())
        except (OSError, ValueError, KeyError) as exc:
            sys.exit(f"AFK • {exc}")
