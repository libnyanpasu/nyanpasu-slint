# nyanpasu-material：全量移植 `@nyanpasu/ui`

**日期：** 2026-12-25
**状态：** r4，已开工。r1 到 r3 各由 Gemini 4 Neon 和 Gemini 4 Carbon 评审一次，处理结果见 §11。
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

两者只差 384 字节：没调用的窗口代码会被链接器去掉。所以 feature 能省的是编译时间（§2.2、§2.3），不是代码体积。唯一能明显减小二进制的是内置字体：`configure_fonts()` 一定会引用它，当时约 470 KB，加上 500 字重后约 560 KB。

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
| `drop-shadow-*`          | 可用   | 例子渲染正确                                                             | 普通窗口里的对话框、浮动按钮和弹层可以用；独立的透明窗口（菜单、桌面 toast）不加阴影（现有规则） |
| `Path` 填充、描边、虚线  | 可用   | 例子渲染正确                                                             | 环形进度、曲线图、`MaterialShape` |
| 圆角裁剪                 | 可用   | 例子渲染正确                                                             | — |
| `Rectangle` 虚线边框      | 没有对应能力 | `Rectangle` 只有实线边框                                            | 用 `Path` 的 `stroke-dash-array` |
| `StyledText` 的背景、圆角、内边距 | 没有对应能力 | `i-slint-common` 的 `Style` 只有粗斜体、删除线、代码、链接、下划线、颜色 | `highlight-text` 分段绘制，见 §6 |
| 运行时决定色标数量的渐变 | 没有对应能力 | `@linear-gradient` 的色标写死在 `.slint` 里                              | `hct-color-picker` 的轨道由 Rust 生成一条图片 |
| `animate` 的 `spring(bounce)` | 可用 | 与 `motion/react` 的解析解逐点比较，最大差 0.13%                       | 见 §3.3 |

其他平台边界：

- `PopupWindow` 在 winit 后端被裁剪在所属窗口内，关闭时立即销毁，没有退场动画；内置定位只会贴边，不会翻到另一侧。用法见 §3.6。要超出窗口的菜单继续用 Rust 的级联 `menu`。
- `select_overlay_backend()` 在 Windows 上对整个进程调用 `ImmDisableIME`，还关闭了文件拖放。含文本输入的窗口因此打不了中日韩文字，见 D-8。
- winit 后端不处理 `HoveredFile`、`DroppedFile`，三个平台的 `DropArea` 都收不到系统拖进来的文件，只打开窗口的拖放开关不够。见 D-8。
- 系统的“减少动态效果”：编译器给每个 `animate` 加了判断，系统要求减少动效时直接跳到终点（`lower_expression.rs` 的 `honor_reduced_motion`，已实测）。但后端只在 Windows 读取这个设置；`animation-tick()` 和 `Timer` 驱动的循环动效也不受它控制。见 D-9。
- `@children` 里的子组件拿不到父组件的状态，也不知道自己是第几个；父组件也量不到它们。见 §3.4。
- 拖拽排序：`DragArea` / `DropArea` 是 1.19 的正式元素，`dnd-grid` 那一批开工时先用最小例子确认能在窗口内拖动和自动让位，不行就用 `TouchArea` 加 Rust 布局算法。

## 3. 组件库设计

### 3.1 颜色

组件只使用 `Theme.colors` 的颜色角色。`Tokens` 现有 22 个字段，批次 0 一次补齐，避免后面每批都改结构：

| 来源 | 内容 |
| ---- | ---- |
| `nyanpasu-color` 的 `Role` | 全部 49 个颜色角色，含 `theme-mockup` 用的 `primary-fixed-dim` |
| 网页 `theme.css` | 8 组固定色 `*-container` / `on-*-container` |
| 网页 `tokens.css` | `tc`、`ok`、`warn`、`series-1…5` |
| `nyanpasu-theme` 的 `SyntaxColors` | 代码高亮的颜色 |

固定色不随源色变化，但明暗各有一套值，所以和其他角色一样放在 `Tokens` 里、随 `Theme` 切换明暗，不做单独的单例。数值由 §5.3 的检查和网页比对。字段清单只写一处，`ThemeTokens` 和 `apply_theme!` 都由它生成。

现有字段 `surface` 实际是 `surface-container-high`，与网页的 `surface`（页面底色）同名不同义。直接改含义会让下游在没有编译错误的情况下变色，因此：

- 新增字段用网页的名字：`surface-container-lowest`、`surface-container-low`、`surface-container`、`surface-container-high`、`surface-container-highest`。
- 新增语义角色 `canvas`：普通窗口的底色，亮色是 `surface-container-low`，暗色是 `background`。规范和现有的报告窗口都是这样，亮色下才衬得出白色的 `card`。
- `Role` 里的 `surface` 与 `background` 同值，不再另加字段；`SyntaxColors` 的字段加 `syntax-` 前缀（`syntax-string` 等）。
- 旧字段 `surface`、`surface-low`、`surface-highest`、`card` 都保留，注释写明对应关系。`card` 仍是有用的语义角色；前三个库内不再使用，用测试禁止。

网页有几处没用颜色角色，处理如下，差异写进样例清单：

| 位置 | 网页 | 这里 |
| ---- | ---- | ---- |
| `toast` 暗色文字 | `white` | `on-surface` |
| `lazy-image` 没有图片时 | `slate-200` / `slate-700` | `surface-container-highest` |
| `slider`、`animated-tabs`、`date-time-field` 焦点环的间隙 | 漏写颜色，暗色下是一圈白边 | 透明，露出底色 |
| `hct-color-picker` 色块上的勾 | 黑或白 | 保留黑白。色块是任意颜色，这是规范允许的例外 |

桌面 toast 用 `inverse-surface`，窗口内 toast 用 `surface-container-*`，两者有意不同：前者浮在任意桌面背景上。

### 3.2 尺寸、形状、图标

- `Shape` 单例：M3E 的 10 级圆角（`none` 到 `full`），组件不写裸数字。
- `Icons` 单例：每个图标一个 `out property <image>`，没用到的不会嵌入（§2.1）。新组件的图标属性类型是 `image`，使用方也可以传自己的图。
- 现有 `IconName` / `Icon` 对外保留到批次 2，见 §4.6；之后只在库内供菜单和 toast 窗口使用。
- 字体：网页大量使用 500 字重，现在只内置了 400 和 600。`inter` 补上 `Inter-Medium.ttf`，来源和许可证与现有两个文件相同。
- 焦点环 `FocusRing`：2 px `primary`，外扩 2 px。网页用 `:focus-visible`，只有键盘聚焦才显示；Slint 用 `focus-gained(reason)` 里的 `FocusReason` 区分，鼠标点击不显示。它与状态层分开：现有 `StateLayer` 聚焦时叠底色加内描边，网页没有这一层，新组件不沿用。

- 悬停颜色按网页的变体逐个实现，不统一用状态层。网页的 `flat`、`tonal`、`fab` 等是 `brightness-95`（暗色 `105`），`basic`、`stroked` 叠 8% `on-surface`，`raised`、`glass` 换一级表面色。实测 `c.mix(black, 95%)`、`c.brighter(5%)` 与 CSS 亮度的结果逐通道相等。
- `Ripple` 增加四角半径（连接按钮组和分裂按钮的圆角不对称），以及 `status-shape` 要用的不透明度、闪光强度、半径比例和“停在按下处”。

### 3.3 动效

`Motion` 单例增加 `m3e-motion.ts` 的 12 组弹簧。Slint 的 `spring(bounce)` 配 `duration` 与刚度、阻尼可以精确互换（质量为 1）：

```
duration = 2π / √stiffness      bounce = 1 − damping / (2 √stiffness)
```

例如开关滑块的 `stiffness 600, damping 32` 对应 `256.5ms, spring(0.347)`。所有时长都取自 `Motion`，组件不写裸时长，这样 D-9 只需改一处。空间类弹簧用于位置、尺寸、圆角；效果类弹簧用于颜色和透明度，不回弹。

### 3.4 组件写法的共同要求

- 属性名跟 Slint 标准控件（`checked`、`enabled`、`value`、`text`），变体名跟网页（`flat`、`tonal`、`basic` 等）。
- 状态由使用方持有的，和标准控件一样用 `in-out property` 加回调；网页的“受控 / 非受控”两种写法不照搬。
- 网页靠 React context 和 `:first-child` 联动的组件，在 Slint 里分两种写法：
  - 子项结构相同的，用数组属性传入，组件自己算首尾圆角、滑动指示条、兄弟让位和方向键：`ConnectedButtonGroup`、`StandardButtonGroup`、`SegmentedButton`、`AnimatedTabs`、`BottomNavigation`、`Breadcrumb`、`StorageBar`、`RadioGroup`，以及选择器和菜单的列表项。
  - 内容任意的容器保留 `@children`，子部件用属性说明自己的位置（`GroupPosition`：`only`、`first`、`middle`、`last`）和状态（`open`、`invalid` 等），由使用方绑定：`ItemGroup`、`LauncherMenuGroup`、`NavigationListGroup`、`Card`、`Accordion`、`RadioCard`、`Field`。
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
| D-7 | 禁用态：没有重叠层的控件直接用带透明度的颜色（文字和图标 38%，填充和描边 12%，与网页相同）；有重叠层的（`switch`、`slider` 等）把 38% 预先与所在表面混合，表面色是可设置的属性，默认 `canvas` | 前者能贴合任意底色；后者避免重叠处透出下层。现有 `ToggleTile` 和菜单行也按此整改 |
| D-8 | `platform` 增加带选项的入口（`text_input`、`file_drop`），原 `select_overlay_backend()` 行为不变。`file_drop` 除了打开窗口开关，还用 winit 的窗口事件把拖入、离开、放下转给 `FileDropZone`。这些事件不带坐标，收到时再向系统查询光标位置来判断落在哪个区域；winit 在 Wayland 上没有这些事件，只能点击选择文件，写进文档 | 悬浮窗的资源占用目标不变；Slint 自己不转发这些事件 |
| D-9 | `Theme` 增加 `reduced-motion`，由使用方设置；为真时 `Motion` 的时长都是 0，循环动效（进度、加载、变形、跑马灯、骨架屏、涟漪）换成网页的静态样子。三个平台都提供读取系统设置的函数，读不到时返回 `false`。涟漪关掉后，按下要退回状态层的不透明度，不能没有反馈 | Slint 只在 Windows 读取，且管不到循环动效 |
| D-10 | `json-schema-form` 移植，行为以网页测试为准 | 用户要求全量 |
| D-11 | `lazy-image` 只做外观，有四种状态：没有图片、加载中、成功、失败。图片由使用方传入 | 本库不联网 |
| D-12 | `snackbar` 不移植 | 在网页已是 `toast` 的别名，规范说不再使用 |
| D-13 | `Button` 保留网页没有的 `destructive` 属性，配色取网页的 `AlertDialogAction` | 现有 `danger` 按钮要有去处 |
| D-14 | `Button` 不写 `kind` 时是 `flat`，网页是 `basic` | crash-reporter 有四个主按钮没写 `kind`，跟网页改会不报错地变成没有底色的文字按钮 |

### 3.6 弹层

`PopupWindow` 打开时会夺走焦点，并且截走弹层以外的所有指针事件（`i-slint-core` 的 `window.rs`）。这对下拉菜单正合适，对提示气泡则会让触发处立刻失去悬停。所以分四种：

| 种类 | 做法 |
| ---- | ---- |
| 点击打开、接管焦点、点外面就关：`popover`、`dropdown-menu`、窗口内的 `context-menu`、`split-button`、`fab-menu`、`select`、`combobox`、`date-time-field` | `PopupWindow`。没有退场动画，记入差异。子菜单和父菜单画在同一个 `PopupWindow` 里：再开一个会让父菜单收不到悬停。`combobox` 的搜索框本来就在弹层里，不受抢焦点影响 |
| 不能抢焦点、不能挡住触发处：`tooltip`、`shared-tooltip`、`hover-card`、`input-select` 的候选列表、`menubar`（展开后要能悬停切到相邻一栏） | 画在窗口顶层的 `OverlayHost` 里 |
| 盖住整个窗口的：`modal`、`dialog`、`alert-dialog`、`drawer`、窗口内 toast | 窗口顶层的覆盖层组件，遮罩 32%，有退场动画，可以禁止 Esc 和点击外部关闭 |
| 要超出窗口的菜单 | 现有 Rust 级联 `menu` |

`OverlayHost` 由使用方放在窗口的最后一个子元素，feature 是 `overlay-host`，前两种弹层都依赖它。它只做三件事：

- 把窗口大小和不能越过的边界（如标题栏）写进 `Overlay` 单例，供前两种弹层定位。组件自己读不到所在窗口的大小，所以必须有它。
- 画文字提示。
- 用 `@children` 承载其他面板。`hover-card`、`menubar`、`input-select` 各自提供放进来的面板组件，`OverlayHost` 不反过来依赖它们。

放不下时翻到另一侧的计算写成 `.slint` 的纯函数，用普通数值测试。批次 6 要注意：点外面关闭时，拦截层要给触发栏留出空洞，否则 `menubar` 不能悬停切栏、`input-select` 点不到输入框；父子菜单拼成 L 形时，空出来的角也要能点击关闭；向左展开时 `PopupWindow` 的 `x` 要由已知宽度算出，不能读 `self.width`。

`context-menu` 出现时不带 6 px 位移，与网页一致。

## 4. Feature 方案

### 4.1 划分

三类：

1. **组件 feature**：每个组件一个。组件用到别的组件时写成 feature 依赖，依据是网页源码的真实 `import`（表见 §6.2）。测试检查每个 `.slint` 文件的 `import` 都落在自己 feature 的依赖范围内。
2. **分组**：见下表。`full` 包含全部组件和 Rust 部分，不含 `testing`、`gallery`。
3. **Rust 部分**：`menu`（级联菜单窗口，依赖 `segmented`、`toggle-tile`）、`toast`（toast 窗口）、`inter`（内置字体，补 500 字重后约 700 KB）、`ripple`、`testing`、`gallery`（= `full` + `testing` + gallery 窗口）。

分组沿用网页 gallery 的页面：

| 分组 | 包含 |
| ---- | ---- |
| `actions` | `button`、`button-group`、`split-button`、`floating-toolbar`、`fab-menu`、`segmented-button`、`action-swap-text`、`copy-button`、`glass-surface`、`segmented`、`toggle-tile` |
| `expressive` | `expressive-choice`、`shape-toggle`、`material-shape`、`status-shape`、`loading-indicator`、`progress`、`activity-entry-button`、`theme-mockup` |
| `inputs` | `input`、`field`、`radio-group`、`search-field`、`number-stepper`、`date-time-field`、`select`、`input-select`、`combobox`、`file-drop-zone`、`switch`、`checkbox`、`slider`、`chip`、`hct-color-picker`、`color-scheme-swatch`、`json-schema-form` |
| `navigation` | `animated-tabs`、`app-bar`、`bottom-navigation`、`breadcrumb`、`navigation-list`、`navigation-sidebar`、`slider-sidebar`、`sidebar`、`menubar`、`launcher-menu`、`accordion`、`collapsible`、`scroll-area`、`separator`、`dnd-grid` |
| `surfaces` | `card`、`badge`、`item-group`、`sparkline`、`storage-bar`、`highlight-text`、`text-marquee`、`kbd`、`code-block`、`skeleton`、`lazy-image`、`empty-state`、`step-mark`、`status-icon` |
| `overlays` | `modal`、`dialog`、`alert-dialog`、`alert`、`adaptive-dialog`、`drawer`、`popover`、`hover-card`、`dropdown-menu`、`context-menu`、`menu-surface`、`tooltip`、`overlay-host`、`floating-inset`、`toast-pill`、`notice-card` |

`shiki` 不进 `surfaces`，否则只要卡片的使用方也会带上语法高亮的依赖；它只在 `full` 里。

始终可用、不设 feature：`Theme`、`Tokens`、`Motion`、`Shape`、`Icons`、`StateLayer`、`Ripple`（关掉 `ripple` 时不画）、`FocusRing`、所有公开的枚举和结构体、`platform`、`placement`、`configure_fonts`、`set_font_language`、`apply_theme!`。关掉 `inter` 只是不带那三个字体文件，中日韩回退照常。

`menu` 不依赖 `ripple`：是否画涟漪是运行时开关 `Theme.ripple`。`gallery` 与 `testing` 分开，因为下游在 `dev-dependencies` 里开 `testing`，不应该为此编译整个 gallery。

**字体**：`Theme.font-family` 现在是写死的 `out property`，改为可设置。`configure_fonts()` 成功注册 Inter 后做个标记，`apply_theme!` 看到标记才填 `Inter 14pt`（网页用的光学尺寸），否则留空用系统字体。否则 Slint 找不到这个字体会不加提示地换成别的。

**现有代码的拆分**：`MenuIcon` 移到共用模块并在 `menu` 里重新导出，这样 `toast` 能单独编译；`controls.slint`、`status.slint` 按组件拆成单独文件；`render_tests.rs` 按 `menu`、`toast`、`gallery` 分开；示例 `gallery` 改为需要 `gallery`；`tests/ripple.rs` 用自带的小窗口。自引用的 dev-dependency 加 `default-features = false`，否则跑测试时 `default` 总会被打开，漏写的依赖查不出来。

### 4.2 `default`

`default = ["button", "segmented", "toggle-tile", "progress", "step-mark", "status-icon", "menu", "toast", "inter"]`，即现在就有的东西。要少编译的使用方写 `default-features = false` 再逐个加。

feature 名从批次 0 起就固定，组件改名（§4.6）不影响 feature 名。以后新增的组件都不进 `default`，除非已在 `default` 里的组件依赖它。

### 4.3 实现

`build.rs` 按 `CARGO_FEATURE_*` 生成：

- `OUT_DIR/library/ui/` 和 `OUT_DIR/library/assets/icons/`：与源码目录的层级相同，图标的相对路径不用改。复制启用的 `.slint` 文件、公共文件、全部图标（没用到的不会嵌入）和 `slint-project.json`，并生成 `lib.slint`。`DEP_NYANPASU_MATERIAL_PROJECT` 指向其中的 `slint-project.json`，使用方的 `build.rs` 不用改。复制而不是用绝对路径引用，是因为 Slint 按库目录判断文件属于哪个库、用哪个 edition。
- 对比样例和逐组件导入检查不放在这里，见 §5.1。
- `OUT_DIR/library/ui/windows.slint`：只包含启用的菜单、toast、gallery 窗口。一个都没有时不调用 Slint 编译器，`src/lib.rs` 的 `mod ui` 也用同样的条件关掉。

要注意的四点：

- 显式输出 `rerun-if-changed`：`ui`、`assets`、`build`、`build.rs`。`slint-build` 只会登记 `OUT_DIR` 里的副本，不写的话改源文件不会重新生成。
- 内容没变就不重写文件，避免下游无谓地重编；多出来的旧文件要删掉。
- 写进 `.slint` 的路径一律用 `/` 和相对路径，Windows 的 `\` 会被当成转义。
- 仓库里的 `ui/lib.slint` 就是清单：每行导出一个文件，标记行之后的每个文件对应同名的 feature。`build.rs` 直接读它生成过滤后的版本，编辑器和 Slint LSP 也用它，不需要另外维护一份 `components.json`。

没启用的组件导出一个占位名。逐种实测报错：

| 种类 | 占位 | 使用时的报错 |
| ---- | ---- | ------------ |
| 组件 | 同名 `struct` | `'needs-the-cargo-feature-switch-of-nyanpasu-material' cannot be used as an element` |
| 单例 | 空的 `global` | `'<同上格式的提示>' does not have a property 'bottom'` |
| `Dialog`、`Tooltip`、`RadioGroup` | 不导出 | `No exported type called 'Tooltip' found in "@nyanpasu-material"` |
| 枚举、结构体 | 不占位，始终导出 | — |

`Dialog`、`Tooltip` 与 Slint 的内置元素同名（`RadioGroup` 在 1.19.0 是编译器内部元素，不会顶掉占位）。实测用 `struct` 占位时，`Tooltip { … }` 会绕过占位，直接用上内置的 `Tooltip`；用空 `global` 占位虽然报错，但是 `Cannot create an instance of a global component`，不含提示。不导出能在 `import` 那一行就拦住，该开哪个 feature 写在组件文档里。测试用编译器的 `lookup_element` 查每个导出名，新组件重名时会失败；`Tab`、`MenuItem` 这类只能放在特定父元素里的名字也查得出来。

枚举和结构体没有合适的占位：换成 `struct` 能通过编译，换成 `component` 则报 `'ButtonKind' is not a valid type`，看不出和 feature 有关。它们不产生代码，所以集中放在始终复制的 `types.slint` 里。用到枚举就一定会用到对应组件，提示在那里给出。

直接不导出时的报错是 `No exported type called 'Switch' found in "@nyanpasu-material"`，看不出原因，所以其他组件都用占位。上面的报错文字由测试断言。

### 4.4 只增不减

Cargo 会合并依赖图里所有 feature。启用 feature 只会：把占位换成组件、增加 Rust 模块、增加窗口。不改变已启用组件的外观和接口。有两个例外，都在文档写明：

- `ripple`（已有）：开启后按下效果从状态层变成涟漪。它有运行时开关 `Theme.ripple`。
- `inter`：开启并且调用了 `configure_fonts()` 后使用 Inter。没调用的使用方不受影响。

`shiki` 开启后不会让 `CodeBlock` 自动变色，要由使用方把高亮结果传进去。

`__apply_ripple!` 这种“宏展开随本 crate 的 feature 变化”的写法继续可用，因为合并后的 feature 对所有使用方一致。

### 4.5 三种配置的数据

试点（§7 批次 0）完成后用同一脚本测量 `最小`（`default-features = false` + `switch`）、`典型`（`default` + `ripple`）、`全开`（`full`），记录编译时间和二进制大小，写进 `crates/nyanpasu-material/README.md`；之后每批更新一次。

批次 0 的结果：调试构建里重编本 crate 和使用方，最小 2.5 s，典型 6.0 s，全开 5.9 s。同一个窗口用最小和全开编译，release 产物相差 569,088 字节，与三个 Inter 字体文件的 561,768 字节基本相同。

### 4.6 现有使用方升级

会让下游改代码的变化全部集中在批次 2 的一个 PR，下游只需要改一次。批次 0、1 只增加，不改名；例外是 `Gallery` 移出 `testing`（clash-nyanpasu 没用到它）和字体的光学尺寸，批次 0 就生效。

| 变化 | 谁受影响 | 怎么改 |
| ---- | -------- | ------ |
| 引入 `default` | 无 | 不用改。要少编译时写 `default-features = false` |
| 内置 Inter 从 18pt 光学尺寸改为网页用的 14pt（批次 0） | 所有调用 `configure_fonts()` 的窗口：拉丁文字宽约 1.7%。字体名从 `Inter 18pt` 变为 `Inter 14pt` | 用 `Theme.font-family` 的不用改；写死字体名的要改。窗口里刚好放下的文字要看一眼：crash-reporter 的搬迁窗口在最小尺寸 520×500 下会多换一行，`relocation.slint` 的 `min-height` 和 `relocation_render_tests.rs` 里的尺寸要从 500 改为 505 |
| `testing` 不再包含 `Gallery` | 用到 `nyanpasu_material::Gallery` 的测试；clash-nyanpasu 没有 | 改开 `gallery` |
| `StatusShape` → `StatusIcon`，`StatusKind` → `StatusIconKind` | crash-reporter 的 `parts`、`dialog` 等 | 改名。漏改会编译报错 |
| 图标属性从 `IconName` 改为 `image`；`Icon`、`IconName` 不再导出 | crash-reporter 的窗口 | `IconName.close` → `Icons.close`；`in property <IconName>` → `<image>`；`Icon { name: … }` → `Image { source: …; colorize: …; }` |
| `ButtonKind` 改为网页的变体名 | 同上 | `filled` → `flat`，`text` → `basic`，`tonal` 不变，`danger` → `flat` 加 `destructive: true`。没写 `kind` 的按钮仍是 `flat`（原来的 `filled`），不用改 |
| `IconButton` 增加五档尺寸和 `enabled` | 同上 | 默认档仍是 36 px，不用改 |
| `Progress` → `LinearProgress`，数值仍是 0 到 1 | `relocation`、`reporter` | 改名。批次 1 加入新名字时旧的 `Progress` 原样保留，批次 2 再删。轨道色从 `secondary-container` 变为网页的 `surface-container-highest` |

`value` 保持 0 到 1，不跟网页的 0 到 100：改了量纲而名字相近，漏改时进度条会停在 1% 而不报错。

`Segmented`、`ToggleTile`、`StepMark`、`StateLayer`、`Accent`、`Tokens` 的旧字段、`menu`、`toast`、`placement`、`apply_theme!`、`WindowTheme`、`DEP_NYANPASU_MATERIAL_PROJECT` 的名字和用法不变。每个有破坏性变化的 PR 在描述里写迁移步骤。

## 5. 设计对比

### 5.1 取图

`compare/` 目录放工具，做法与 `oracle/` 生成颜色向量相同：网页是参照，生成的结果提交进仓库，Rust 测试拿它做对照。

1. **样例清单** `compare/specimens.json`：每个样例写组件、属性、状态、画布大小、取样点。画布四周至少留 4 px 给焦点环。网页和 Slint 两边读同一份。
2. **网页侧**：脚本把 clash-nyanpasu 固定提交（`compare/reference.json` 里的 `rev`）的前端导出到 `target/web-reference`，安装依赖，用一个很小的 Vite 页面渲染真实的 `@nyanpasu/ui` 组件，由 Playwright 的 Chromium 截图。悬停、按下、聚焦用真实的鼠标和键盘事件，不用模拟类名。动效结束后再截。文字的位置用 `Range.getBoundingClientRect()` 自动导出，不手写坐标。
3. **Slint 侧**：`HeadlessPlatform` 渲染同名样例，派发真实的指针与键盘事件，把时钟推进到动效结束后截图。
4. 两边用同一个源色和明暗模式，2 倍缩放。画布都铺满不透明的 `canvas`；要测卡片里的控件时，样例写明画布用哪个角色，并把它传给组件的表面色。底色不一致时，禁用态的颜色一定对不上。颜色分别由 TypeScript 和 `nyanpasu-theme` 计算，先断言两边角色值相同，再比较图片。

Slint 侧的样例窗口、占位报错和逐组件导入检查放在单独的 crate `crates/nyanpasu-material-compare`（`publish = false`）。它是 `nyanpasu-material` 的真实使用方：Cargo 只把 `DEP_NYANPASU_MATERIAL_PROJECT` 传给使用方，本 crate 自己的测试拿不到；放在外面也不会让 `testing` 重新带上窗口。

状态：默认、悬停、按下、键盘聚焦、禁用；有选中态的再加选中 × 以上各项。每种都有明暗两张。

### 5.2 合格标准

逐样例判定，任一项不过就算失败：

| 项目 | 标准 |
| ---- | ---- |
| 外形 | 组件根元素的布局框，每条边相差不超过 1 个物理像素。网页取 `getBoundingClientRect()`，Slint 取 `ElementHandle` 的几何，不从像素里找，否则没有底色的组件会量成文字的大小。宽度由文字撑开的，样例给固定宽度；给不了的，那个方向放宽到 2 个逻辑像素 |
| 颜色 | 样例指定的取样点，每个通道相差不超过 2（255 制） |
| 像素 | 只比布局框以内，聚焦样例向外多算 4 px 把焦点环包进来。去掉文字区域和网页图里颜色边缘两侧各 1 个物理像素（抗锯齿带，只按网页图算）后，每通道相差超过 16 的像素不超过布局框面积的 0.5%，并且没有超过 12 个物理像素的连片。只看比例时，`slider` 这种大部分是空白的组件会漏掉很多错误 |
| 部件 | 样例列出的关键部件（滑块、轨道等），两边的布局框每条边相差不超过 1 个物理像素。网页按 `data-slot` 找，Slint 按元素名找 |
| 小图形 | 图标、勾、圆点、细线在样例指定的小框内比前景覆盖率，相对误差不超过 10%（不是百分点） |
| 阴影 | 在布局框以外，单独取样 |
| 文字位置 | 网页用 `Range.getBoundingClientRect()` 划出搜索区，两边都取区内偏离底色的墨迹范围，相差不超过 2 个逻辑像素。不直接比行框，两边的行高算法不同 |
| 文字颜色与字重 | 与底色任一通道相差超过 8 的算墨迹。偏离底色最远的 10% 像素取中位颜色，每通道相差不超过 6。字重比墨迹总量（每个像素偏离底色的程度除以文字颜色偏离底色的程度，再求和），相对误差不超过 15%；试点时用 400 和 500 实测，要能分得出差一档。不做逐像素比较，两边的字形光栅化不同 |

CI 在三个平台上比较时只用随仓库的字体。等宽和中日韩文字依赖系统字体，不和网页截图比，另写测试检查没有截断、没有缺字。

已知差异（如 superellipse 圆角）写进样例的 `differences`，包含原因、区域和放宽后的数值，尽量只放宽那一块（如四个角）；没有原因的放宽不允许。`docs/components.md` 写同样的原因，由测试检查没有漏写。

动效不靠截图判定：弹簧参数由 §5.3 从源文件比对；关键组件另取动效中间几个时间点的位置，与网页的解析解比较。

无障碍属性用 `i-slint-backend-testing` 的 `ElementHandle` 读取并断言（只是测试依赖，已验证能和现有的离屏平台一起用；样例要用 `with_debug_info(true)` 编译，否则查不到子元素）。

试点校准的结果：阈值不用改。全部 46 组（样例 × 状态 × 明暗，含文字样例）里只有一处超标，就是滑块暗色焦点环间隙的白边，已登记为差异。网页字体 400 → 500 → 600 每档墨迹多 15.1% 和 17.8%，15% 的上限能分开。故意改错五处（图标小 2 px、边框细 1 px、一个圆角 8 → 2 px、停止点大 1 px、字号小 1 px）都能报出来。

### 5.3 防止数值漂移

网页侧脚本同时从 `m3e-motion.ts`、`tokens.css`、`theme.css`、`spec.ts` 抽出弹簧、圆角、固定色，写成 `compare/reference/tokens.json`。Rust 测试断言 `.slint` 里的值与它一致。

### 5.4 什么时候跑

- `cargo test`（三个平台的 CI）：Slint 渲染结果对照已提交的网页截图和数值。不需要浏览器。
- 本机 `pnpm compare`：重新生成网页截图，输出并排的 HTML 报告（网页、Slint、差异图）到 `target/tmp/compare/`。
- 升级 `rev` 时重新生成。生成的图片依赖浏览器和字体版本，CI 不要求逐字节可重现。
- 清单检查分两处：CI 没有网页源码，只检查 `ui/lib.slint`、`specimens.json` 和已提交的截图互相对得上；与网页 87 个模块的比对在本机 `pnpm compare` 里做。

## 6. 组件清单

网页基线的 `frontend/ui/src` 共 87 个模块（不含 `index.ts`、`styles.css`，`dnd-grid/` 算一个）。`compare` 的脚本检查清单与固定提交的模块一一对应，网页新增模块时会失败。

“限制”列：T = 需绕开旋转或缩放，B = 毛玻璃用不透明回退，M = 渐隐用渐变覆盖，P = 弹层裁剪在窗口内，S = 有 superellipse 圆角差异（几乎所有带圆角的组件都有，只在圆角 ≥ 16 px 时标出）。

| 模块 | 处理 | Slint 里的名字 | 批次 | 限制 | 说明 |
| --- | --- | --- | --- | --- | --- |
| `accordion` | 移植 | Accordion、AccordionItem | 4 | T | 箭头旋转改用 Path |
| `action-swap-text` | 移植 | ActionSwapText、ActionSwap | 2 | — | 换字时的模糊去掉，保留位移和淡入 |
| `activity-entry-button` | 移植 | ActivityEntryButton | 5 | T | 铃铛和沙漏用 Path 按角度重算 |
| `adaptive-dialog` | 移植 | AdaptiveDialog | 6c | P | 按窗口宽度选 Dialog 或 Drawer |
| `alert` | 移植 | Alert | 1 | S | — |
| `alert-dialog` | 移植 | AlertDialog | 6c | T、P、S | — |
| `animated-item` | 合并到 base | — | 0 | — | 进出场动画写成 `Motion` 的用法，不单独成组件 |
| `animated-tabs` | 移植 | AnimatedTabs | 4 | — | — |
| `app-bar` | 移植 | AppBar | 4 | T、B | 标题缩放改为动画字号 |
| `badge` | 移植 | Badge、BadgeDot | 1 | — | — |
| `bottom-navigation` | 移植 | BottomNavigation | 4 | B | — |
| `breadcrumb` | 移植 | Breadcrumb | 1 | T | — |
| `button` | 已有，改造 | Button、IconButton | 2 | B | 补齐 7 种变体、5 种尺寸、形状、选中、加载 |
| `button-group` | 移植 | ConnectedButtonGroup、StandardButtonGroup | 2 | — | — |
| `card` | 移植 | Card、CardHeader、CardContent、CardFooter | 1 | S | — |
| `checkbox` | 移植 | Checkbox | 3 | — | — |
| `chip` | 移植 | FilterChip、AssistChip、SuggestionChip、InputChip、ChipGroup | 2 | — | — |
| `circle` | 合并到 `progress` | — | 1 | — | 是环形进度的内部零件 |
| `code-block` | 移植 | CodeBlock、InlineCode | 2 | — | 先做无高亮的；高亮见 `shiki` |
| `collapsible` | 移植 | Collapsible | 4 | — | — |
| `color-scheme-swatch` | 移植 | ColorSchemeSwatch、ColorSchemeSwatchGroup | 5 | T | — |
| `combobox` | 移植 | Combobox | 6b | T、B、P、S | 过滤逻辑用 Slint 的字符串函数，不够时放 Rust |
| `context-menu` | 已有对应 | Rust `menu` | 6a | T、P、S | 独立窗口的菜单用现有级联菜单；窗口内的版本与 `dropdown-menu` 共用 |
| `copy-button` | 移植 | CopyButton | 2 | T | 剪贴板由使用方回调处理 |
| `date-time-field` | 移植 | DateTimeField | 7 | P、S | 日期运算放 Rust |
| `dialog` | 移植 | Dialog 及各部件、FormDialog 及各部件 | 6c | T、P、S | — |
| `dnd-grid` | 移植 | DndGrid | 7 | — | 布局算法移植到 Rust，用普通值测试 |
| `drawer` | 移植 | Drawer | 6c | S | — |
| `dropdown-menu` | 移植 | DropdownMenu、DropdownMenuPillTrigger | 6a | T、B、P、S | 子菜单在旁边展开，不换页 |
| `empty-state` | 移植 | EmptyState | 1 | — | — |
| `expressive-choice` | 移植 | ExpressiveChoice | 5 | T | — |
| `fab-menu` | 移植 | FabMenu | 6a | T、P | — |
| `field` | 移植 | Field、Label | 3 | — | — |
| `file-drop-zone` | 移植 | FileDropZone | 7 | — | 拖放事件由 D-8 转发；虚线边框用 Path；选文件由使用方回调 |
| `floating-boundary` | 合并到 `overlay-host` | Overlay（单例） | 6a | P | 弹层不越过的边界 |
| `floating-inset` | 移植 | FloatingInset（单例） | 6c | — | 底部浮层互相让位的计算 |
| `floating-toolbar` | 移植 | FloatingToolbar | 2 | B、S | — |
| `glass-control-group` | 合并到 `glass-surface` | GlassControlGroup | 1 | B | — |
| `glass-surface` | 移植 | FloatingSurface | 1 | B | 只有不透明样式 |
| `hct-color-picker` | 移植 | HctColorPicker | 5 | T | HCT 换算用 `nyanpasu-color`；轨道渐变由 Rust 生成图片 |
| `highlight-text` | 移植 | HighlightText | 1 | — | Rust 分段和折行，命中的段画圆角底色 |
| `hover-card` | 移植 | HoverCard | 6a | T、B、P、S | — |
| `input` | 移植 | Input、PasswordInput、NumericInput、Textarea | 3 | T | 依赖 D-8 |
| `input-select` | 移植 | InputSelect | 6b | T、P、S | — |
| `item-group` | 移植 | ItemGroup、Item、ItemSwitch 等 | 1 | S | 开关行依赖 `switch` |
| `json-schema-form` | 移植（D-10） | JsonSchemaForm | 7 | — | — |
| `kbd` | 移植 | Kbd | 1 | — | — |
| `launcher-menu` | 移植 | LauncherMenu 及各部件 | 6a | S | — |
| `lazy-image` | 移植（D-11） | LazyImage | 7 | — | — |
| `loading-indicator` | 移植 | LoadingIndicator | 5 | T | 用 Path 变形 |
| `m3e-motion` | 已有，补齐 | Motion | 0 | T | 弹出动效见 D-6 |
| `material-shape` | 移植 | MaterialShape | 1 | T | 96 点多边形在 Rust 里按花瓣数、深度、角度计算 |
| `menu-surface` | 移植 | MenuSurface | 6a | T、B、S | — |
| `menubar` | 移植 | Menubar | 6a | T、P、S | — |
| `modal` | 移植 | Modal | 6c | T、P | 窗口顶层的覆盖层，焦点圈定、Esc |
| `navigation-list` | 移植 | NavigationList 及各部件 | 4 | T | — |
| `navigation-sidebar` | 移植 | NavigationSidebar | 4 | — | — |
| `notice-card` | 移植 | NoticeCard | 2 | B、S | — |
| `notice-stack` | 合并到 `notice-card` | NoticeStack | 2 | — | — |
| `number-stepper` | 移植 | NumberStepper | 3 | — | — |
| `popover` | 移植 | Popover | 6a | T、B、P、S | — |
| `progress` | 已有，改造 | LinearProgress、CircularProgress | 1 | T | 补波浪形、尺寸和环形；数值保持 0 到 1 |
| `radio-group` | 移植 | RadioGroup、RadioCard | 3 | T | — |
| `ripple` | 已有，补齐 | Ripple | 0 | — | 增加四角半径等参数，见 §3.2 |
| `ripple-shader` | 已有 | `src/ripple.rs` | 0 | — | 已在 CPU 上重写 |
| `scroll-area` | 移植 | ScrollArea | 4 | M | `AppContentScrollArea` 与它只差在父级里怎么撑开，合并成一个；边缘渐隐用背后的颜色盖住 |
| `search-field` | 移植 | SearchField | 3 | B | — |
| `segmented-button` | 已有，改造 | SegmentedButton | 2 | T | 现有 `Segmented` 保留给菜单 |
| `select` | 移植 | Select | 6b | T、B、P、S | — |
| `separator` | 移植 | Separator | 1 | — | — |
| `shape-toggle` | 移植 | ShapeToggle | 5 | T | — |
| `shared-tooltip` | 合并到 `tooltip` | SharedTooltip | 6a | P | 多个触发处共用一个气泡 |
| `shiki` | 移植（Q-1） | Rust `highlight` | 7 | — | 不会自动作用到 `code-block`；颜色用 `Tokens` 里的代码高亮色 |
| `sidebar` | 移植 | Sidebar | 4 | — | 随窗口宽度变化的分栏侧栏：窄于 600 隐藏，窄于 900 时按比例取宽 |
| `skeleton` | 移植 | Skeleton | 1 | — | — |
| `slider` | 移植 | Slider | 0 | — | — |
| `slider-sidebar` | 移植 | SliderSidebar | 4 | — | — |
| `snackbar` | 不移植（D-12） | — | — | — | `toast` 的别名 |
| `sparkline` | 移植 | Sparkline | 5 | T | 曲线计算放 Rust |
| `split-button` | 移植 | SplitButton | 6a | T、P | — |
| `status-shape` | 移植（D-4） | StatusShape | 5 | T | — |
| `storage-bar` | 移植 | StorageBar | 1 | — | — |
| `switch` | 移植 | Switch、SwitchItem | 0 | T | 加载中的状态等批次 1 有了 `progress` 再加 |
| `text-marquee` | 移植 | TextMarquee | 1 | M | — |
| `theme-mockup` | 移植 | ThemeMockup | 5 | — | — |
| `toast` | 已有，补齐 | Rust `toast`、ToastPill | 6c | T、S | 现有的是桌面 toast；补窗口内的一份和排队规则 |
| `tooltip` | 移植 | Tooltip | 6a | T、P | — |

### 6.1 只有原生窗口有的组件

`segmented`（菜单和报告窗口用的小号分段）、`toggle-tile`（菜单顶部的开关块）、`step-mark`（步骤圆点）、`status-icon`（现在的 `StatusShape`）没有网页模块对应，保留，也有自己的 feature 和测试，归组见 §4.1。它们没有网页截图可比，用固定的参考图防止无意的变化。

### 6.2 feature 依赖

从网页源码的 `import` 得出，已合并的模块换成所属 feature。另外，§3.6 前两种弹层都依赖 `overlay-host`（网页没有对应模块，表里不重复列）。表里没有的 feature 不依赖别的组件。

| feature | 依赖 |
| ------- | ---- |
| `accordion` | `collapsible` |
| `activity-entry-button` | `badge`、`button` |
| `adaptive-dialog` | `button`、`dialog`、`drawer` |
| `alert-dialog` | `button`、`modal` |
| `app-bar` | `button` |
| `button` | `glass-surface`、`progress` |
| `button-group` | `button` |
| `code-block` | `copy-button` |
| `combobox` | `glass-surface`、`menu-surface`、`popover`、`select` |
| `context-menu` | `dropdown-menu`、`menu-surface` |
| `copy-button` | `button` |
| `date-time-field` | `button` |
| `dialog` | `button`、`modal` |
| `dropdown-menu` | `menu-surface` |
| `expressive-choice` | `button`、`material-shape` |
| `fab-menu` | `button` |
| `floating-toolbar` | `glass-surface` |
| `hct-color-picker` | `input` |
| `hover-card` | `glass-surface` |
| `input` | `field` |
| `input-select` | `field`、`input`、`launcher-menu`、`menu-surface` |
| `item-group` | `switch` |
| `json-schema-form` | `button`、`checkbox`、`input`、`select`、`switch` |
| `menu-surface` | `glass-surface` |
| `menubar` | `menu-surface` |
| `modal` | `button` |
| `navigation-list` | `button`、`material-shape`、`text-marquee` |
| `navigation-sidebar` | `slider-sidebar` |
| `notice-card` | `badge`、`button`、`glass-surface` |
| `number-stepper` | `button` |
| `popover` | `glass-surface` |
| `search-field` | `glass-surface` |
| `select` | `glass-surface`、`launcher-menu`、`menu-surface` |
| `shape-toggle` | `button`、`material-shape` |
| `sidebar` | `scroll-area` |
| `slider-sidebar` | `button` |
| `split-button` | `menu-surface` |
| `status-shape` | `material-shape` |
| `switch` | `progress` |
| `toast-pill` | `floating-inset` |

窗口内 toast 的 feature 叫 `toast-pill`，因为 `toast` 已经是桌面 toast 窗口。

不移植为组件的只有 `snackbar`。其余全部移植或合并。

## 7. 批次与 PR

按依赖排序，每批一个或几个 PR，用 `gh stack link` 串联，merge commit 合并。

| 批次 | 内容 |
| ---- | ---- |
| 0 基础与试点 | feature 机制、全部颜色、`Shape`、`Icons`、`FocusRing`、弹簧、`Ripple` 参数、500 字重；对比工具；文档骨架；`switch`、`slider` |
| 1 表面与展示 | `progress`、`glass-surface`、`glass-control-group`、`material-shape`、`card`、`badge`、`separator`、`kbd`、`skeleton`、`empty-state`、`alert`、`breadcrumb`、`highlight-text`、`storage-bar`、`text-marquee`、`item-group` |
| 2 动作（含全部破坏性改名） | `button`、`button-group`、`segmented-button`、`chip`、`copy-button`、`action-swap-text`、`floating-toolbar`、`notice-card`、`notice-stack`、`code-block` |
| 3 输入 | D-8；`field`、`input`、`search-field`、`number-stepper`、`checkbox`、`radio-group` |
| 4 导航与布局 | `scroll-area`、`sidebar`、`navigation-list`、`navigation-sidebar`、`slider-sidebar`、`animated-tabs`、`app-bar`、`bottom-navigation`、`accordion`、`collapsible` |
| 5 表现力组件 | `status-shape`、`shape-toggle`、`expressive-choice`、`loading-indicator`、`sparkline`、`activity-entry-button`、`color-scheme-swatch`、`hct-color-picker`、`theme-mockup` |
| 6a 气泡与菜单 | `OverlayHost`（含 `floating-boundary`）；`menu-surface`、`launcher-menu`、`popover`、`tooltip`、`shared-tooltip`、`hover-card`、`dropdown-menu`、`context-menu`、`menubar`、`split-button`、`fab-menu` |
| 6b 选择器 | `select`、`combobox`、`input-select` |
| 6c 对话框与窗口内浮层 | `modal`、`dialog`、`alert-dialog`、`drawer`、`adaptive-dialog`、`floating-inset`、`toast` |
| 7 复杂组件 | `date-time-field`、`dnd-grid`、`file-drop-zone`、`lazy-image`、`shiki`、`json-schema-form` |

顺序由脚本对照网页源码的 `import` 检查过：每个组件用到的组件都在同一批或更早的批次。唯一的例外是 `switch` 的加载状态，批次 1 补上。

每个组件的完成标准：

- §5.2 全部通过，或差异有原因。
- 键盘操作、焦点环、`accessible-*` 齐全；1×、1.5×、2× 缩放和中日韩文字有渲染测试。
- 出现在 `crates/nyanpasu-gallery`（桌面与网页 gallery 的对应页面）、`crates/nyanpasu-material/ui/gallery.slint` 和 `docs/components.md`（用法、feature、网页对应、差异）。后续对组件的新增或变更（含变体、状态、图标与颜色角色）都必须同步更新上述 gallery，并由 `cargo test -p nyanpasu-gallery` 校验覆盖。
- 有对应 feature，能单独编译。`tests/library.rs` 按每个 feature 的依赖闭包组装一份库，以使用方的身份逐个编译组件，所有平台都跑，几秒钟完成。会影响 Rust 代码的组合（什么都不开、`menu`、`toast`、`inter`、默认、全开）另由 CI 编译。

每个 PR 提交前本地跑 `cargo fmt --check`、`clippy -D warnings`（全开，以及该批新增的单独组合）和 `cargo test`。

## 8. 文档

| 文件 | 内容 | 源头 |
| ---- | ---- | ---- |
| `crates/nyanpasu-material/README.md` | 安装、features、三种配置的数据 | 本仓库 |
| `crates/nyanpasu-material/docs/components.md` | 每个组件的用法、feature、网页对应模块、差异 | 本仓库；差异与样例清单一致，由测试检查 |
| `crates/nyanpasu-material/docs/design.md` | 原生窗口的设计规范 | 见下 |

设计语言的源头仍是 clash-nyanpasu 的 `design-language.md`。`design.md` 只写原生窗口的差别和怎么用本库做到，不复述网页规则；每节链接到源文档的固定提交。引用到的每一节在 `compare/reference.json` 里记录内容的哈希，升级固定提交时哪一节变了，`pnpm compare` 会报出来，提醒同步。

阴影规则写成一条：独立的透明窗口没有阴影，普通窗口里的对话框、浮动按钮和弹层可以有。

会随时间改变的数值（圆角、弹簧、固定色）不抄进文档，只存在于 `.slint` 和 §5.3 的检查里。

| 源文档章节 | 处理 |
| ---------- | ---- |
| Color pairing, states, and borders；10-step shape scale | 引用，列出 `Theme.colors`、`Shape` 的对应名字 |
| Standardized A17 tonal surface ladder | 改写：只保留原生窗口有的几级 |
| Dialog and modal actions | 引用，加上原生窗口的内边距和按钮顺序 |
| Floating actions and FAB hierarchy；Floating layer stacking | 引用层级；`z-index` 与 CSS 变量改写为 Slint 的声明顺序和属性 |
| Context menus | 引用：网页的子菜单也是在旁边展开。加上原生窗口的要求：每级是独立窗口，悬停打开，方向键可用，父级保持可见，不换页、不加返回按钮 |
| Scrollable regions | 引用；渐隐改写为 `ScrollArea` 的做法 |
| Popup reveal motion；Gesture- and scroll-driven motion | 改写：D-6；“跟随输入进度”的原则保留 |
| Transient feedback（Toast）、Toast copy | 引用；加上桌面 toast 与窗口内 toast 的区别 |
| Adaptive width tiers | 引用断点 |
| Dashboard widgets；Data overview grids 里的 `Sparkline` 铺满背景 | 引用；小组件不出现滚动条；悬浮窗沿用其中的颜色和图表规则 |
| Android 17 frosted translucency | 改写：原生窗口只用不透明回退 |
| 字体表（`spec.ts` 的 15 级）与中日韩回退 | 引用，写明 `configure_fonts()` 怎么做 |
| Native windows | 以本仓库为准；源文档那一节以后改成指向这里的链接（在 clash-nyanpasu 另开 PR） |
| Permitted non-dynamic color exceptions；Must not | 引用，去掉 Tailwind 类名 |
| `typescript.md`：Build UI from project components | 改写：文本框默认用 `outlined`；菜单项文字左对齐，托盘菜单右侧的延迟值是例外 |
| `typescript.md`：Choose the control for a setting value；Compose modals；Keep floating overlays clear | 前两节改写为 Slint 写法，第三节只保留“弹层不越过标题栏”的规则 |
| Package ownership、color engine、Unsaved-change actions、Activity Center、路由与 i18n 等 | 不收：只和应用或前端工程有关 |

## 9. 没有验证的部分

- 所有窗口都只在离屏渲染下看过，没有在真实显示器上看过；焦点、IME、拖放、动画手感和 macOS / Windows 的行为都没有实测。
- Linux 用 FemtoVG 渲染，离屏测试用软件渲染器，两者的抗锯齿和阴影可能不同。
- winit 后端没开 `accessibility`（原因见 clash-nyanpasu 的规范 §3.2），`accessible-*` 只能用测试检查属性，没有用读屏软件试过。

## 10. 需要用户决定

只有一项，先按默认做，不影响批次 0 到 6：

| 编号 | 问题 | 默认 |
| ---- | ---- | ---- |
| Q-1 | 网页的 `shiki` 支持 18 种语言，移植要引入 Rust 的 `syntect` 和语法数据，会增加体积；上色的细节也会和网页不同 | 做成单独的 feature，只带 json、yaml、bash、markdown、toml、javascript |

## 11. 评审记录

r1（提交 `5d1877f`）由 Gemini 4 Neon 和 Gemini 4 Carbon 分别评审，共 22 条，其中 14 条阻塞，两份大部分重合。

采纳：

- `build.rs` 的重跑条件、目录层级、零窗口、Windows 路径（§4.3）；跨 feature 的耦合和 dev-dependency（§4.1）。
- 固定色分明暗两套，并入 `Tokens`；补 `tc` 和代码高亮色（§3.1）。
- `HighlightText`、`FileDropZone`、`HctColorPicker` 的做法（§2.5、§6）；减少动效的描述改正（§2.5、D-9）。
- 悬停颜色、焦点环、涟漪参数（§3.2）；复合组件的两种写法（§3.4）；禁用态（D-7）；弹层（§3.6）。
- 批次顺序，批次 6 拆成三批（§7）；`Progress`、`Icon`、`IconButton` 的迁移（§4.6）；500 字重（§3.2）。
- 对比标准的分母、小图形、阴影、文字宽度、跨平台字体（§5.2）；分组和子组件名（§4.1、§6）；文档映射（§8）。
- 原来的 Q-2、Q-3、Q-4 改为决定 D-10 到 D-12。

没有照办的（r2 时）：

| 建议 | 处理 | 理由 |
| ---- | ---- | ---- |
| 两份都建议没启用的枚举和结构体用 `component` 占位 | 改为始终导出 | 实测报错是 `'ButtonKind' is not a valid type`，不含提示文字 |
| Carbon：所有悬停用亮度时直接把 RGB 乘系数 | 用 `mix` 和 `brighter` | 实测结果与 CSS 相同，写法更短 |
| Neon：`IconName` 与 `StatusShape` 分批过渡 | 所有破坏性改名集中到批次 2 | 下游只改一次 |

### 复审

r2（提交 `04f8db3`）再由两个模型复审。它们确认 r1 的阻塞问题已解决、上面没照办的理由成立、§6.2 的依赖和 §7 的顺序与网页源码一致。新发现的问题：

| 问题 | 处理 |
| ---- | ---- |
| Neon：三个组件与 Slint 内置元素同名，占位会失效 | 属实，已实测。不导出（§4.3） |
| Neon：`PopupWindow` 抢焦点、截走指针，不能用于提示类弹层 | 属实。增加 `OverlayHost`（§3.6） |
| Neon：`Progress` 改名时机、样例放在哪个 crate、`syntax-` 前缀、减少动效时的按下反馈、抗锯齿遮罩 | 已改（§4.6、§5.1、§3.1、D-9、§5.2） |
| Carbon：普通窗口的底色在亮色是 `surface-container-low` | 属实，撤回我在 r2 的反对。增加 `canvas`（§3.1、D-7） |
| Carbon：对比标准会漏掉文字颜色和字重，也会把文字、阴影误当成外形 | 重写判定表（§5.2） |
| Carbon：`Button` 默认变体不同，下游四个主按钮会悄悄变样 | 默认保持 `flat`（D-14） |
| Carbon：子菜单、`menubar` 也受 `PopupWindow` 限制 | §3.6 |
| Carbon：焦点环白边、拖放坐标与 Wayland、关掉 `inter` 后的中日韩回退 | 已写明（§3.1、D-8、§4.1） |

r3（提交 `f68adaf`）的确认：Neon 认为可以开工，另有 6 条建议，已并入 §3.6、§4.3、§5.2、§6.2，其中 `PopupWindow` 样例的坐标要另加窗口内偏移，到批次 6 处理。Carbon 指出对比规则还有两处不够精确（稀疏组件会漏报、画布底色没有规定），按它给的办法改了 §5.1 和 §5.2，这两处随批次 0 的对比工具实测校准。
