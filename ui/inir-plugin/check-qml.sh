#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
python3 -m json.tool plugin.json >/dev/null
python3 - <<'PY'
import json
from pathlib import Path
manifest = json.loads(Path("plugin.json").read_text())
assert (manifest["id"], manifest["kind"], manifest["provides"]) == ("dualfusion", "component", "modules/dualfusion")
assert manifest["parts"] == {"panel": "Panel.qml"} and Path("Panel.qml").is_file()
assert manifest["permissions"] == ["process"]
overlay = Path("components/RadialOverlay.qml").read_text()
for rule in ("WlrLayershell.layer: WlrLayer.Overlay", "WlrLayershell.keyboardFocus: WlrKeyboardFocus.None",
             "exclusionMode: ExclusionMode.Ignore", "mask: Region {}"):
    assert rule in overlay, rule
# Qt6 QML rejects float literals on integer properties (e.g. font.pixelSize, border.width) at load time.
import re
for qml in sorted(Path(".").rglob("*.qml")):
    if ".check-" in str(qml):
        continue
    text = qml.read_text()
    for m in re.finditer(r"\b(font\.pixelSize|border\.width)\s*:\s*([^\n;}]+)", text):
        rhs = m.group(2)
        assert not re.search(r"\b\d+\.\d+\b", rhs), f"{qml}: float literal on int property {m.group(1)}: {rhs.strip()}"
print("PASS manifest + passive overlay contract + int property guard")
PY

# On Nix the Qt tools and their import directories may not be on PATH.
lint=$(command -v qmllint || true)
if [[ -z $lint ]]; then
    candidates=(/nix/store/*-qtdeclarative-6.*/bin/qmllint)
    lint=$(printf '%s\n' "${candidates[@]}" | sort -t- -k3V | tail -1)
fi
[[ -x $lint ]] || { echo "Qt 6 declarative tools required" >&2; exit 1; }
bin=$(dirname "$lint")
imports=()
if [[ -d $bin/../lib/qt-6/qml ]]; then imports+=(-I "$bin/../lib/qt-6/qml"); fi
if command -v qs >/dev/null; then
    qsdir=$(dirname "$(readlink -f "$(command -v qs)")")/../lib/qt-6/qml
    if [[ -d $qsdir ]]; then imports+=(-I "$qsdir"); fi
fi

# qmlformat parses independently, without requiring iNiR's qs import.
mapfile -t files < <(find . -name '.check-*' -prune -o -type f -name '*.qml' -print | sort)
for file in "${files[@]}"; do "$bin/qmlformat" "$file" >/dev/null; done
"$lint" --ignore-settings "${imports[@]}" "${files[@]}"
printf 'PASS Qt syntax: %s QML files\n' "${#files[@]}"
