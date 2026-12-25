#!/usr/bin/env python3
"""Local Decky host. Build with npm ci && npm run build first. RPCs are LIVE."""

import argparse
import asyncio
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import inspect
import json
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from main import MAX_LINE, Plugin

FILES = {
    "/": "tests/preview.html",
    "/preview.js": "tests/preview.js",
    "/dist/index.js": "dist/index.js",
    "/react.js": "node_modules/react/umd/react.production.min.js",
    "/react-dom.js": "node_modules/react-dom/umd/react-dom.production.min.js",
}


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass  # State and telemetry refresh continuously.

    def send(self, mime, data):
        self.send_response(200)
        self.send_header("Content-Type", mime + "; charset=utf-8")
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Frame-Options", "DENY")
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        if self.path not in FILES:
            return self.send_error(404)
        self.send("text/html" if self.path == "/" else "text/javascript",
                  (ROOT / FILES[self.path]).read_bytes())

    def do_POST(self):
        # These actions can persist settings. Only the local page can submit RPCs.
        host = f"127.0.0.1:{self.server.server_port}"
        if (self.path != "/rpc" or self.headers.get("Host") != host
                or self.headers.get("Origin") != "http://" + host
                or self.headers.get_content_type() != "application/json"):
            return self.send_error(403)
        try:
            size = int(self.headers.get("Content-Length", "0"))
            if not 0 < size <= MAX_LINE:
                return self.send_error(413)
            body = json.loads(self.rfile.read(size))
            if not isinstance(body, dict) or not isinstance(body.get("args"), list):
                return self.send_error(400)
            method = self.server.methods[body["method"]]
            result = asyncio.run(method(*body["args"]))
            data = json.dumps(result, allow_nan=False).encode()
        except (KeyError, TypeError, ValueError, RecursionError):
            return self.send_error(400)
        self.send("application/json", data)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=18451)
    parser.add_argument("--socket", type=Path, help="override the daemon socket (including its filename)")
    args = parser.parse_args()
    for path in FILES.values():
        if not (ROOT / path).is_file():
            parser.error(f"Missing {path}; run npm ci && npm run build in {ROOT}")

    with TemporaryDirectory() as runtime, ThreadingHTTPServer(("127.0.0.1", args.port), Handler) as server:
        if args.socket:
            # Keep main.py's normal XDG resolution even for non-standard socket names.
            (Path(runtime) / "dualfusion.sock").symlink_to(args.socket.absolute())
            os.environ["XDG_RUNTIME_DIR"] = runtime
        plugin = Plugin()
        server.methods = {name: fn for name, fn in inspect.getmembers(plugin, inspect.iscoroutinefunction)
                          if not name.startswith("_")}
        if args.socket:
            del server.methods["start_daemon"]  # Never start a host service for a custom socket.
        print(f"http://127.0.0.1:{server.server_port}/ — LIVE Decky RPCs", flush=True)
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass


if __name__ == "__main__":
    main()
