import { DialogBody, DialogButton, DialogHeader, ModalRoot, showModal } from "@decky/ui";
import { useState } from "react";
import { api, notify, run, useLive, type Change, type Snapshot } from "../bridge";
import { Isolation, UsbPolling } from "./Controls";

const row = { display: "flex", gap: 8, marginTop: 12 };

export function Diagnostics({ state, change }: { state: Snapshot; change: Change }) {
  const debug = useLive(api.debug, true, 750);
  const health = useLive(api.health, true, 0);
  const { polling } = state;
  const bt = debug.value?.status === "ok" ? debug.value.data : undefined;
  const status = health.value?.status === "ok" ? health.value : undefined;
  const system = useLive(api.systemHealth, true, 5000);
  const checks = system.value?.status === "ok" ? system.value.data : undefined;
  const error = [debug, health, system].map(r => r.error ||
    (r.value?.status === "error" ? r.value.message : "")).find(Boolean);

  return <section className="df-diagnostics">
    <h2>Hardware self-test</h2>
    <div className="df-grid">
      <Isolation state={state} change={change} />
      <UsbPolling detail />
    </div>
    {error && <small role="alert">{error}</small>}
    <div className="df-metrics">
      <strong>{polling.hz} Hz</strong> · p50 {polling.p50_us} μs · p99 {polling.p99_us} μs
      <div>Overlay service · {status?.overlay ?? "unknown"}</div>
      <div className="df-link">Bluetooth · 4ch · {bt?.opus_version ?? "—"}</div>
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
        <Check label="PipeWire" ok={checks.pipewire_online} />
        <Check label="acl-helper" ok={checks.acl_helper_present} />
        <Check label="jspoll" ok={checks.jspoll_ready} />
        <Check label="USB audio sink" ok={checks.usb_sink_ready} />
      </div>
    </>}
    <div className="df-grid">
      <DialogButton onClick={() => void run(api.test("haptics_both"))}>Test Pulse</DialogButton>
      <DialogButton onClick={() => void run(api.chime())}>Test Speaker</DialogButton>
    </div>
    <DialogButton onClick={() => showModal(<DiagnosticsModal />)}>View / Copy Diagnostic Report &amp; Logs</DialogButton>
  </section>;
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
    <h4>Control + input log · polled, newest first</h4>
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
  const content = report.value.data.report;
  const lines = content.split("\n").flatMap(line => line.match(/.{1,54}/gu) ?? [""]);
  const size = 12;
  const pages = Math.ceil(lines.length / size);
  return <>
    <h4>Privacy-safe report · {page + 1} / {pages}</h4>
    <pre style={{ userSelect: "text", whiteSpace: "pre-wrap", overflowWrap: "anywhere", fontSize: 14, lineHeight: 1.4 }}>
      {lines.slice(page * size, (page + 1) * size).join("\n")}
    </pre>
    <div style={row}>
      <DialogButton onClick={async () => {
        try {
          await navigator.clipboard.writeText(content);
          notify("Report copied");
        } catch {
          notify("Clipboard unavailable · select the report text instead");
        }
      }}>Copy report</DialogButton>
      <DialogButton disabled={!page} onClick={() => setPage(page - 1)}>Previous</DialogButton>
      <DialogButton disabled={page + 1 >= pages} onClick={() => setPage(page + 1)}>Next</DialogButton>
    </div>
  </>;
}

export function DiagnosticsModal({ closeModal }: { closeModal?: () => void }) {
  const [view, setView] = useState<"log" | "report">("report");
  return <ModalRoot closeModal={closeModal} onCancel={closeModal}>
    <DialogHeader>DualFusion · Diagnostics</DialogHeader>
    <DialogBody>
      <div style={row}>
        <DialogButton onClick={() => setView("log")}>Control + input</DialogButton>
        <DialogButton onClick={() => setView("report")}>Fetch report</DialogButton>
      </div>
      {view === "log" && <OpsLog />}
      {view === "report" && <Report />}
      <DialogButton style={{ marginTop: 12 }} onClick={closeModal}>Close</DialogButton>
    </DialogBody>
  </ModalRoot>;
}
