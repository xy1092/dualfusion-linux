"""Loopback-only static studio and one-request-per-connection IPC bridge."""
import argparse
import json
import os
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import socket
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parent
TYPES = {".html": "text/html", ".css": "text/css", ".js": "text/javascript"}
OPS = {
    "get_state", "set_mode", "set_paused", "set_hide_physical", "set_usb_polling",
    "set_rumble", "set_speaker_volume", "set_mic_mute", "mute_target",
    "set_audio_to_haptics", "speaker_test", "trigger_test", "profile_save_for_foreground",
    "get_app_settings", "set_app_settings", "profile_select", "profile_list", "profile_get", "profile_patch",
}


def rpc(request):
    runtime = os.getenv("XDG_RUNTIME_DIR")
    if not runtime:
        raise OSError("XDG_RUNTIME_DIR is unset")
    with socket.socket(socket.AF_UNIX) as client:
        client.settimeout(2)
        client.connect(str(Path(runtime) / "dualfusion.sock"))
        client.sendall(json.dumps(request, allow_nan=False).encode() + b"\n")
        with client.makefile("rb") as stream:
            return json.loads(stream.readline(1 << 20))


class Studio(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    timeout = 8

    def reply(self, code, data, mime="application/json"):
        if not isinstance(data, bytes):
            data = json.dumps(data).encode()
        self.send_response(code)
        self.send_header("Content-Type", mime + "; charset=utf-8")
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Content-Security-Policy",
                         "default-src 'self'; style-src 'self' 'unsafe-inline'; "
                         "img-src 'self' data:; frame-ancestors 'none'; base-uri 'none'")
        self.end_headers()
        self.wfile.write(data)

    def local(self):
        host = self.headers.get("Host")
        return (host in {f"{name}:{self.server.server_port}" for name in ("127.0.0.1", "localhost")}
                and self.headers.get("Origin") in (None, f"http://{host}"))

    def do_GET(self):
        if not self.local():
            return self.reply(403, {})
        path = urlsplit(self.path).path
        if path == "/api/ping":
            try:
                online = rpc({"id": 0, "op": "get_state"}).get("status") == "state"
            except (OSError, ValueError):
                online = False
            return self.reply(200, {"online": online})
        file = (ROOT / (path.lstrip("/") or "index.html")).resolve()
        if file.is_relative_to(ROOT) and file.suffix in TYPES and file.is_file():
            return self.reply(200, file.read_bytes(), TYPES[file.suffix])
        self.reply(404, {})

    def do_POST(self):
        if not self.local() or self.headers.get_content_type() != "application/json":
            return self.reply(403, {})
        if self.path != "/api/rpc":
            return self.reply(404, {})
        try:
            size = int(self.headers.get("Content-Length", "0"))
            if not 0 < size <= 65536:
                raise ValueError("Invalid length")
            request = json.loads(self.rfile.read(size))
            if not isinstance(request, dict) or request.get("op") not in OPS:
                raise ValueError("Unsupported op")
            request.setdefault("id", 1)
            response = rpc(request)
        except (ValueError, TypeError, RecursionError) as error:
            return self.reply(400, {"status": "error", "message": str(error)})
        except OSError as error:
            return self.reply(503, {"status": "error", "message": str(error)})
        self.reply(200, response)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=18450)
    with ThreadingHTTPServer(("127.0.0.1", parser.parse_args().port), Studio) as server:
        print(f"http://127.0.0.1:{server.server_port}", flush=True)
        server.serve_forever()
