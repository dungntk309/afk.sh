"""Send invalidations only. Authenticated RPC remains the source of game data."""

import asyncio
import hashlib
import json
import secrets
from urllib.parse import urlencode


class Realtime:
    def __init__(self, remote):
        self.remote = remote
        self.wake = asyncio.Event()
        self.ws = None
        self.topic = (
            "realtime:afk-" + hashlib.sha256(("notify:" + remote.secret).encode()).hexdigest()
        )

    async def send(self, ws, event, payload, topic=None):
        ref = secrets.token_hex(6)
        await ws.send(
            json.dumps(dict(topic=topic or self.topic, event=event, payload=payload, ref=ref))
        )
        return ref

    async def notify(self):
        if self.ws:
            try:
                await asyncio.wait_for(
                    self.send(
                        self.ws, "broadcast", dict(type="broadcast", event="changed", payload={})
                    ),
                    1,
                )
            except Exception:
                self.ws = None

    async def run(self):
        try:
            from websockets.asyncio.client import connect
        except ImportError:
            return  # source checkouts without extras use HTTP fallback
        url = (
            "wss://"
            + self.remote.url[8:]
            + "/realtime/v1/websocket?"
            + urlencode(dict(apikey=self.remote.key, vsn="1.0.0"))
        )
        delay = 2
        while True:
            try:
                async with connect(url, open_timeout=6, close_timeout=1) as ws:
                    ref = await self.send(
                        ws,
                        "phx_join",
                        {
                            "config": {
                                "broadcast": {"ack": False, "self": False},
                                "presence": {"enabled": False},
                                "postgres_changes": [],
                                "private": False,
                            }
                        },
                    )
                    while True:
                        msg = json.loads(await asyncio.wait_for(ws.recv(), 8))
                        if msg.get("ref") == ref and msg["event"] == "phx_reply":
                            if msg["payload"]["status"] != "ok":
                                raise OSError("Join failed")
                            break
                    self.ws = ws
                    delay = 2
                    self.wake.set()
                    deadline = asyncio.get_running_loop().time() + 20
                    while True:
                        remaining = deadline - asyncio.get_running_loop().time()
                        try:
                            msg = json.loads(await asyncio.wait_for(ws.recv(), max(0, remaining)))
                        except asyncio.TimeoutError:
                            await self.send(ws, "heartbeat", {}, "phoenix")
                            deadline = asyncio.get_running_loop().time() + 20
                            continue
                        if msg["event"] in ("phx_error", "phx_close"):
                            break
                        if msg["event"] == "broadcast" and msg["topic"] == self.topic:
                            self.wake.set()
            except Exception:
                pass  # never log the websocket URL or publishable key
            finally:
                self.ws = None
            await asyncio.sleep(delay)
            delay = min(60, delay * 2)
