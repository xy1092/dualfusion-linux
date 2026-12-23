# DualFusion · Design Studio

在仓库根目录运行：

```sh
python3 ui/web-lab/server.py
```

打开 [127.0.0.1:18450](http://127.0.0.1:18450/)。无需 npm、构建、外部字体服务或实体手柄。可用 `--port` 改端口。不要直接通过 `file://` 打开 HTML。

## 对照方式

顶栏切换布局，不会丢掉当前模拟状态。地址栏可复制当前视图；刷新会重置沙盒。附加 `&lang=en` 切到英文。

| 入口 | 建议试用 |
| --- | --- |
| [A · 双翼](http://127.0.0.1:18450/?edition=wing&expanded=1&tab=triggers) | 点左轨切换工具；左右拖动阻力起点，上下改变力度。同时滚动右侧输出球切换协议。 |
| [B · 解剖台](http://127.0.0.1:18450/?edition=anatomy&zone=sticks) | 在手柄上拖摇杆、拉扳机、点触控板；翻到背面测试 Fn 和背键。直接拖曲线切换为自定义指数。 |
| [C · QAM](http://127.0.0.1:18450/?edition=steamos&stage=qam) | 点底部按钮或按手柄方块键进[全屏](http://127.0.0.1:18450/?edition=steamos&stage=studio&tab=1)。小窗口会等比缩放整个 Deck 屏幕。 |
| [D · 天际栏](http://127.0.0.1:18450/?edition=bento&expanded=1) | 点矩阵按钮收起/展开；拖动频带两端、点死区环、切换映射层。 |
| [Classic](http://127.0.0.1:18450/?edition=classic) | 悬停双球查看协议列表。逐个打开子页，对照 A 的常驻主控。仅经典抽屉内页允许纵向滚动。 |

- `Space` 或长按麦克风静音按钮打开轮盘；悬停、滚轮、方向键或左摇杆选区，单击 / Enter / 松开长按确认，Esc 取消。
- 全屏下 `Q` / `E` 或 L1 / R1 翻页，方向键移动焦点，Enter / × 确认。滑杆与选单先确认进入虚线调整态，再左右调整；再次确认退出。Esc / Backspace / ○ 返回，□ 自检，△ 保存。
- Chrome 获得焦点后先按一次手柄键。顶栏手柄图标变绿表示浏览器发现手柄，与 IPC 指示灯无关。按标准 WebGamepad 布局读取；静音键长按仅限浏览器提供该扩展键的设备。

## 数据边界

默认沙盒。顶栏数据源圆点变绿表示 `GET /api/ping` 已收到守护进程状态，**不表示已切换 Live**。点击数据源才会接入。只在可信的本机账户环境下运行；不要代理或转发该端口。

Live 通过 `POST /api/rpc` 在本机转发单次换行 JSON 至 `$XDG_RUNTIME_DIR/dualfusion.sock`。协议、暂停、物理隐藏、USB 轮询、震动、音量、麦克风、A2H、蓝牙路由、Edge 身份、方案选择、自动切换、前台保存和测试脉冲会发送真实请求，可能改变持久设置。切回沙盒只恢复网页模拟值，不会撤销已发出的命令。

曲线形状、扳机参数、体感、映射、和弦、触控与规则编辑仅供网页比较，不写入真实方案；图形不是实测力学或声学数据。Live 保存调用守护进程的前台保存操作，不会导入预览草稿。

## 验证

```sh
python3 -m py_compile ui/web-lab/server.py ui/web-lab/verify_studio.py
python3 ui/web-lab/verify_studio.py
# 可选：需要 PATH 上有 dualfusiond，或传二进制路径
python3 ui/web-lab/verify_studio.py --mock dualfusiond --shots /tmp/dualfusion-studio
```

验证器用临时 XDG 目录与随机回环端口，不连接当前桌面的守护进程。通过 `google-chrome --headless=new` 的 DevTools 管道检查布局、脚本异常、资源与交互，无第三方 Python 依赖。
