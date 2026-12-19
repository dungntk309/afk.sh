"""Start a local preview, reusing a matching server without touching other processes."""

import errno
import http.client
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "docs/play"
HOST = "127.0.0.1"


class PreviewServer(ThreadingHTTPServer):
    # Chromium requests the sprite sheets and worker concurrently.
    request_queue_size = 128


def serving_game(port):
    client = http.client.HTTPConnection(HOST, port, timeout=1)
    try:
        client.request("GET", "/sw.js")
        response = client.getresponse()
        expected = (ROOT / "sw.js").read_bytes()
        return response.status == 200 and response.read(len(expected) + 1) == expected
    except (OSError, http.client.HTTPException):
        return False
    finally:
        client.close()


def main():
    handler = partial(SimpleHTTPRequestHandler, directory=str(ROOT))
    for port in range(8759, 8770):
        url = f"http://{HOST}:{port}/"
        try:
            server = PreviewServer((HOST, port), handler)
        except OSError as exc:
            if exc.errno != errno.EADDRINUSE:
                raise
            if serving_game(port):
                print("AFK.sh đang chạy tại", url)
                return
            continue
        with server:
            print("Mở AFK.sh tại", url, flush=True)
            try:
                server.serve_forever()
            except KeyboardInterrupt:
                pass
        return
    raise SystemExit("Các cổng 8759–8769 đều đang bận.")


if __name__ == "__main__":
    main()
