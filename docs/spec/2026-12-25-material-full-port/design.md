# nyanpasu-material：全量移植 `@nyanpasu/ui`

**日期：** 2026-12-25
**状态：** r1，待评审。
**基线：** 本仓库 `main` @ `fedec71`；网页组件库 clash-nyanpasu `origin/main` @ `369cd74b9`（下称“网页基线”）。
**规范来源：** clash-nyanpasu `docs/development/design-language.md`、`typescript.md`，取自 `origin/feat/storage-location-dialog` @ `55c84b8a7`。

## 1. 目标与非目标

用户要求（原话）：

> 我们需要做全量的 ui 移植，还需要对比设计等等，以及部分的 ui/ux docs 规范之类的都需要在 slint 那边也有对应的，并且还需要能够通过 features 来控制导入的组件，类似前端的 treeshark（tree-shaking）。

目标：

1. `@nyanpasu/ui` 的每个模块都有对应的 Slint 组件，或写明合并到哪里、为什么不移植。
2. 每个组件和网页版逐状态对照；差异要么修掉，要么写明原因。
3. 适用于原生窗口的设计规范在本仓库有对应文档，并能发现两边不一致。
4. 使用方用 Cargo features 选组件，没选的不进入编译和产物。

非目标：

- 不改 `nyanpasu-slint`（Fluent，安装器用）。
- 不改 clash-nyanpasu 仓库。它升级 `rev` 是另外的 PR，本文 §4.6 给出升级步骤。
- 不用 Slint 重写主窗口，也不移植 `frontend/nyanpasu` 里的业务组件。

## 2. 实测结论

以下均在本机（8 核，Slint 1.19.0，rustc 1.102 nightly）测得，方案以它们为依据。

### 2.1 Slint 编译器已经会去掉没用到的组件

同一个使用方窗口，改变 `import` 列表，看生成的 Rust 代码大小：

| 窗口                           | 生成代码 |
| ------------------------------ | -------- |
| 只用 `Theme`                   | 39 KiB   |
| 导入并使用 `Button`            | 117 KiB  |
| 导入全部 8 个组件，只用 `Button` | 117 KiB（与上一行逐字节相同） |
| 使用全部 8 个组件              | 370 KiB  |

所以 `.slint` 组件的“摇树”是编译器自带的，feature 不会让使用方的产物更小。

全局单例里没用到的图片属性同样会被去掉：一个含 3 张图标的 `Icons` 单例，只引用 1 张时只嵌入 1 张。现有 `Icon` 用 `IconName` 枚举加条件链选图，编译器看不出哪些用不到，任何用到 `Icon` 的窗口都会嵌入全部 25 张。

### 2.2 真正的成本在本 crate 自己编译的窗口

`windows.slint` 里的菜单、toast 和 gallery 窗口随 crate 编译。只重编 `nyanpasu-material`（release，两次取值）：

| 配置                       | 耗时      | rlib      | 生成代码 |
| -------------------------- | --------- | --------- | -------- |
| 现状（三个窗口都编译）     | 24.5–32 s | 5549 KiB  | 1510 KiB |
| 去掉 gallery               | 15–21 s   | 4552 KiB  | 910 KiB  |
| 三个窗口都去掉             | 3 s       | 865 KiB   | 0        |

现状下 gallery 窗口在没开 `testing` 时也会编译，对所有使用方都是浪费。

### 2.3 库文件的解析成本随组件数增长

Slint 解析 `lib.slint` 重新导出的全部文件，不管用没用到。给库追加 14,500 行组件后，使用方每次编译 `.slint` 从约 0.4 s 变成约 1.1–1.3 s。网页组件库有约 26,700 行，按这个规模估计移植后同样是每次多近 1 秒，因此没启用的组件文件也不应该被读取。

### 2.4 对最终二进制的影响

使用方窗口只有一个 `Button`，profile 与 clash-nyanpasu 的 `release` 相同（`lto`、`opt-level = "s"`、`codegen-units = 1`），另加 `strip`：

| 本 crate 自带的窗口 | 二进制大小 |
| ------------------- | ---------- |
| 都不编译            | 12,458,840 字节 |
| 菜单、toast、gallery | 12,458,456 字节 |

两者只差 384 字节：没调用的窗口代码会被链接器去掉。所以 feature 能省的是编译时间（§2.2、§2.3），不是代码体积。唯一能明显减小二进制的是内置字体：`configure_fonts()` 一定会引用它，约 470 KB。

结论要如实告诉使用方：组件 feature 的作用是明确声明用了什么、少编译、少解析，并挡住误用；“没选的不进入产物”主要由 Slint 编译器和链接器保证。

### 2.5 软件渲染器的限制

Windows 和 macOS 上的窗口用软件渲染器（原因见 `platform.rs` 的 `OVERLAY_RENDERER`），所以组件只能用它支持的能力。用离屏渲染的最小例子逐项验证，并对照 `i-slint-renderer-software` 1.19.0 源码：

| 能力                     | 结果   | 依据                                                                     | 组件怎么做 |
| ------------------------ | ------ | ------------------------------------------------------------------------ | ---------- |
| `transform-rotation`     | 不生效 | `fn rotate` 为空（注释 `TODO (#6068)`），`supports_transformations` 返回 `false` | 旋转的图形用 `Path`，按角度重新算点；图标用已转好的图或 `Path` |
| `transform-scale-*`      | 不生效 | `fn scale` 为空                                                          | 图标和色块直接动画宽高；带文字的弹出面板不缩放，见 D-6 |
| 父级 `opacity`           | 逐个子元素相乘，重叠处会透出下层 | `apply_opacity` 只乘 alpha，没有离屏图层 | 禁用态不对整个组件设 `opacity`，改为把每种颜色与背景预先混合，见 D-7 |
| `backdrop-blur`          | 不生效 | 官方文档：`Currently only supported by the Skia renderer`                | 用网页自带的不透明回退色 `surface-container-high` |
| 内阴影                   | 不生效 | 官方文档：只支持 Skia                                                    | 网页组件没有用到 |
| CSS `mask-image` 渐隐    | 没有对应能力 | —                                                                   | 在边缘盖一层从背景色到透明的渐变，由使用方给出背景色 |
| `corner-shape: superellipse(1.25)` | 没有对应能力 | —                                                         | 用圆弧，见 D-5 |
| `drop-shadow-*`          | 可用   | 例子渲染正确                                                             | 用于对话框和浮动按钮；透明窗口里的菜单仍不加阴影（现有规则） |
| `Path` 填充、描边、虚线  | 可用   | 例子渲染正确                                                             | 环形进度、曲线图、`MaterialShape` |
| 圆角裁剪                 | 可用   | 例子渲染正确                                                             | — |
| `animate` 的 `spring(bounce)` | 可用 | 与 `motion/react` 的解析解逐点比较，最大差 0.13%                       | 见 §3.3 |

其他平台边界：

- `PopupWindow` 在 winit 后端被裁剪在所属窗口内。下拉、提示、对话框与网页一样在窗口内弹出；要超出窗口的菜单继续用 Rust 的级联 `menu`。
- `select_overlay_backend()` 在 Windows 上对整个进程调用 `ImmDisableIME`，还关闭了文件拖放。含文本输入的窗口因此打不了中日韩文字，`file-drop-zone` 也收不到文件。文本输入一批要提供保留 IME 和拖放的入口，见 D-8。
- 系统的“减少动态效果”：Slint 只在 Windows 读取，并且只影响 `Flickable`。见 D-9。
- 拖拽排序：`DragArea` / `DropArea` 是 1.19 的正式元素，`dnd-grid` 那一批开工时先用最小例子确认能在窗口内拖动和自动让位，不行就用 `TouchArea` 加 Rust 布局算法。

## 3. 组件库设计

### 3.1 颜色

组件只使用 `Theme.colors` 的颜色角色。`Tokens` 现有 22 个字段，缺 `tertiary-container`、`secondary`、`shadow` 等。补齐网页用到的全部角色，由 `apply_theme!` 从 `nyanpasu-theme` 填入。

现有字段 `surface` 实际是 `surface-container-high`，与网页的 `surface`（页面底色）同名不同义。直接改含义会让下游在没有编译错误的情况下变色，因此：

- 新增字段用网页的名字：`surface-container-lowest`、`surface-container-low`、`surface-container`、`surface-container-high`、`surface-container-highest`；页面底色用 M3 的同值角色 `background`。
- 旧字段 `surface`、`surface-low`、`surface-highest` 保留并在注释里写明对应关系；库内组件一律改用新名字，用测试禁止库内再用旧名字。

固定色（8 组 `*-container`、`ok`、`warn`、`series-1…5`）不随主题变化，写在单独的 `FixedColors` 单例里，用到的那一批再加。数值从网页的 `theme.css`、`tokens.css` 抽取，由 §5.3 的检查比对。

### 3.2 尺寸、形状、图标

- `Shape` 单例：M3E 的 10 级圆角（`none` 到 `full`），组件不写裸数字。
- `Icons` 单例：每个图标一个 `out property <image>`，没用到的不会嵌入（§2.1）。新组件的图标属性类型是 `image`，使用方也可以传自己的图。
- 现有 `IconName` / `Icon` 保留到按钮改造的那一批，见 §4.6。
- 焦点环 `FocusRing`：2 px `primary`，外扩 2 px。网页用 `:focus-visible`，只有键盘聚焦才显示；Slint 用 `focus-gained(reason)` 里的 `FocusReason` 区分，鼠标点击不显示。

### 3.3 动效

`Motion` 单例增加 `m3e-motion.ts` 的 12 组弹簧。Slint 的 `spring(bounce)` 配 `duration` 与刚度、阻尼可以精确互换（质量为 1）：

```
duration = 2π / √stiffness      bounce = 1 − damping / (2 √stiffness)
```

例如开关滑块的 `stiffness 600, damping 32` 对应 `256.5ms, spring(0.347)`。空间类弹簧用于位置、尺寸、圆角；效果类弹簧用于颜色和透明度，不回弹。

### 3.4 组件写法的共同要求

- 属性名跟 Slint 标准控件（`checked`、`enabled`、`value`、`text`），变体名跟网页（`flat`、`tonal`、`basic` 等）。
- 状态由使用方持有的，和标准控件一样用 `in-out property` 加回调；网页的“受控 / 非受控”两种写法不照搬。
- 网页用多个部件拼成的组件（如 `CardHeader` / `CardContent`），能用 `@children` 组合的保留部件；只有文字和图标的合成一个组件加属性。
- 每个可交互组件有 `accessible-role`、`accessible-label`、状态和默认动作；数值类有 `accessible-value*` 与增减动作。
- 键盘行为以网页实际行为为准（Radix、原生 `input`）。

### 3.5 决定

| 编号 | 决定 | 理由 |
| ---- | ---- | ---- |
| D-1 | feature 名等于网页模块名（`switch`、`item-group`），另设与 gallery 页面一致的分组 | 对照网页时不用查表 |
| D-2 | 没启用的组件在库里留一个占位名，使用时报错并写明该开哪个 feature | §4.3 |
| D-3 | 现有组件和 `menu`、`toast`、`inter` 放进 `default` | 下游只改 `rev` 就能升级 |
| D-4 | 网页 `StatusShape`（随状态转动的花瓣形）沿用原名；现有 `StatusShape`（48 px 图标底板）改名 `StatusIcon` | 名字与网页一致；两者属性不同，漏改会编译报错，不会悄悄变样 |
| D-5 | 圆角用圆弧，不模拟 superellipse | 圆角对角线方向的最大偏差约为半径的 5.7%（28 px 圆角约 1.6 px）。用 `Path` 画背景会失去边框、裁剪和阴影的配合 |
| D-6 | 弹出面板的出现动效保留透明度和 6 px 位移，去掉缩放 | 软件渲染器不能缩放文字 |
| D-7 | 禁用态的颜色按 38% 预先与所在表面混合，默认表面为 `background`，可由属性指定 | 避免重叠处透出下层 |
| D-8 | `platform` 增加带选项的入口（`text_input`、`file_drop`），原 `select_overlay_backend()` 行为不变 | 悬浮窗的资源占用目标不变 |
| D-9 | `Theme` 增加 `reduced-motion`，由使用方设置；为真时时长为 0。Windows 提供读取系统设置的函数 | Slint 没有把系统设置提供给 `animate` |

## 4. Feature 方案

### 4.1 划分

三类：

1. **组件 feature**：每个组件一个，名字见 §6 清单。组件依赖别的组件时写成 feature 依赖，如 `select = ["menu-surface", "popover"]`。
2. **分组**：`actions`、`expressive`、`inputs`、`navigation`、`surfaces`、`overlays`，与网页 gallery 的页面一致；`full` 包含全部组件和 Rust 部分，不含 `testing`、`gallery`。
3. **Rust 部分**：`menu`（级联菜单窗口）、`toast`（toast 窗口）、`inter`（内置字体，约 470 KB）、`ripple`、`testing`、`gallery`（= `full` + `testing` + gallery 窗口）。

关掉 `inter` 时 `configure_fonts()` 只设置中日韩回退字体，`apply_theme!` 把 `Theme.font-family` 设为空，使用系统字体。不这样做的话，Slint 找不到名为 Inter 的字体会不加提示地换成别的。

始终可用、不设 feature：`Theme`、`Tokens`、`Motion`、`Shape`、`Icons`、`StateLayer`、`Ripple`（关掉 `ripple` 时不画）、`FocusRing`、`platform`、`placement`、`apply_theme!`。

`menu` 不依赖 `ripple`：是否画涟漪是运行时开关 `Theme.ripple`。

`gallery` 与 `testing` 分开，因为下游在 `dev-dependencies` 里开 `testing`，不应该为此编译整个 gallery。

### 4.2 `default`

`default = ["button", "segmented", "toggle-tile", "progress", "step-mark", "status-icon", "menu", "toast", "inter"]`，即现在就有的东西。要最小体积的使用方写 `default-features = false` 再逐个加。

以后新增的组件都不进 `default`。

### 4.3 实现

`build.rs` 按 `CARGO_FEATURE_*` 生成：

- `OUT_DIR/library/`：把启用的 `ui/*.slint`、用到的图标和 `slint-project.json` 复制过去，并生成 `lib.slint`。`DEP_NYANPASU_MATERIAL_PROJECT` 指向这里，使用方的 `build.rs` 不用改。复制而不是用绝对路径引用，是因为 Slint 按库目录判断文件属于哪个库、用哪个 edition。
- `OUT_DIR/windows.slint`：只包含启用的菜单、toast、gallery 窗口；一个都没有时不调用 Slint 编译器。

没启用的组件在 `lib.slint` 里导出一个占位类型。对几种写法实测，用 `struct` 占位的报错最清楚：

```
error: 'switch-needs-the-cargo-feature-switch-of-nyanpasu-material' cannot be used as an element
 --> ui/app.slint:1:87
```

直接不导出时的报错是 `No exported type called 'Switch' found in "@nyanpasu-material"`，看不出原因。

仓库里的 `ui/lib.slint` 保留为导出全部组件的完整版，供编辑器和 Slint LSP 使用；生成的 `lib.slint` 从同一份清单（`ui/components.json`：组件名、文件、feature）得出，用测试保证两者一致。

### 4.4 只增不减

Cargo 会合并依赖图里所有 feature。启用 feature 只会：把占位换成组件、增加 Rust 模块、增加窗口。不改变已启用组件的外观和接口。例外是已有的 `ripple`：开启后按下效果从状态层变成涟漪。它是运行时开关，保留现状并在文档写明。

`__apply_ripple!` 这种“宏展开随本 crate 的 feature 变化”的写法继续可用，因为合并后的 feature 对所有使用方一致。

### 4.5 三种配置的数据

试点（§7 批次 0）完成后用同一脚本测量 `最小`（`default-features = false` + `button`）、`典型`（`default` + `ripple`）、`全开`（`full`），记录编译时间和二进制大小，写进 `crates/nyanpasu-material/README.md`；之后每批更新一次。

### 4.6 现有使用方升级

| 变化 | 谁受影响 | 怎么改 |
| ---- | -------- | ------ |
| 引入 `default` | 无 | 不用改。要瘦身时写 `default-features = false` |
| `testing` 不再包含 `Gallery` | 用到 `nyanpasu_material::Gallery` 的测试；clash-nyanpasu 没有 | 改开 `gallery` |
| `StatusShape` → `StatusIcon`，`StatusKind` → `StatusIconKind`（批次 5） | crash-reporter 的 `parts.slint`、`dialog.slint` 等 | 改名。漏改会编译报错 |
| 图标属性从 `IconName` 改为 `image`（批次 2） | crash-reporter 的窗口 | `IconName.close` 改为 `Icons.close`；`in property <IconName>` 改为 `<image>` |
| `ButtonKind` 改为网页的变体名（批次 2） | crash-reporter 的窗口 | `filled`→`flat`、`text`→`basic`、`tonal` 不变、`danger` 改为 `flat` 加 `destructive: true` |

`menu`、`toast`、`placement`、`apply_theme!`、`WindowTheme`、`DEP_NYANPASU_MATERIAL_PROJECT` 的名字和签名不变。每个有破坏性变化的 PR 在描述里写迁移步骤。

## 5. 设计对比

### 5.1 取图

`compare/` 目录放工具，做法与 `oracle/` 生成颜色向量相同：网页是参照，生成的结果提交进仓库，Rust 测试拿它做对照。

1. **样例清单** `compare/specimens.json`：每个样例写组件、属性、状态、画布大小、要忽略的文字区域。网页和 Slint 两边读同一份。
2. **网页侧**：脚本把 clash-nyanpasu 固定提交（`compare/reference.json` 里的 `rev`）的前端导出到 `target/web-reference`，安装依赖，用一个很小的 Vite 页面渲染真实的 `@nyanpasu/ui` 组件，由 Playwright 的 Chromium 截图。悬停、按下、聚焦用真实的鼠标和键盘事件，不用模拟类名。动效结束后再截。
3. **Slint 侧**：`HeadlessPlatform` 渲染同名样例，派发真实的指针与键盘事件，把时钟推进到动效结束后截图。
4. 两边用同一个源色和明暗模式，2 倍缩放。颜色分别由 TypeScript 和 `nyanpasu-theme` 计算，先断言两边角色值相同，再比较图片。

状态：默认、悬停、按下、键盘聚焦、禁用；有选中态的再加选中 × 以上各项。每种都有明暗两张。

### 5.2 合格标准

逐样例判定，任一项不过就算失败：

| 项目 | 标准 |
| ---- | ---- |
| 外形 | 非背景像素的包围盒，每条边相差不超过 1 个物理像素 |
| 颜色 | 样例指定的取样点，每个通道相差不超过 2（255 制） |
| 像素 | 去掉文字区域和轮廓 1 像素抗锯齿带后，每通道相差超过 16 的像素不超过 0.5% |
| 文字 | 不做逐像素比较（两边的字形光栅化不同），比较文字区域包围盒，相差不超过 2 个逻辑像素 |

已知差异（如 superellipse 圆角）写进样例的 `differences`，包含原因和放宽后的数值；没有原因的放宽不允许。文档的差异表由它生成。

动效不靠截图判定：弹簧参数由 §5.3 从源文件比对；关键组件另取动效中间几个时间点的位置，与网页的解析解比较。

阈值在试点后按实际误差校准一次，改动记录在本文。

### 5.3 防止数值漂移

网页侧脚本同时从 `m3e-motion.ts`、`tokens.css`、`theme.css`、`spec.ts` 抽出弹簧、圆角、固定色，写成 `crates/nyanpasu-material/tests/fixtures/web-tokens.json`。Rust 测试断言 `.slint` 里的值与它一致。

### 5.4 什么时候跑

- `cargo test`（三个平台的 CI）：Slint 渲染结果对照已提交的网页截图和数值。不需要浏览器。
- 本机 `pnpm compare`：重新生成网页截图，输出并排的 HTML 报告（网页、Slint、差异图）到 `target/compare/`。
- 升级 `rev` 时重新生成。生成的图片依赖浏览器和字体版本，CI 不要求逐字节可重现，只检查清单完整。

## 6. 组件清单

网页基线的 `frontend/ui/src` 共 87 个模块（不含 `index.ts`、`styles.css`，`dnd-grid/` 算一个）。`compare` 的脚本检查清单与固定提交的模块一一对应，网页新增模块时会失败。

“限制”列：T = 需绕开旋转或缩放，B = 毛玻璃用不透明回退，M = 渐隐用渐变覆盖，P = 弹层裁剪在窗口内，S = 有 superellipse 圆角差异（几乎所有带圆角的组件都有，只在圆角 ≥ 16 px 时标出）。

| 模块 | 处理 | Slint 里的名字 | 批次 | 限制 | 说明 |
| --- | --- | --- | --- | --- | --- |
| `accordion` | 移植 | Accordion、AccordionItem | 4 | T | 箭头旋转改用 Path |
| `action-swap-text` | 移植 | ActionSwapText | 2 | — | 换字时的模糊去掉，保留位移和淡入 |
| `activity-entry-button` | 移植 | ActivityEntryButton | 5 | T | 铃铛和沙漏用 Path 按角度重算 |
| `adaptive-dialog` | 移植 | AdaptiveDialog | 6 | P | 按窗口宽度选 Dialog 或 Drawer |
| `alert` | 移植 | Alert | 1 | S | — |
| `alert-dialog` | 移植 | AlertDialog | 6 | T、P、S | — |
| `animated-item` | 合并到 base | — | 0 | — | 进出场动画写成 `Motion` 的用法，不单独成组件 |
| `animated-tabs` | 移植 | AnimatedTabs | 4 | — | — |
| `app-bar` | 移植 | AppBar | 4 | T、B | 标题缩放改为动画字号 |
| `badge` | 移植 | Badge、BadgeDot | 1 | — | — |
| `bottom-navigation` | 移植 | BottomNavigation | 4 | B | — |
| `breadcrumb` | 移植 | Breadcrumb | 1 | — | — |
| `button` | 已有，改造 | Button、IconButton | 2 | B | 补齐 7 种变体、5 种尺寸、形状、选中、加载 |
| `button-group` | 移植 | ConnectedButtonGroup、StandardButtonGroup | 2 | — | — |
| `card` | 移植 | Card、CardHeader、CardContent、CardFooter | 1 | S | — |
| `checkbox` | 移植 | Checkbox | 3 | — | — |
| `chip` | 移植 | FilterChip、AssistChip、SuggestionChip、InputChip | 2 | — | — |
| `circle` | 合并到 `progress` | — | 5 | — | 是环形进度的内部零件 |
| `code-block` | 移植 | CodeBlock、InlineCode | 2 | — | 先做无高亮的；高亮见 `shiki` |
| `collapsible` | 移植 | Collapsible | 4 | — | — |
| `color-scheme-swatch` | 移植 | ColorSchemeSwatch | 5 | — | — |
| `combobox` | 移植 | Combobox | 6 | T、B、P、S | 过滤逻辑用 Slint 的字符串函数，不够时放 Rust |
| `context-menu` | 已有对应 | Rust `menu` | 6 | T、P、S | 弹出窗口的菜单用现有级联菜单；窗口内的版本与 dropdown-menu 共用 |
| `copy-button` | 移植 | CopyButton | 2 | T | 剪贴板由使用方回调处理 |
| `date-time-field` | 移植 | DateTimeField | 7 | P、S | 日期运算放 Rust |
| `dialog` | 移植 | Dialog 及各部件 | 6 | T、P、S | — |
| `dnd-grid` | 移植 | DndGrid | 7 | — | 布局算法移植到 Rust，用普通值测试 |
| `drawer` | 移植 | Drawer | 6 | S | — |
| `dropdown-menu` | 移植 | DropdownMenu | 6 | T、B、P、S | 子菜单在旁边展开，不换页 |
| `empty-state` | 移植 | EmptyState | 1 | — | — |
| `expressive-choice` | 移植 | ExpressiveChoice | 5 | T | — |
| `fab-menu` | 移植 | FabMenu | 6 | T、P | — |
| `field` | 移植 | Field | 3 | — | — |
| `file-drop-zone` | 移植 | FileDropZone | 7 | — | 依赖 D-8 打开拖放；选文件由使用方回调 |
| `floating-boundary` | 合并到 `popover` | — | 6 | P | 弹层不越过的边界，写成弹层的属性 |
| `floating-inset` | 移植 | FloatingInset（单例） | 6 | — | 底部浮层互相让位的计算 |
| `floating-toolbar` | 移植 | FloatingToolbar | 2 | B、S | — |
| `glass-control-group` | 合并到 `glass-surface` | GlassControlGroup | 2 | B | — |
| `glass-surface` | 移植 | FloatingSurface | 2 | B | 只有不透明样式 |
| `hct-color-picker` | 移植 | HctColorPicker | 5 | — | HCT 换算用 `nyanpasu-color` |
| `highlight-text` | 移植 | HighlightText | 1 | — | 用 `StyledText`，分段由 Rust 完成 |
| `hover-card` | 移植 | HoverCard | 6 | T、B、P、S | — |
| `input` | 移植 | Input、PasswordInput、NumericInput、Textarea | 3 | — | 依赖 D-8 |
| `input-select` | 移植 | InputSelect | 6 | T、P、S | — |
| `item-group` | 移植 | ItemGroup、Item、ItemSwitch 等 | 1 | S | 开关行依赖 `switch` |
| `json-schema-form` | 移植（Q-2） | JsonSchemaForm | 7 | — | — |
| `kbd` | 移植 | Kbd | 1 | — | — |
| `launcher-menu` | 移植 | LauncherMenu 及各部件 | 6 | S | — |
| `lazy-image` | 移植（Q-3） | LazyImage | 7 | — | — |
| `loading-indicator` | 移植 | LoadingIndicator | 5 | T | 用 Path 变形 |
| `m3e-motion` | 已有，补齐 | Motion | 0 | T | 弹出动效见 D-6 |
| `material-shape` | 移植 | MaterialShape | 5 | T | 96 点多边形在 Rust 里按花瓣数、深度、角度计算 |
| `menu-surface` | 移植 | MenuSurface | 6 | T、B、S | — |
| `menubar` | 移植 | Menubar | 6 | T、P、S | — |
| `modal` | 移植 | Modal | 6 | T、P | 遮罩、焦点圈定、Esc |
| `navigation-list` | 移植 | NavigationList | 4 | T | — |
| `navigation-sidebar` | 移植 | NavigationSidebar | 4 | — | — |
| `notice-card` | 移植 | NoticeCard | 2 | B、S | — |
| `notice-stack` | 合并到 `notice-card` | NoticeStack | 2 | — | — |
| `number-stepper` | 移植 | NumberStepper | 3 | — | — |
| `popover` | 移植 | Popover | 6 | T、B、P、S | — |
| `progress` | 已有，改造 | LinearProgress、CircularProgress | 5 | T | 补波浪形、尺寸和环形 |
| `radio-group` | 移植 | RadioGroup、RadioCard | 3 | — | — |
| `ripple` | 已有 | Ripple | 0 | — | — |
| `ripple-shader` | 已有 | `src/ripple.rs` | 0 | — | 已在 CPU 上重写 |
| `scroll-area` | 移植 | ScrollArea | 4 | M | — |
| `search-field` | 移植 | SearchField | 3 | B | — |
| `segmented-button` | 已有，改造 | SegmentedButton | 2 | — | 现有 `Segmented` 保留给菜单 |
| `select` | 移植 | Select | 6 | T、B、P、S | — |
| `separator` | 移植 | Separator | 1 | — | — |
| `shape-toggle` | 移植 | ShapeToggle | 5 | T | — |
| `shared-tooltip` | 合并到 `tooltip` | SharedTooltip | 6 | P | 多个触发处共用一个气泡 |
| `shiki` | 移植（Q-1） | Rust `highlight` | 7 | — | 颜色用 `nyanpasu-theme` 的 `syntax` |
| `sidebar` | 合并到 `navigation-sidebar` | — | 4 | — | 只是带滚动的容器 |
| `skeleton` | 移植 | Skeleton | 1 | — | — |
| `slider` | 移植 | Slider | 0 | — | — |
| `slider-sidebar` | 移植 | SliderSidebar | 4 | — | — |
| `snackbar` | 不移植（Q-4） | — | — | — | `toast` 的别名 |
| `sparkline` | 移植 | Sparkline | 5 | — | 曲线计算放 Rust |
| `split-button` | 移植 | SplitButton | 6 | T、P | — |
| `status-shape` | 移植（D-4） | StatusShape | 5 | T | — |
| `storage-bar` | 移植 | StorageBar | 1 | — | — |
| `switch` | 移植 | Switch、SwitchItem | 0 | — | 加载中的环形进度先画在组件内，批次 5 改用 `progress` |
| `text-marquee` | 移植 | TextMarquee | 1 | M | — |
| `theme-mockup` | 移植 | ThemeMockup | 5 | — | — |
| `toast` | 已有，补齐 | Rust `toast`、ToastPill | 6 | S | 现有的是桌面 toast；补窗口内的一份和排队规则 |
| `tooltip` | 移植 | Tooltip | 6 | T、P | — |

不移植为组件的只有 `snackbar`。其余全部移植或合并。

## 7. 批次与 PR

按依赖排序，每批一个或几个 PR，用 `gh stack link` 串联，merge commit 合并。

| 批次 | 内容 |
| ---- | ---- |
| 0 基础与试点 | feature 机制、全部颜色角色、`Shape`、`Icons`、`FocusRing`、弹簧；对比工具；文档骨架；`switch`、`slider` |
| 1 表面与展示 | `card`、`badge`、`separator`、`kbd`、`skeleton`、`empty-state`、`alert`、`breadcrumb`、`highlight-text`、`storage-bar`、`text-marquee`、`item-group` |
| 2 动作 | `button` 改造、`button-group`、`segmented-button`、`chip`、`copy-button`、`action-swap-text`、`floating-toolbar`、`glass-surface`、`notice-card`、`code-block` |
| 3 输入 | `field`、`input`、`search-field`、`number-stepper`、`checkbox`、`radio-group`；D-8 |
| 4 导航与布局 | `scroll-area`、`navigation-list`、`navigation-sidebar`、`slider-sidebar`、`animated-tabs`、`app-bar`、`bottom-navigation`、`accordion`、`collapsible` |
| 5 表现力组件 | `material-shape`、`status-shape`、`shape-toggle`、`expressive-choice`、`loading-indicator`、`progress` 改造、`sparkline`、`activity-entry-button`、`color-scheme-swatch`、`hct-color-picker`、`theme-mockup` |
| 6 弹层 | `menu-surface`、`popover`、`tooltip`、`hover-card`、`select`、`combobox`、`input-select`、`dropdown-menu`、`context-menu`、`menubar`、`split-button`、`fab-menu`、`launcher-menu`、`modal`、`dialog`、`alert-dialog`、`adaptive-dialog`、`drawer`、窗口内 `toast`、`floating-inset` |
| 7 复杂组件 | `date-time-field`、`dnd-grid`、`file-drop-zone`、`lazy-image`、`shiki`、`json-schema-form` |

每个组件的完成标准：

- §5.2 全部通过，或差异有原因。
- 键盘操作、焦点环、`accessible-*` 齐全；1×、1.5×、2× 缩放和中日韩文字有渲染测试。
- 出现在 gallery 示例和 `docs/components.md`（用法、feature、网页对应、差异）。
- 有对应 feature，`--no-default-features --features <它>` 能单独编译。逐个检查由 CI 的一个任务完成。

每个 PR 提交前本地跑 `cargo fmt --check`、`clippy -D warnings`（全开，以及该批新增的单独组合）和 `cargo test`。

## 8. 文档

| 文件 | 内容 | 源头 |
| ---- | ---- | ---- |
| `crates/nyanpasu-material/README.md` | 安装、features、三种配置的数据 | 本仓库 |
| `crates/nyanpasu-material/docs/components.md` | 每个组件的用法、feature、网页对应模块、差异 | 本仓库；差异表由样例清单生成 |
| `crates/nyanpasu-material/docs/design.md` | 原生窗口的设计规范 | 见下 |

设计语言的源头仍是 clash-nyanpasu 的 `design-language.md`。`design.md` 只写原生窗口的差别和怎么用本库做到，不复述网页规则；每节链接到源文档的固定提交。会随时间改变的数值（圆角、弹簧、固定色）不抄进文档，只存在于 `.slint` 和 §5.3 的检查里。

| 源文档章节 | 处理 |
| ---------- | ---- |
| Color pairing, states, and borders；10-step shape scale | 引用，列出 `Theme.colors`、`Shape` 的对应名字 |
| Standardized A17 tonal surface ladder | 改写：只保留原生窗口有的几级 |
| Dialog and modal actions | 引用，加上原生窗口的内边距和按钮顺序 |
| Floating actions and FAB hierarchy；Floating layer stacking | 引用层级；`z-index` 与 CSS 变量改写为 Slint 的声明顺序和属性 |
| Context menus | 改写：原生菜单级联展开（用户规定），不用网页的换页和返回按钮 |
| Popup reveal motion；Gesture- and scroll-driven motion | 改写：D-6；“跟随输入进度”的原则保留 |
| Transient feedback（Toast） | 引用；加上桌面 toast 与窗口内 toast 的区别 |
| Adaptive width tiers | 引用断点 |
| Dashboard widgets | 引用；悬浮窗沿用其中的颜色和图表规则 |
| Android 17 frosted translucency | 改写：原生窗口只用不透明回退 |
| Native windows | 以本仓库为准；源文档那一节以后改成指向这里的链接（在 clash-nyanpasu 另开 PR） |
| Permitted non-dynamic color exceptions；Must not | 引用，去掉 Tailwind 类名 |
| `typescript.md`：Choose the control for a setting value；Compose modals；Keep floating overlays clear | 前两节改写为 Slint 写法，第三节只保留“弹层不越过标题栏”的规则 |
| Package ownership、color engine、Unsaved-change actions、Activity Center、路由与 i18n 等 | 不收：只和应用或前端工程有关 |

## 9. 没有验证的部分

- 所有窗口都只在离屏渲染下看过，没有在真实显示器上看过；焦点、IME、拖放、动画手感和 macOS / Windows 的行为都没有实测。
- Linux 用 FemtoVG 渲染，离屏测试用软件渲染器，两者的抗锯齿和阴影可能不同。
- winit 后端没开 `accessibility`（原因见 clash-nyanpasu 的规范 §3.2），`accessible-*` 只能用测试检查属性，没有用读屏软件试过。

## 10. 需要用户决定

下面几项先按“默认”做，都不影响批次 0–2：

| 编号 | 问题 | 默认 |
| ---- | ---- | ---- |
| Q-1 | `shiki` 支持 20 多种语言。应用实际只用 json、bash、markdown | 用 Rust 的 `syntect`（纯 Rust 正则）做成单独 feature，只带 json、yaml、bash、markdown、toml、javascript 的语法 |
| Q-2 | `json-schema-form` 要在 Rust 里解析 schema 并管理草稿 | 移植，放最后一批；行为以网页测试为准 |
| Q-3 | `lazy-image` 在网页靠浏览器加载 | 只做加载中、成功、失败三态的外观，图片由使用方传入，本库不联网 |
| Q-4 | `snackbar` 在网页已是 `toast` 的别名，且规范说不再使用 | 不移植 |
