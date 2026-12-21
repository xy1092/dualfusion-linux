import { DialogBody, DialogButton, DialogHeader, ModalRoot } from "@decky/ui";
import { api, run, useLive } from "../bridge";

export function DiagnosticsModal({ closeModal }: { closeModal?: () => void }) {
  const state = useLive(api.state, true, 750);
  const debug = useLive(api.debug, true, 750);
  const health = useLive(api.health, true, 0);
  const polling = state.value?.status === "state" ? state.value.data.polling : undefined;
  const bt = debug.value?.status === "ok" ? debug.value.data : undefined;
  const status = health.value?.status === "ok" ? health.value : undefined;
  const error = [state, debug, health].map(r => r.error ||
    (r.value?.status === "error" ? r.value.message : "")).find(Boolean);

  return <ModalRoot closeModal={closeModal} onCancel={closeModal}>
    <DialogHeader>DualFusion · Diagnostics</DialogHeader>
    <DialogBody>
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
      <div style={{ display: "flex", gap: 8, marginTop: 16 }}>
        <DialogButton onClick={() => void run(api.test("haptics_both"))}>Haptics Both</DialogButton>
        <DialogButton onClick={() => void run(api.chime())}>Speaker Chime</DialogButton>
        <DialogButton onClick={() => void run(api.test("triggers"))}>Trigger Pulse</DialogButton>
      </div>
      <DialogButton style={{ marginTop: 12 }} onClick={closeModal}>Close</DialogButton>
    </DialogBody>
  </ModalRoot>;
}
