"""Decky backend. Each call owns its v1 stream; never replay a mutation on EOF."""

import asyncio
import itertools
import json
import os
from contextlib import suppress
from pathlib import Path

MAX_LINE = 1024 * 1024
TIMEOUT = 2.0
START_HINT = "systemctl --user start dualfusiond.service"


def _runtime():
    return os.environ.get("XDG_RUNTIME_DIR") or f"/run/user/{os.getuid()}"


def _error(code, message):
    return {"status": "error", "code": code, "message": message}


async def _unit(action, name):
    # Only fixed user units, never a command or unit name supplied by the UI.
    try:
        proc = await asyncio.create_subprocess_exec(
            "systemctl", "--user", action, name,
            stdout=asyncio.subprocess.DEVNULL, stderr=asyncio.subprocess.DEVNULL,
            env={**os.environ, "XDG_RUNTIME_DIR": _runtime()},
        )
        try:
            return await asyncio.wait_for(proc.wait(), timeout=4)
        finally:
            if proc.returncode is None:
                with suppress(ProcessLookupError):
                    proc.kill()
                await proc.wait()
    except (OSError, asyncio.TimeoutError):
        return None


class Plugin:
    def __init__(self):
        self._ids = itertools.count(1)

    async def _main(self):
        # Decky can load before the user service. No persistent tasks to unload.
        pass

    async def _unload(self):
        pass

    async def _exchange(self, request, topic):
        line = json.dumps(request, allow_nan=False, separators=(",", ":")).encode() + b"\n"
        if len(line) > MAX_LINE:
            return _error("too_large", "Request exceeds the v1 line limit")
        reader, writer = await asyncio.open_unix_connection(
            str(Path(_runtime()) / "dualfusion.sock"), limit=MAX_LINE
        )
        try:
            writer.write(line)
            await writer.drain()
            acknowledged = False
            event = None
            while True:
                raw = await reader.readline()
                if not raw:
                    raise ConnectionError("Daemon closed the connection")
                if len(raw) > MAX_LINE or not raw.endswith(b"\n"):
                    raise ValueError("Invalid NDJSON frame length or terminator")
                frame = json.loads(raw.decode("utf-8"))
                if not isinstance(frame, dict):
                    raise ValueError("Expected an object")
                if "topic" in frame:
                    if not topic or frame["topic"] != topic:
                        continue
                    event = frame.get("data")
                    if not isinstance(event, dict):
                        raise ValueError("Invalid topic payload")
                elif frame.get("id") == request["id"]:
                    status = frame.get("status")
                    if status == "error":
                        return frame
                    if topic:
                        if status != "ok":
                            raise ValueError("Invalid subscription response")
                        acknowledged = True
                    else:
                        if request["op"] == "get_state":
                            if status != "state" or not isinstance(frame.get("data"), dict):
                                raise ValueError("Invalid state response")
                        elif status != "ok":
                            raise ValueError("Invalid command response")
                        if request["op"] == "profile_list" and not isinstance(frame.get("profiles"), list):
                            raise ValueError("Invalid profile list")
                        return frame
                if acknowledged and event is not None:
                    return {"status": "ok", "data": event}
        finally:
            writer.close()
            with suppress(OSError):
                await writer.wait_closed()

    async def _rpc(self, op, *, topic=None, **args):
        request = {**args, "id": next(self._ids), "version": "v1", "op": op}
        try:
            return await asyncio.wait_for(self._exchange(request, topic), TIMEOUT)
        except (OSError, asyncio.TimeoutError) as exc:
            return {
                **_error("offline", str(exc) or "Daemon timed out"),
                "online": False, "hint": START_HINT,
            }
        except (ValueError, TypeError, RecursionError) as exc:
            return _error("protocol", str(exc))

    async def get_state(self):
        return await self._rpc("get_state")

    async def get_control_meta(self):
        return await self._rpc("get_control_meta")

    async def poll_info(self):
        return await self._rpc("poll_info")

    async def set_usb_polling(self, enabled):
        return await self._rpc("set_usb_polling", enabled=enabled)

    async def get_daemon_health(self):
        reply = await self.get_state()
        if reply["status"] == "error":
            return reply
        state = reply["data"]
        overlay = await _unit("is-active", "dualfusion-overlay.service")
        return {
            "status": "ok", "online": True,
            "warnings": state.get("health_warnings", []),
            "overlay": {0: "active", 3: "inactive"}.get(overlay, "unknown"),
        }

    async def start_daemon(self):
        if await _unit("start", "dualfusiond.service") != 0:
            return {**_error("start_failed", "Check the DualFusion user service"), "hint": START_HINT}
        return await self.get_state()

    async def get_axes(self):
        return await self._rpc("subscribe", topic="telemetry", topics=["telemetry"], telemetry_hz=10)

    async def get_bt_debug(self):
        return await self._rpc("subscribe", topic="bt_debug", topics=["bt_debug"], telemetry_hz=1)

    async def set_mode(self, mode, transport="auto"):
        return await self._rpc("set_mode", mode=mode, transport=transport)

    async def set_paused(self, paused):
        return await self._rpc("set_paused", paused=paused)

    async def set_hide_physical(self, enabled):
        return await self._rpc("set_hide_physical", enabled=enabled)

    async def set_rumble(self, percent):
        return await self._rpc("set_rumble", percent=percent)

    async def set_speaker_volume(self, percent):
        return await self._rpc("set_speaker_volume", percent=percent)

    async def mute_target(self, target):
        return await self._rpc("mute_target", target=target)

    async def set_mic_mute(self, muted, target="controller"):
        return await self._rpc("set_mic_mute", muted=muted, target=target)

    async def set_audio_to_haptics(self, enabled, gain, lowpass_hz, threshold,
                                   highpass_hz=None, stereo_separation=None):
        config = dict(enabled=enabled, gain=gain, lowpass_hz=lowpass_hz, threshold=threshold)
        if highpass_hz is not None:
            config["highpass_hz"] = highpass_hz
        if stereo_separation is not None:
            config["stereo_separation"] = stereo_separation
        return await self._rpc("set_audio_to_haptics", **config)

    async def set_triggers(self, scope, sync, left, right):
        return await self._rpc("set_triggers", scope=scope, sync=sync, left=left, right=right)

    async def clear_global_triggers(self):
        return await self._rpc("clear_global_triggers")

    async def trigger_test(self, kind, duration_ms=600):
        return await self._rpc("trigger_test", kind=kind, duration_ms=duration_ms)

    async def speaker_test(self, duration_ms=600):
        return await self._rpc("speaker_test", duration_ms=duration_ms)

    async def profile_save_for_foreground(self, name):
        return await self._rpc("profile_save_for_foreground", name=name)

    async def profile_list(self):
        return await self._rpc("profile_list")

    async def get_app_settings(self):
        return await self._rpc("get_app_settings")

    async def set_app_settings(self, patch):
        return await self._rpc("set_app_settings", patch=patch)

    async def reset_app_settings(self):
        return await self._rpc("reset_app_settings")

    async def _profile(self, op, profile_id, **args):
        # Omitting the selector targets the editing profile. The envelope id is numeric.
        if profile_id is not None:
            args["profile_id"] = profile_id
        return await self._rpc(op, **args)

    async def profile_get(self, profile_id=None):
        return await self._profile("profile_get", profile_id)

    async def profile_export(self, profile_id=None):
        return await self._profile("profile_export", profile_id)

    async def profile_import(self, json, target_profile_id=None):
        if target_profile_id is None:
            return await self._rpc("profile_import", json=json)
        return await self._rpc("profile_import", json=json, target_profile_id=target_profile_id)

    async def profile_patch(self, patch, profile_id=None):
        return await self._profile("profile_patch", profile_id, patch=patch)

    async def profile_select(self, profile_id):
        return await self._rpc("profile_select", profile_id=profile_id)

    async def profile_delete(self, profile_id):
        return await self._rpc("profile_delete", profile_id=profile_id)

    async def profile_apply_desktop_preset(self, profile_id=None):
        return await self._profile("profile_apply_desktop_preset", profile_id)

    async def profile_clear_keyboard_preset(self, profile_id=None):
        return await self._profile("profile_clear_keyboard_preset", profile_id)

    async def profile_reset(self, profile_id=None):
        return await self._profile("profile_reset", profile_id)

    async def calibrate_gyro(self, reset=False):
        return await self._rpc("calibrate_gyro", reset=reset)

    async def get_system_health(self):
        return await self._rpc("get_system_health")

    async def get_ops_log(self, limit=None):
        if limit is None:
            return await self._rpc("get_ops_log")
        return await self._rpc("get_ops_log", limit=limit)

    async def clear_ops_log(self):
        return await self._rpc("clear_ops_log")

    async def get_diagnostics_report(self):
        return await self._rpc("get_diagnostics_report")

    async def set_audio_route(self, headset):
        return await self._rpc("audio_route", headset=headset)
