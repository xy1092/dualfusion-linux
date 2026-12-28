#!/usr/bin/env python3
"""Minimal HTTP+RPC bridge for testing ui/desktop/dist/index.html against dualfusiond."""
import argparse
import asyncio
import importlib.util
import json
import os
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DECKY_MAIN = ROOT.parent / "steamos-decky" / "main.py"
HTML_PATH = ROOT / "dist" / "index.html"

spec = importlib.util.spec_from_file_location("decky_main", DECKY_MAIN)
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--socket", required=True)
    p.add_argument("--port", type=int, default=0)
    args = p.parse_args()
    sock_path = Path(args.socket)
    os.environ["XDG_RUNTIME_DIR"] = str(sock_path.parent)
    if sock_path.name != "dualfusion.sock":
        target = sock_path.parent / "dualfusion.sock"
        if not target.exists():
            os.symlink(sock_path, target)

    plugin = mod.Plugin()
    html_bytes = HTML_PATH.read_bytes()

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, fmt, *a):
            pass

        def do_GET(self):
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(html_bytes)))
            self.end_headers()
            self.wfile.write(html_bytes)

        def do_POST(self):
            if self.path != "/rpc":
                self.send_error(404)
                return
            length = int(self.headers.get("Content-Length", "0"))
            body = json.loads(self.rfile.read(length).decode("utf-8"))
            method = body.get("method", "")
            rpc_args = body.get("args", [])
            fn = getattr(plugin, method, None)
            if fn is None:
                reply = {"status": "error", "code": "unknown_method", "message": method}
            else:
                reply = asyncio.run(fn(*rpc_args))
            out = json.dumps(reply).encode("utf-8")
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(out)))
            self.end_headers()
            self.wfile.write(out)

    server = ThreadingHTTPServer(("127.0.0.1", args.port), Handler)
    port = server.server_address[1]
    print(f"http://127.0.0.1:{port}/ ready", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
