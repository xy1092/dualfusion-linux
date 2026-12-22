# FAIL — T18 独立验收

审查对象：基于 `70de50f` 的工作树。以下为源码与调用链核查，不是实机复现。

## 需要修正

- **D1｜关闭包装器仍误报可切换。** `nix/package.nix:251,268,277-278` 把可执行的裸助手放进 daemon 的私有 PATH。若 jspoll 存在但不可写，且包装器被关闭或用户无权执行，daemon 会选中无权限的副本，跳过 pkexec，报告 `can_toggle=true`，实际写入失败。将裸助手移出该 PATH，覆盖关闭包装器和非组成员测试。见 `nix/nixos-module.nix:79-85`、`crates/dualfusion-daemon/src/overclock.rs:46-51,65-84,95-100,169-182`。
- **D1｜重绑失败后重试可能假成功。** `nix/package.nix:222-240` 仅枚举已绑定接口。unbind 成功后若复核读取或 bind 失败，首次会报错，但仍连接的接口可能一直未绑定；重试时它已不在枚举目录，单写 jspoll 就可能返回成功。需区分断连与重绑失败，并提示恢复或重新插拔。
- **D2｜提交与激活之间仍会失配。** `packaging/steamos/install-steamos.sh:68-88,107-127` 只回滚用户文件与收据。系统规则替换成功后、清除提交标记前收到 TERM，会留下新规则和旧收据，后续升级可能因第 48–50 行拒绝覆盖。另一路径是提交后 udev 重载失败：脚本直接退出，未执行 try-restart，新二进制与旧进程并存。应覆盖这两个失败点；现有 `packaging/steamos/test-sandbox.sh:80-100` 只注入用户文件改名失败并检查重启预览。
- **D3｜新版 bootstrap 配旧包会给出不存在的卸载命令。** `packaging/steamos/bootstrap.sh:137-144` 无条件打印脚本路径，实际复制已移入新版 `packaging/steamos/install-steamos.sh:35-39`。旧包由外层脚本复制（`70de50f:packaging/steamos/bootstrap.sh:129-135`），包内安装器不复制（`70de50f:packaging/steamos/install-steamos.sh:27-37`）。用新版 `--version` 或 `--archive` 全新安装旧包时，需兼容或明确拒绝，不能报成功后留下无效路径。

## 已核对

- **U3**：连接、重连与定时刷新，禁用时清空并抑制通知，关闭轮盘不覆盖 HUD 锚点；测试遍历全部锚点组合。见 `crates/dualfusion-overlay/src/ipc_client.rs:81-136,187-201,271-275`、`backend/mod.rs:164-171`、`backend/tests.rs:41-74`、`renderer.rs:572-588`（后三者同属该 src 目录）。
- **D1**：基础规则与模块已解耦；包装器限组、仅授予 DAC override。静态助手限定参数、固定写入目标、核对 HID 类及父设备 VID/PID，无外部命令。见 `nix/nixos-module.nix:11-17,71-92`、`nix/package.nix:179-251`。
- **D3–D5**：同版脚本有独立收据和卸载告警；本地与远端默认拒绝缺失摘要，豁免不放过不匹配；构建前核对标签提交，CI 强制 ShellCheck 与沙箱测试。见 `packaging/steamos/common.sh:124-146`、`packaging/steamos/uninstall-steamos.sh:31-39,60-61`、`packaging/steamos/bootstrap.sh:88-135`、`.github/workflows/release-steamos.yml:22-34,87-95`、`.github/workflows/ci.yml:59-63`。
- **H5**：随包指南和规则已说明 evdev 独占不隔离 hidraw；README 仍指向未同步此说明的旧指南。见 `packaging/steamos/STEAMOS-INSTALL.md:22-28`、`packaging/steamos/70-dualfusion.rules:1-4`、`README.md:51,206`、`docs/STEAMOS-INSTALL.md:42-48`。

只读检查通过：范围内 `git diff --check`、逐脚本 `bash -n`、`shellcheck packaging/steamos/*.sh`、`nixfmt --check flake.nix nix/*.nix`、overlay `rustfmt --edition 2024 --check`。未重跑构建、Cargo 测试、flake/闭包检查、安装沙箱或 Actions，未操作 sysfs、服务或图形会话。
