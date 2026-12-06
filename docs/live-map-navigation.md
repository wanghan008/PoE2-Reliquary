# 实时地图定位与导航整合（第一阶段）

## 本次范围

- 神庙：只定位当前地图中的神庙入口 / 传送装置。
- 祭坛：只定位 Ritual 献祭祭坛。
- 不包含 Atziri、腐化、Relic 等其他祭坛。
- 保留 Reliquary 现有 Temple Planner；进入神庙后的房间布局规划仍由原模块负责。
- 导航只提供路线绘制，不自动移动角色、不模拟按键。

## 第一阶段交付

新增 `src-tauri/src/live_navigation.rs`，包含不依赖游戏进程的可测试核心：

1. 目标分类：`TempleEntrance` / `RitualAltar`，保留原始游戏 metadata。
2. 证据类型：地形 Landmark、Minimap POI、实体 metadata。
3. Rust 网格 A*：八方向移动、地形代价、不可通行格过滤、禁止斜向穿角、最大扩展节点保护。
4. 单元测试：神庙入口分类、Ritual altar 与普通 Ritual 区域区分、绕障路线、斜角碰撞、输入网格校验。

## 来源审查结论

- Radar 的 `Poe2Live` 通过实体的 `MinimapIcon` 组件读取 POI 状态；POI 是通用标记，单靠 POI 标记无法断定它就是 Ritual 祭坛。
- Radar 的 `CustomLandmarks.json` 有 `WaygateDevice`、`ChimeralJungle_to_ChaosTemple`、`RitualClearing01` 等地形条目。
- `RitualClearing01` 是 Ritual 区域/场景线索，不等于祭坛实体坐标。因此分类器不会把泛化的 Ritual 区域直接当作祭坛。
- Radar 的 `AStar` / `PathPlanner` 是 draw-only 路径规划，适合作为 Reliquary 的路线算法参考。
- Radar 使用 MIT License；本项目原有 LICENSE 含额外条款，保持不变。第三方代码或实质性代码片段进入本仓库时必须附带相应版权和许可文本。

## 尚未接入（下一阶段）

1. Windows 只读进程读取器（OpenProcess / ReadProcessMemory），不注入、不 Hook、不发送输入。
2. PoE2 版本/模块签名校验、AOB 根指针定位、偏移有效性检查；任一验证失败时停止读取并报告“不支持/待验证”，不能输出伪坐标。
3. 地形 Tile、实体与 POI 解码；通过真实游戏数据确认 Ritual 祭坛实体 metadata 与神庙入口特征。
4. Tauri 状态事件、前端地图导航面板和路线绘制。
5. Windows x64 GitHub Actions 构建和真实游戏内验证。

## 安全与可靠性边界

- 仅允许只读内存读取；不移植 Radar 的 auto-flask、热键输入或其他自动化控制。
- 不将未验证 offsets 当作有效数据；每次读取需做地址范围、结构字段和区域切换校验。
- 区域切换、进程退出、读取失败或版本不匹配时，清空旧坐标和路径。
- 本阶段的分类器和 A* 尚未连接游戏实时数据，不应描述为已经实现游戏内自动定位。


## 中文设置界面进展

新增「设置 → 实时地图定位与导航」栏目：
- 总开关「启用地图定位显示」默认关闭。
- 独立控制「神庙入口定位」「Ritual 祭坛定位」「A* 导航路线」。
- 总开关关闭时，三个子选项禁用；开启后可分别调整。
- 设置保存在本机应用设置中，旧版设置文件会自动采用安全默认值。
- 目前这些是显示偏好开关。由于实时进程读取、地图目标坐标和路线叠加尚未接通，开启后不会凭空显示游戏标记；界面已明确提示这一点。


## 第二阶段：设置到运行时与叠加层连接

已完成的连接层：
- 前端每次修改总开关/三个子开关，调用 Tauri 命令 `set_live_navigation_settings`，同步到 Rust `NavigationRuntime`。
- Rust 根据目标类型分别过滤神庙入口和 Ritual 祭坛；路线显示由独立开关控制。
- 新增独立透明、鼠标穿透的全屏导航窗口 `live-navigation-overlay`，Canvas 负责绘制目标标记和 A* 路线。
- overlay 只在 PoE2 前台运行时显示；游戏进程退出时清空旧坐标，避免下次启动残留标记。
- `publish_live_navigation_frame` 是实时读取器向运行时提交帧的统一入口；只接受有限坐标，限制目标/路线数量。
- 自动化测试覆盖目标类型过滤、路线独立开关、未验证帧不显示、非法坐标过滤。

仍未完成的关键部分：
- 目前没有已验证的 PoE2 进程内存/地图读取器调用 `publish_live_navigation_frame`。
- 没有经过实测的游戏坐标到屏幕坐标投影，因此真实游戏中暂时仍不会出现目标或路线。
- `source_ready` 必须由未来读取器在客户端版本、地图布局和坐标转换均通过验证后才设置为 true。禁止通过静态假数据打开显示。


## 第三阶段：旧版 Radar 读取数据兼容基线

新增 `src-tauri/src/legacy_live_reader.rs`，将 poe2radar2 的旧版数据布局独立封装为 `poe2radar2-legacy-2026-09-05` 配置：

- 收录 GameState / InGameState / AreaInstance / Entity / Render / Terrain 等关键偏移。
- 收录 Radar 2026-09 GameStates AOB 特征签名，后续只允许唯一匹配后解析根指针。
- 实现地形 walkable packed-nibble 解码（低 nibble 在前，高 nibble 在后）。
- 实现世界坐标到 grid 坐标转换（250/23）和 Radar 38.7° 等距投影。
- 对地形尺寸、字节数、坐标和投影比例做边界校验，并添加单元测试。

**当前进度边界（必须明确）：**
- 目前完成的是旧版偏移档案、AOB 签名常量和纯数据解码/投影算法；尚未实现 Windows 进程附加、ReadProcessMemory、GameState 根指针解析、实体树遍历，也尚未将这些数据喂给 `publish_live_navigation_frame`。
- 旧版签名来自 Radar 源码注释中的 2026-09 版本，GameState 中部分结构仍有 GH2 drift 标记；该资料不是 2026-12 客户端实测结果。
- 当前坐标投影函数使用 Radar 地图视图的 38.7°公式，仍需读取实际地图中心与缩放值校准，不能直接视为全屏世界坐标投影。
- 未确认 Ritual altar 实体 metadata 之前，不会将普通 Ritual POI 或 RitualClearing 地形块冒充祭坛坐标。
- 任何未解析/多重匹配/无效尺寸/区域切换情况都必须清空帧，不输出旧坐标。

下一步是实现只读进程访问和根指针解析，再接入玩家 Render 坐标、terrain grid 与实体 metadata。通过本机实测后，才允许设置 `source_ready=true`。

## 2026-12-06 legacy reader hardening

- AOB scanning is restricted to the loaded PE image's `.text` section; the complete GameHelper2/Radar signature is matched rather than the short 9-byte prefix.
- Every AOB candidate is dereferenced and tested through the GameState → InGameState → AreaInstance → LocalPlayer → Metadata chain. The reader accepts exactly one validated chain.
- The reader now captures the legacy Camera matrix at InGameState + `0x378` → Camera + `0x1A0`.
- `legacy_live_reader::world_to_screen` implements the same row-major clip-space transform used by poe2radar2's overlay renderer. It is unit-tested with identity-matrix and out-of-viewport cases.

### Remaining integration gates

- The Camera matrix is only useful with the actual game client viewport dimensions. Reliquary's transparent window currently covers the primary monitor; it is not yet aligned to a windowed game's client rectangle. Do not publish projected markers until the overlay bounds and game client bounds are matched.
- The old profile is not validated against the user's currently running PoE2 build. A successful pointer chain is a structural sanity check, not a client-version guarantee.
- The current entity classifier still needs confirmation against live metadata for the exact Temple entrance and Ritual altar objects.
- Terrain coordinates must be calibrated against the game's live terrain origin before A* output is considered display-ready.
- No continuous polling worker currently publishes frames. `publish_live_navigation_frame` remains the guarded publication bridge; it must receive only a fully validated frame.
- All process access remains read-only. No process writes, injection, or movement input are performed.

## Continuous legacy-reader bridge (2026-12-06)

The Windows runtime now has a persistent, read-only `ReaderSession`:

- Attaches to the PoE2 process once, scans the main module's PE `.text` section once, and retains the read-only process handle and validated GameState slot.
- Re-resolves the in-game pointer chain and reads player position, Camera matrix, packed Terrain, and AwakeEntities on each polling tick.
- A Windows worker polls at 500 ms while the navigation master switch is enabled. Turning it off drops the session and hides the overlay.
- The worker locates the game window, reads its client rectangle in physical pixels, aligns the transparent overlay to that rectangle, and converts Camera projection coordinates to logical pixels using the overlay scale factor.
- Only exact classifier matches for the selected Temple entrance and Ritual altar metadata are considered. The eight nearest candidates are considered for A* per tick; world XY is converted with Radar's `250/23` world-to-grid ratio.
- The best reachable target route is projected through the same Camera matrix and published through `publish_live_navigation_frame`.
- Any failed process read, missing game window, invalid player/grid/camera data, or overlay alignment error publishes an empty non-ready frame so stale markers and routes are cleared.

### Explicit legacy-profile limitation

This worker uses the audited September 2026 legacy offsets because that is the profile explicitly requested for this phase. It does not prove that those offsets still match the currently installed PoE2 client. A structurally plausible read can still be wrong after a game patch. Keep the feature opt-in, inspect the reported status, and treat the first in-game run as a validation session. It remains strictly read-only: no process writes, injection, or character movement input.

The current pipeline is an integration prototype, not a verified navigation release. The Ritual metadata match, terrain orientation/grid origin assumptions, camera projection, and overlay alignment still require visual comparison in the running game before relying on the route.
