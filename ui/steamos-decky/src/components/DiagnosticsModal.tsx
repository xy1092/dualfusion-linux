import { DialogBody, DialogButton, DialogHeader, ModalRoot } from "@decky/ui";
import { useState } from "react";
import { api, run, useLive } from "../bridge";

const row = { display: "flex", gap: 8, marginTop: 12 };

function Overview() {
  const state = useLive(api.state, true, 750);
  const debug = useLive(api.debug, true, 750);
  const health = useLive(api.health, true, 0);
  const polling = state.value?.status === "state" ? state.value.data.polling : undefined;
  const bt = debug.value?.status === "ok" ? debug.value.data : undefined;
  const status = health.value?.status === "ok" ? health.value : undefined;
  const system = useLive(api.systemHealth, true, 5000);
  const checks = system.value?.status === "ok" ? system.value.data : undefined;
  const error = [state, debug, health, system].map(r => r.error ||
    (r.value?.status === "error" ? r.value.message : "")).find(Boolean);

  return <>
    {error && <p role="alert">{error}</p>}
    <div style={{ fontVariantNumeric: "tabular-nums", lineHeight: 1.65 }}>
      <strong>{polling ? `${polling.hz} Hz` : "Waiting for controller…"}</strong>
      {polling && `　p50 ${polling.p50_us} μs　p99 ${polling.p99_us} μs`}
      <div>Overlay service · {status?.overlay ?? "unknown"}</div>
      <div style={{ color: "#7DD3FC", marginTop: 10 }}>Bluetooth · {bt?.opus_version ?? "—"}</div>
      <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 4 }}>
        <span>0x31 · State　{bt?.packets_31 ?? "—"}</span>
        <span>0x32 · HD haptics　{bt?.packets_32 ?? "—"}</span>
        <span>0x36 · Audio　{bt?.packets_36 ?? "—"}</span>
        <span>0xD4 · Mic　{bt?.mic_packets ?? "—"}</span>
      </div>
      <div>Write errors · {bt?.write_errors ?? "—"}</div>
      {status?.warnings.map(warning => <div key={warning} style={{ color: "#FDBA74" }}>{warning}</div>)}
    </div>
    {checks && <>
      <h4>System health · v{checks.version}</h4>
      <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 6 }}>
        <Check label="uhid" ok={checks.uhid_accessible} />
        <Check label="uinput" ok={checks.uinput_accessible} />
        <Check label={`hidraw · ${checks.hidraw_count}`} ok={checks.hidraw_count > 0} />
        <Check label="usbhid.jspoll=1" ok={checks.jspoll_ready} />
        <Check label="PipeWire" ok={checks.pipewire_online} />
        <Check label="acl-helper" ok={checks.acl_helper_present} />
        <Check label="USB audio sink" ok={checks.usb_sink_ready} />
      </div>
    </>}
    <div style={row}>
      <DialogButton onClick={() => void run(api.test("haptics_both"))}>Haptics Both</DialogButton>
      <DialogButton onClick={() => void run(api.chime())}>Speaker Chime</DialogButton>
      <DialogButton onClick={() => void run(api.test("triggers"))}>Trigger Pulse</DialogButton>
    </div>
  </>;
}

function Check({ label, ok }: { label: string; ok: boolean }) {
  return <span style={{ color: ok ? "#6EE7B7" : "#FDBA74" }}>{ok ? "✓" : "!"} {label}</span>;
}

const recent = () => api.opsLog(6);

function OpsLog() {
  const log = useLive(recent);
  const entries = log.value?.status === "ok" ? log.value.data : undefined;
  const error = log.error || (log.value?.status === "error" && log.value.message);
  return <>
    <h4>Live operations · newest first</h4>
    {error && <p role="alert">{error}</p>}
    {entries?.length === 0 && <p>No operations yet.</p>}
    {entries?.slice().reverse().map((entry, index) =>
      <div key={index} style={{ overflowWrap: "anywhere", marginBottom: 8 }}>
        <span style={{ color: "#7DD3FC" }}>{Math.floor(entry.timestamp_us / 1000)} ms · </span>
        {entry.raw_input} → {entry.mapped_output}
      </div>)}
    <DialogButton onClick={async () => {
      if (await run(api.clearOpsLog(), "Operations cleared")) log.reload();
    }}>Clear log</DialogButton>
  </>;
}

function Report() {
  // Only display the daemon's redacted text, never append local logs or paths.
  const report = useLive(api.diagnosticsReport, true, 0);
  const [page, setPage] = useState(0);
  const error = report.error || (report.value?.status === "error" && report.value.message);
  if (error) return <p role="alert">{error}</p>;
  if (report.value?.status !== "ok") return <p>Fetching report…</p>;
  // Page long JSON lines with gamepad buttons instead of a mouse-only scroll area.
  const lines = report.value.data.report.split("\n").flatMap(line => line.match(/.{1,54}/gu) ?? [""]);
  const size = 12;
  const pages = Math.ceil(lines.length / size);
  return <>
    <h4>Privacy-safe report · {page + 1} / {pages}</h4>
    <pre style={{ whiteSpace: "pre-wrap", overflowWrap: "anywhere", fontSize: 14, lineHeight: 1.4 }}>
      {lines.slice(page * size, (page + 1) * size).join("\n")}
    </pre>
    <div style={row}>
      <DialogButton disabled={!page} onClick={() => setPage(page - 1)}>Previous</DialogButton>
      <DialogButton disabled={page + 1 >= pages} onClick={() => setPage(page + 1)}>Next</DialogButton>
    </div>
  </>;
}

export function DiagnosticsModal({ closeModal }: { closeModal?: () => void }) {
  const [view, setView] = useState<"health" | "log" | "report">("health");
  return <ModalRoot closeModal={closeModal} onCancel={closeModal}>
    <DialogHeader>DualFusion · Diagnostics</DialogHeader>
    <DialogBody>
      <div style={row}>
        <DialogButton onClick={() => setView("health")}>Health & tests</DialogButton>
        <DialogButton onClick={() => setView("log")}>Live OpsLog</DialogButton>
        <DialogButton onClick={() => setView("report")}>Fetch report</DialogButton>
      </div>
      {view === "health" && <Overview />}
      {view === "log" && <OpsLog />}
      {view === "report" && <Report />}
      <DialogButton style={{ marginTop: 12 }} onClick={closeModal}>Close</DialogButton>
    </DialogBody>
  </ModalRoot>;
}
