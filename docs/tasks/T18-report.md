# T18 — Overlay、NixOS 与 SteamOS 加固

## 变更

- **U3**：连接、重连及每秒请求 `get_app_settings`。收到设置前不显示 HUD；关闭后清除已有通知、继续跟踪状态，不影响轮盘。按动画实际尺寸切换轮盘与独立 HUD 锚点，关闭快照不改 HUD 位置。见 `crates/dualfusion-overlay/src/ipc_client.rs:81,106,187`、`backend/mod.rs:166`、`renderer.rs:578`（后两者同属该 src 目录）。
- **D1**：基础 udev 规则和模块不再依赖 ACL 或 RTKit。默认开启 `enableRuntimeOverclockHelper`，仅 dualfusion 组可通过 `cap_dac_override+ep` 包装器调用静态助手；仅接受 0/1，修改全局 jspoll，只重绑核验过的 Sony DualSense/Edge USB HID 接口。见 `nix/nixos-module.nix:44,72-85`、`nix/package.nix:168-253`。
- **D2/D3**：在目标目录暂存文件与收据，逐文件原子替换，提交失败时恢复旧文件；升级执行 try-restart。卸载按独立收据清理脚本，对保留的已改服务和移除的程序发出警告。见 `packaging/steamos/install-steamos.sh:51-127`、`common.sh:124-146`、`uninstall-steamos.sh:31-39,60-61`。
- **D4/D5**：远端和本地均默认要求外部摘要；显式豁免仅允许缺失。构建前核对标签提交，CI 和发布均要求 ShellCheck 与沙箱测试。见 `packaging/steamos/bootstrap.sh:91-126`、`.github/workflows/release-steamos.yml:24-34,65-66`、`.github/workflows/ci.yml:59-63`。
- **H5**：发布包和 Nix 包使用范围内的 `packaging/steamos/STEAMOS-INSTALL.md:26`，配合 `packaging/steamos/70-dualfusion.rules:1-4` 解释 evdev 抓取不隔离 hidraw、Steam Input 仍可能产生双输入。

## 验证

以下均通过 `nix develop --command` 运行，退出码均为 0。开发壳未自带 ShellCheck，使用 flake 锁定的 nixpkgs 构建并临时加入 PATH。

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --check` | PASS |
| `cargo clippy -p dualfusion-overlay --all-targets -- -D warnings` | PASS |
| `cargo test -p dualfusion-overlay` | 12 passed, 0 failed |
| `shellcheck packaging/steamos/*.sh` | PASS |
| `./packaging/steamos/test-sandbox.sh` | 7 PASS |
| `nixfmt --check flake.nix nix/*.nix` | PASS |
| `nix flake check` | all checks passed! |

- 额外运行 `cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`（122 passed）和范围内的 `git diff --check`，均通过。用现有 `target/debug/dualfusiond --mock` 验证同一连接订阅前后均能读取设置。
- 模块求值验证：关闭 ACL、RTKit 和轮询助手后仍有 udev、uhid、uinput、hid_playstation；助手可独立启用。对 daemon 执行 `nix path-info -r`，按 flake 的 headless 规则检查，图形及 Node 依赖命中 0 项。`file` 与 `readelf -d` 确认静态链接；缺参、多参、路径和 01 均返回 2。
- 沙箱注入重命名失败并核对回滚，模拟远端摘要下载失败，验证本地校验、修改过的单元告警及自卸载。逐文件替换不保证断电或服务重启失败时整体回滚。未执行宿主激活、真实 sysfs 写入、手柄重绑、SteamOS 图形会话或远程 GitHub Actions。结果对应验收时的工作树，不涵盖并行任务后续变更。
