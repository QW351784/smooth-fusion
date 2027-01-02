# Smooth Fusion（Smooth × WinRust 合体版）

把 **Smooth 的玻璃壳** 和 **WinRust 的工具箱** 编进同一个 `smooth-fusion.exe`：颜值归 Smooth，干活的功能来自 WinRust，只装一个程序。

## 包含什么

- **Smooth 0.7.2**（GPL-3.0，上游 https://github.com/fursonek/smooth ）：玻璃岛悬浮栏、开始菜单、Alt+Tab、快速设置；已并入上游 0.7.2 的 160+ 项修复。
- **WinRust 0.9.1 工具**（MIT OR Apache-2.0，上游 https://github.com/HuhDept/WinRust ，构建时固定在该 tag）：
  - `rust-explorer` — 文件管理器（独立窗口）
  - `rtaskmgr-win32` — 任务管理器
  - `wiztree` — 磁盘占用分析
  - `photoview` — 图片查看器
  - `rust-settings` — 设置

## 不包含什么（故意不装）

- 不装 WinRust 的 `topbar`（任务栏）和 `rust-explorer --desktop` 外壳接管，不与 Smooth 抢任务栏；
- 不装 WinRust 安装器的任何注册表/IFEO/服务改写，不改右键菜单、不改文件关联、不关 Windows Search；
- 所以 **原生鼠标手势、原生右键菜单都保持 Windows 原样**；
- 程序内的更新检查已指回本仓库，不会把合体版悄悄更新成上游原版（版本号保持 `0.7.1`，所以暂时不会提示更新）。

## 怎么用

1. 下载 Releases 里的 `smooth-fusion.exe`（单文件，未签名，SmartScreen 会拦，来源只认本仓库 Releases）。
2. 运行 `smooth-fusion.exe --try` 先贴着原任务栏试用；满意后 `smooth-fusion.exe --install`。
3. `--install` 会把 5 个 WinRust 工具释放到 `%LOCALAPPDATA%\Programs\Smooth\tools\`，
   并在开始菜单 `Smooth 工具` 文件夹里放快捷方式 —— Smooth 自己的开始菜单会像普通应用一样列出来。
4. `smooth-fusion.exe --uninstall` 会把 Smooth、工具 exe 和这些快捷方式一起清掉。

## 怎么构建

`.github/workflows/fusion.yml`：windows-latest 上先检出 `HuhDept/WinRust@v0.9.1` 编译 5 个工具，
填进 `crates/shell/assets/tools/`，再编译 `smooth-shell`（release + fat LTO），
产物即 `smooth-fusion.exe`（工具已内嵌，安装时释放）。
工作流还会在真实的 windows-latest 上跑一遍 `--install` 冒烟测试：确认 5 个工具 exe 被释放到 `%LOCALAPPDATA%\Programs\Smooth\tools\`、开始菜单 `Smooth 工具` 里生成 5 个 `.lnk`。

## 许可证

- Smooth：GPL-3.0-only（见 `LICENSE`），本仓库的修改同样以 GPL-3.0 发布。
- WinRust 工具：MIT OR Apache-2.0（见 `third_party/`），通过 `include_bytes!` 内嵌并在安装时原样释放。
