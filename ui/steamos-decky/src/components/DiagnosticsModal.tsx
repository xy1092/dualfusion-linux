import { DialogBody, DialogButton, DialogHeader, Focusable, ModalRoot, showModal } from "@decky/ui";
import { useState } from "react";
import { api, notify, run, useLive, type Snapshot } from "../bridge";
import { langContext, useT } from "../i18n";
import { activeSteamWindow } from "../steamWindow";
import { UsbPolling } from "./Controls";

const row = { display: "flex", gap: 8, marginTop: 12 };

export function Diagnostics({ state, onTest }: {
  state: Snapshot; onTest?: (kind: string) => void;
}) {
  const { english, t } = useT();
  const debug = useLive(api.debug, true, 750);
  const health = useLive(api.health, true, 0);
  const { polling } = state;
  const bt = debug.value?.status === "ok" ? debug.value.data : undefined;
  const status = health.value?.status === "ok" ? health.value : undefined;
  const system = useLive(api.systemHealth, true, 5000);
  const checks = system.value?.status === "ok" ? system.value.data : undefined;
  const error = [debug, health, system].map(r => r.error ||
    (r.value?.status === "error" ? r.value.message : "")).find(Boolean);

  return <Focusable flow-children="row" navEntryPreferPosition={2} className="df-grid df-cards">
    <Focusable flow-children="column" navEntryPreferPosition={3} className="df-col">
      <section className="df-diagnostics">
        <h2>{t("硬件脉冲与轮询", "Pulse Self-Test")}</h2>
        <Focusable flow-children="row" navEntryPreferPosition={2} className="df-test-row">
          <DialogButton onClick={() => { onTest?.("haptics_both"); void run(api.test("haptics_both")); }}>{t("双侧触觉", "Haptics")}</DialogButton>
          <DialogButton onClick={() => { onTest?.("triggers"); void run(api.test("triggers")); }}>{t("扳机脉冲", "Triggers")}</DialogButton>
          <DialogButton onClick={() => { onTest?.("speaker"); void run(api.chime()); }}>{t("扬声器音", "Speaker")}</DialogButton>
        </Focusable>
        {error && <small role="alert">{error}</small>}
        <div className="df-metrics">
          <div><strong>{polling.hz} Hz</strong> · p50 {polling.p50_us} μs · p99 {polling.p99_us} μs</div>
          <div>{t("轮盘叠加服务 · ", "Overlay · ")}{status?.overlay ?? t("未知", "unknown")}</div>
          <div className="df-link">{t("蓝牙 4ch · ", "BT 4ch · ")}{bt?.opus_version ?? "—"}</div>
          <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 3 }}>
            <span>0x31 {t("状态", "State")} {bt?.packets_31 ?? "—"}</span>
            <span>0x32 {t("触觉", "Haptic")} {bt?.packets_32 ?? "—"}</span>
            <span>0x36 {t("音频", "Audio")} {bt?.packets_36 ?? "—"}</span>
            <span>0xD4 {t("麦", "Mic")} {bt?.mic_packets ?? "—"}</span>
          </div>
          <div>{t("写入错误 · ", "Write errors · ")}{bt?.write_errors ?? "—"}</div>
          {status?.warnings.map(warning => <div key={warning} style={{ color: "#FDBA74" }}>{warning}</div>)}
        </div>
      </section>
    </Focusable>
    <Focusable flow-children="column" navEntryPreferPosition={3} className="df-col">
      <section className="df-diagnostics">
        <h2>{t("系统健康与诊断", "System Health")}</h2>
        <UsbPolling detail />
        {checks && <>
          <h4>{t("通道检查 · v", "Checks · v")}{checks.version}</h4>
          <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 5 }}>
            <Check label="uhid" ok={checks.uhid_accessible} />
            <Check label="uinput" ok={checks.uinput_accessible} />
            <Check label={`hidraw · ${checks.hidraw_count}`} ok={checks.hidraw_count > 0} />
            <Check label="PipeWire" ok={checks.pipewire_online} />
            <Check label="acl-helper" ok={checks.acl_helper_present} />
            <Check label="jspoll" ok={checks.jspoll_ready} />
            <Check label={t("USB 音频", "USB sink")} ok={checks.usb_sink_ready} />
          </div>
        </>}
        <DialogButton onClick={() => {
          const LangProvider = langContext().Provider;
          showModal(<LangProvider value={english}><DiagnosticsModal /></LangProvider>, activeSteamWindow());
        }}>
          {t("查看 / 复制诊断报告与日志", "View / Copy Report & Logs")}
        </DialogButton>
      </section>
    </Focusable>
  </Focusable>;
}

function Check({ label, ok }: { label: string; ok: boolean }) {
  return <span style={{ color: ok ? "#6EE7B7" : "#FDBA74" }}>{ok ? "✓" : "!"} {label}</span>;
}

const recent = () => api.opsLog(6);

function OpsLog() {
  const { t } = useT();
  const log = useLive(recent);
  const entries = log.value?.status === "ok" ? log.value.data : undefined;
  const error = log.error || (log.value?.status === "error" && log.value.message);
  return <>
    <h4>{t("控制与输入日志 · 最新在前", "Control + input log · polled, newest first")}</h4>
    {error && <p role="alert">{error}</p>}
    {entries?.length === 0 && <p>{t("暂无操作记录。", "No operations yet.")}</p>}
    {entries?.slice().reverse().map((entry, index) =>
      <div key={index} style={{ overflowWrap: "anywhere", marginBottom: 8 }}>
        <span style={{ color: "#7DD3FC" }}>{Math.floor(entry.timestamp_us / 1000)} ms · </span>
        {entry.raw_input} → {entry.mapped_output}
      </div>)}
    <DialogButton onClick={async () => {
      if (await run(api.clearOpsLog(), t("日志已清空", "Operations cleared"))) log.reload();
    }}>{t("清空日志", "Clear log")}</DialogButton>
  </>;
}

function Report() {
  const { t } = useT();
  // Only display the daemon's redacted text, never append local logs or paths.
  const report = useLive(api.diagnosticsReport, true, 0);
  const [page, setPage] = useState(0);
  const error = report.error || (report.value?.status === "error" && report.value.message);
  if (error) return <p role="alert">{error}</p>;
  if (report.value?.status !== "ok") return <p>{t("正在获取诊断报告…", "Fetching report…")}</p>;
  // Page long JSON lines with gamepad buttons instead of a mouse-only scroll area.
  const content = report.value.data.report;
  const lines = content.split("\n").flatMap(line => line.match(/.{1,54}/gu) ?? [""]);
  const size = 12;
  const pages = Math.ceil(lines.length / size);
  return <>
    <h4>{t("脱敏诊断报告 · ", "Privacy-safe report · ")}{page + 1} / {pages}</h4>
    <pre style={{ userSelect: "text", whiteSpace: "pre-wrap", overflowWrap: "anywhere", fontSize: 14, lineHeight: 1.4 }}>
      {lines.slice(page * size, (page + 1) * size).join("\n")}
    </pre>
    <Focusable flow-children="row" style={row}>
      <DialogButton onClick={async () => {
        try {
          await navigator.clipboard.writeText(content);
          notify(t("诊断报告已复制", "Report copied"));
        } catch {
          notify(t("剪贴板不可用 · 请手动选中文本复制", "Clipboard unavailable · select the report text instead"));
        }
      }}>{t("复制报告", "Copy report")}</DialogButton>
      <DialogButton disabled={!page} onClick={() => setPage(page - 1)}>{t("上一页", "Previous")}</DialogButton>
      <DialogButton disabled={page + 1 >= pages} onClick={() => setPage(page + 1)}>{t("下一页", "Next")}</DialogButton>
    </Focusable>
  </>;
}

export function DiagnosticsModal({ closeModal }: { closeModal?: () => void }) {
  const { t } = useT();
  const [view, setView] = useState<"log" | "report">("report");
  return <ModalRoot closeModal={closeModal} onCancel={closeModal}>
    <DialogHeader>{t("DualFusion · 诊断", "DualFusion · Diagnostics")}</DialogHeader>
    <DialogBody>
      <Focusable flow-children="row" style={row}>
        <DialogButton onClick={() => setView("log")}>{t("控制与输入日志", "Control + input")}</DialogButton>
        <DialogButton onClick={() => setView("report")}>{t("获取诊断报告", "Fetch report")}</DialogButton>
      </Focusable>
      {view === "log" && <OpsLog />}
      {view === "report" && <Report />}
      <DialogButton style={{ marginTop: 12 }} onClick={closeModal}>{t("关闭", "Close")}</DialogButton>
    </DialogBody>
  </ModalRoot>;
}
