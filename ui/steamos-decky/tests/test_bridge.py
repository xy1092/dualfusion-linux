"""Wire tests: run with python3 -m unittest discover -s ui/steamos-decky/tests -v."""

import asyncio
import inspect
import json
import os
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import AsyncMock, patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
import main


def line(frame):
    return json.dumps(frame, ensure_ascii=False).encode() + b"\n"


STATE = {
    "model": "dualsense_edge", "transport": "bluetooth",
    "polling": {"hz": 250, "p50_us": 4000, "p99_us": 4270},
    "foreground": {"source": "steam", "app_id": "2215430", "title": "游戏"},
    "health_warnings": ["check routing"],
}
DEBUG = {"packets_31": 18, "packets_32": 19, "packets_36": 20, "mic_packets": 21}


class BridgeTests(unittest.IsolatedAsyncioTestCase):
    async def asyncSetUp(self):
        tmp = tempfile.TemporaryDirectory(dir=ROOT)
        self.addCleanup(tmp.cleanup)
        self.enterContext(patch.dict(os.environ, XDG_RUNTIME_DIR=tmp.name))
        self.path = Path(tmp.name) / "dualfusion.sock"
        self.requests = []
        self.clients = set()
        self.reply = self.normal_reply
        self.server = await asyncio.start_unix_server(self.handle, self.path)
        self.plugin = main.Plugin()
        await self.plugin._main()

    async def asyncTearDown(self):
        await self.plugin._unload()
        self.server.close()
        await self.server.wait_closed()
        if self.clients:
            await asyncio.wait_for(asyncio.gather(*self.clients), 1)

    def normal_reply(self, req):
        ack = {"id": req["id"], "status": "ok"}
        if req["op"] == "get_state":
            return line(dict(ack, status="state", data=STATE))
        if req["op"] == "profile_list":
            return line(dict(ack, profiles=[{"id": "steam", "name": "游戏"}]))
        if req["op"] == "subscribe":
            return line(ack) + line({"topic": "bt_debug", "data": DEBUG})
        return line(ack)

    async def handle(self, reader, writer):
        task = asyncio.current_task()
        self.clients.add(task)
        try:
            raw = await reader.readline()
            req = json.loads(raw)
            self.requests.append(req)
            reply = self.reply(req)
            if reply is None:
                await reader.read()
            elif reply:
                writer.write(reply[:5])
                await writer.drain()
                await asyncio.sleep(0)
                writer.write(reply[5:])
                await writer.drain()
        finally:
            writer.close()
            await writer.wait_closed()
            self.clients.remove(task)

    async def test_every_callable_wire_shape(self):
        left = {"mode": "feedback", "position": 3, "strength": 6}
        right = {"mode": "off"}
        audio = dict(enabled=True, gain=1.25, lowpass_hz=180, threshold=0.05,
                     highpass_hz=30, stereo_separation=0.75)
        calls = {
            "get_state": {},
            "get_control_meta": {},
            "poll_info": {},
            "set_usb_polling": dict(enabled=False),
            "mute_target": dict(target={"named_target": "OBS"}),
            "clear_global_triggers": {},
            "profile_export": dict(profile_id="游戏"),
            "profile_import": dict(json='{"name":"游戏"}', target_profile_id="global"),
            "set_mode": dict(mode="virtual_ds5", transport="bluetooth"),
            "set_paused": dict(paused=True),
            "set_hide_physical": dict(enabled=False),
            "set_rumble": dict(percent=80),
            "set_speaker_volume": dict(percent=63),
            "set_mic_mute": dict(muted=True, target={"named_target": "OBS"}),
            "set_audio_to_haptics": audio,
            "set_triggers": dict(scope="profile", sync=False, left=left, right=right),
            "trigger_test": dict(kind="haptics_both", duration_ms=450),
            "speaker_test": dict(duration_ms=750),
            "profile_save_for_foreground": dict(name="游戏\n测试"),
            "profile_list": {},
            "get_app_settings": {},
            "set_app_settings": dict(patch={"auto_switch": False, "radial_trigger": "L1R1Options"}),
            "reset_app_settings": {},
            "profile_get": dict(profile_id="游戏"),
            "profile_patch": dict(patch={"left_stick": {"curve": {"Custom": 1.5}},
                                         "r2_trigger": {"rapid_trigger": None}}, profile_id="游戏"),
            "profile_select": dict(profile_id="游戏"),
            "profile_delete": dict(profile_id="游戏"),
            "profile_apply_desktop_preset": dict(profile_id="游戏"),
            "profile_clear_keyboard_preset": dict(profile_id="游戏"),
            "profile_reset": dict(profile_id="游戏"),
            "calibrate_gyro": dict(reset=True),
            "get_system_health": {},
            "get_ops_log": dict(limit=0),
            "clear_ops_log": {},
            "get_diagnostics_report": {},
            "set_audio_route": dict(headset=True),
        }
        public = {name for name, fn in inspect.getmembers(main.Plugin, inspect.iscoroutinefunction)
                  if not name.startswith("_")}
        self.assertEqual(public, set(calls) | {"get_axes", "get_bt_debug", "get_daemon_health", "start_daemon"})
        for serial, (op, args) in enumerate(calls.items(), start=1):
            with self.subTest(op=op):
                reply = await getattr(self.plugin, op)(*args.values())
                wire_op = "audio_route" if op == "set_audio_route" else op
                self.assertIs(type(self.requests[-1]["id"]), int)
                self.assertEqual(self.requests[-1], {"id": serial, "version": "v1", "op": wire_op, **args})
                self.assertEqual(reply["id"], serial)
                self.assertEqual(reply["status"], "state" if op == "get_state" else "ok")
                if op == "get_state":
                    self.assertEqual(reply["data"], STATE)
                if op == "profile_list":
                    self.assertEqual(reply["profiles"][0]["name"], "游戏")

    async def test_optional_fields_and_defaults(self):
        await self.plugin.set_audio_to_haptics(False, 0, 80, 0)
        self.assertNotIn("highpass_hz", self.requests[-1])
        self.assertNotIn("stereo_separation", self.requests[-1])
        await self.plugin.set_mode("direct")
        self.assertEqual(self.requests[-1]["transport"], "auto")
        await self.plugin.set_mic_mute(True)
        self.assertEqual(self.requests[-1]["target"], "controller")
        await self.plugin.speaker_test()
        self.assertEqual(self.requests[-1]["duration_ms"], 600)
        await self.plugin.trigger_test("triggers")
        self.assertEqual(self.requests[-1]["duration_ms"], 600)

    async def test_editing_profile_defaults_and_nested_patch(self):
        for op in ("profile_get", "profile_export", "profile_reset", "profile_apply_desktop_preset",
                   "profile_clear_keyboard_preset"):
            await getattr(self.plugin, op)()
            self.assertNotIn("profile_id", self.requests[-1])
        edits = {"id": "immutable", "gyro": {"mode": "RightStick"}}
        await self.plugin.profile_patch(edits)
        self.assertNotIn("profile_id", self.requests[-1])
        self.assertEqual(self.requests[-1]["patch"], edits)
        self.assertIs(type(self.requests[-1]["id"]), int)
        await self.plugin.get_ops_log()
        self.assertNotIn("limit", self.requests[-1])
        await self.plugin.calibrate_gyro()
        self.assertIs(self.requests[-1]["reset"], False)

    async def test_control_data_and_profile_transfer(self):
        profile = {"id": "游戏", "speaker_volume": -1, "override_native_triggers": False}
        document = json.dumps(profile, ensure_ascii=False, indent=2)
        poll = dict(requested_boot_jspoll=None, active_module_jspoll=0, measured_hz=None,
                    wired=False, simulated=False, can_toggle=True, pending=False, toggle_error=None)
        meta = dict(quick_remap_seq=1, radial_open=False, radial_close_seq=2, state_revision=3)
        for op, args, data in (
            ("get_control_meta", (), meta),
            ("poll_info", (), dict(poll, toggle_error="rebind failed")),
            ("set_usb_polling", (True,), dict(poll, pending=True)),
            ("clear_global_triggers", (), None),
            ("mute_target", ("default_system_mic",), {"muted": False}),
            ("profile_export", (), {"json": document}),
            ("profile_import", (document,), profile),
        ):
            with self.subTest(op=op):
                self.reply = lambda req: line({"id": req["id"], "status": "ok", "data": data})
                self.assertEqual((await getattr(self.plugin, op)(*args))["data"], data)
        self.assertNotIn("target_profile_id", self.requests[-1])
        self.assertEqual(self.requests[-1]["json"], document)

    async def test_profile_controls_and_auto_volume(self):
        bow = {"Bow": dict(start_zone=2, end_zone=6, force=6, snap=5)}
        fields = dict(speaker_volume=-1, gyro={"trigger_mode": "Suppress"}, guide_method="Native",
                      touchpad={"touch_split_click": True}, override_native_triggers=True,
                      adaptive_triggers=dict(sync=True, left=bow, right=bow))
        await self.plugin.profile_patch(fields, "steam")
        self.assertEqual(self.requests[-1], dict(id=1, version="v1", op="profile_patch",
                                                 patch=fields, profile_id="steam"))
        settings = dict(hud_anchor="top_center", language="zh_cn")
        await self.plugin.set_app_settings(settings)
        self.assertEqual(self.requests[-1]["patch"], settings)

    async def test_t11_data_and_errors_round_trip(self):
        for op, data in (
            ("get_app_settings", {"radial_anchor": "top_left", "slider_target": "speaker_vol"}),
            ("profile_get", {"id": "global", "gyro": {"activation": "Always"}}),
            ("get_system_health", {"hidraw_count": 0, "pipewire_online": True}),
            ("get_ops_log", [{"timestamp_us": 1000, "raw_input": "L2", "mapped_output": "按下"}]),
            ("get_diagnostics_report", {"report": "DualFusion\nPrivate data omitted"}),
        ):
            self.reply = lambda req: line({"id": req["id"], "status": "ok", "data": data})
            self.assertEqual((await getattr(self.plugin, op)())["data"], data)
        self.reply = lambda req: line({"id": req["id"], "status": "error",
                                       "code": "request", "message": "cannot delete global"})
        self.assertEqual((await self.plugin.profile_delete("global"))["message"], "cannot delete global")

    async def test_global_slope_and_independent_triggers(self):
        left = dict(mode="slope_feedback", position=1, end_position=9, strength=2, end_strength=8)
        right = dict(mode="vibration", position=2, amplitude=5, frequency_hz=24)
        await self.plugin.set_triggers("global", False, left, right)
        self.assertEqual(self.requests[-1], dict(id=1, version="v1", op="set_triggers",
                                                 scope="global", sync=False, left=left, right=right))

    async def test_axes_sample_only_from_telemetry(self):
        sample = dict(lx=0, ly=128, rx=255, ry=64, l2=42, r2=200)
        self.reply = lambda req: (
            line({"topic": "bt_debug", "data": DEBUG})
            + line({"topic": "telemetry", "data": sample})
            + line({"id": req["id"], "status": "ok"})
        )
        self.assertEqual(await self.plugin.get_axes(), {"status": "ok", "data": sample})
        self.assertEqual(self.requests, [dict(id=1, version="v1", op="subscribe",
                                             topics=["telemetry"], telemetry_hz=10)])

    async def test_bt_subscription_both_orders_and_unrelated_events(self):
        for early in (False, True):
            def stream(req):
                ack = line({"status": "ok", "id": req["id"]})
                event = line({"topic": "bt_debug", "data": DEBUG})
                return line({"topic": "state", "data": STATE}) + (event + ack if early else ack + event)

            self.reply = stream
            self.assertEqual(await self.plugin.get_bt_debug(), {"status": "ok", "data": DEBUG})
            req = self.requests[-1]
            self.assertEqual(req["op"], "subscribe")
            self.assertEqual(req["topics"], ["bt_debug"])
            self.assertEqual(req["telemetry_hz"], 1)

    async def test_daemon_health_and_overlay(self):
        for code, label in [(0, "active"), (3, "inactive"), (None, "unknown")]:
            with patch.object(main, "_unit", return_value=code) as unit:
                result = await self.plugin.get_daemon_health()
                unit.assert_awaited_once_with("is-active", "dualfusion-overlay.service")
            self.assertTrue(result["online"])
            self.assertEqual(result["overlay"], label)
            self.assertEqual(result["warnings"], STATE["health_warnings"])
            self.assertEqual(self.requests[-1]["op"], "get_state")

    async def test_explicit_start_only_and_failure(self):
        with patch.object(main, "_unit", return_value=0) as unit:
            self.assertEqual((await self.plugin.start_daemon())["data"], STATE)
            unit.assert_awaited_once_with("start", "dualfusiond.service")
        with patch.object(main, "_unit", return_value=1):
            self.assertEqual((await self.plugin.start_daemon())["code"], "start_failed")
        self.assertEqual(len(self.requests), 1)

    async def test_systemctl_is_not_a_shell_or_user_supplied_command(self):
        proc = AsyncMock(returncode=0)
        proc.wait.return_value = 0
        with patch("asyncio.create_subprocess_exec", return_value=proc) as run:
            await self.plugin.start_daemon()
            self.assertEqual(run.call_args.args, ("systemctl", "--user", "start", "dualfusiond.service"))

    async def test_offline_then_restart(self):
        self.server.close()
        await self.server.wait_closed()
        with patch.object(main, "_unit") as unit:
            result = await self.plugin.get_daemon_health()
            unit.assert_not_awaited()
        self.assertFalse(result["online"])
        self.assertEqual(result["code"], "offline")
        self.assertEqual(result["hint"], main.START_HINT)
        self.server = await asyncio.start_unix_server(self.handle, self.path)
        self.assertEqual((await self.plugin.get_state())["data"], STATE)

    async def test_error_propagation_and_id_filter(self):
        self.reply = lambda req: line({"id": 99, "status": "ok"}) + line({
            "status": "error", "id": req["id"], "code": "request", "message": "unsupported"
        })
        for fn in (self.plugin.get_bt_debug, self.plugin.speaker_test):
            result = await fn()
            self.assertEqual(result["code"], "request")
            self.assertEqual(result["message"], "unsupported")

    async def test_timeout_eof_and_no_mutation_replay(self):
        for raw in (None, b""):
            self.reply = lambda req: raw
            with patch.object(main, "TIMEOUT", 0.1):
                self.assertEqual((await self.plugin.trigger_test("haptics_left"))["code"], "offline")
        self.assertEqual(len(self.requests), 2)

    async def test_invalid_json_wrong_shapes_and_truncated_lines(self):
        for raw in (b"not json\n", b"\xff\n", b"[]\n", b'{"status":"ok"}', b"x" * 1025 + b"\n"):
            self.reply = lambda req: raw
            with patch.object(main, "MAX_LINE", 1024):
                self.assertEqual((await self.plugin.get_state())["code"], "protocol")
        self.reply = lambda req: line({"id": req["id"], "status": "ok"})
        self.assertEqual((await self.plugin.get_state())["code"], "protocol")
        self.assertEqual((await self.plugin.profile_list())["code"], "protocol")

    async def test_no_debug_sample_without_matching_ack(self):
        self.reply = lambda req: line({"topic": "bt_debug", "data": DEBUG}) + line({
            "id": req["id"], "status": "error", "code": "disabled", "message": "not subscribed"
        })
        self.assertEqual((await self.plugin.get_bt_debug())["code"], "disabled")
        self.reply = lambda req: line({"id": req["id"], "status": "ok"}) + line({
            "topic": "bt_debug", "data": None
        })
        self.assertEqual((await self.plugin.get_bt_debug())["code"], "protocol")

    async def test_outgoing_frame_guard(self):
        with patch.object(main, "MAX_LINE", 128):
            reply = await self.plugin.profile_save_for_foreground("超" * 128)
        self.assertEqual(reply["code"], "too_large")
        reply = await self.plugin.set_audio_to_haptics(True, float("nan"), 120, 0)
        self.assertEqual(reply["code"], "protocol")
        self.assertEqual(self.requests, [])

    async def test_cancellation_closes_subscription(self):
        self.reply = lambda req: None
        task = asyncio.create_task(self.plugin.get_bt_debug())
        async with asyncio.timeout(1):
            while not self.requests:
                await asyncio.sleep(0)
            task.cancel()
            with self.assertRaises(asyncio.CancelledError):
                await task
            while self.clients:
                await asyncio.sleep(0)
        self.reply = self.normal_reply
        self.assertEqual((await self.plugin.get_state())["data"], STATE)

    async def test_concurrent_calls_use_distinct_streams(self):
        replies = await asyncio.gather(self.plugin.get_state(), self.plugin.get_bt_debug(),
                                       self.plugin.set_rumble(10), self.plugin.profile_list())
        self.assertEqual(len({r["id"] for r in self.requests}), 4)
        self.assertEqual(replies[0]["data"], STATE)
        self.assertEqual(replies[1]["data"], DEBUG)
        self.assertEqual(replies[2]["status"], "ok")
        self.assertEqual(replies[3]["profiles"][0]["id"], "steam")
