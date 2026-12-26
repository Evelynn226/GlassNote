# GlassNote 0.4.0 使用指南

Windows x64 文本文档阅读器与代码编辑器。运行 GlassNote-0.4.0-Setup-x64.exe 可选择安装目录，也可解压便携版并运行 GlassNote.exe。需要 Microsoft Edge WebView2 Evergreen 运行时，通常随 Windows 11 安装。首次运行时应用会在本地创建配置目录。程序内置编辑器与图标，无需在线加载 UI。

## 0.4.0 更新

- 窗口在界面和首帧玻璃准备期间保持隐藏，关闭时先隐藏再释放渲染资源。主菜单、文档右键菜单与设置面板使用独立的玻璃区域。玻璃状态移到「设置 → 主题与玻璃」。
- 软件和代码字号都默认 12，分别可选 10–15、8–18。升级时，旧的默认组合 14 / 16 自动调整为 12 / 12，其他组合保留在新范围内。「设置 → 字体与排版」支持 1.2–2.4 倍行间距和 0–4 px 字间距。Ctrl+0 重置代码字号。
- 「帮助 → 关于 GlassNote」提供主页、检查更新和自动检查开关。默认在程序启动后向 GitHub 查询最新稳定版，只发送版本查询请求，不上传文档和路径。发现更新时可前往发布页下载，程序不会自动安装。
- 安装程序默认使用 %LOCALAPPDATA%\Programs\GlassNote，也可选择其他可写目录。退出旧版后再安装。若切换了程序路径，请重新注册需要的右键菜单及文档类型。卸载保留用户配置和最近记录。

## 0.3.0 更新

- 按住标签左右拖动，根据插入线调整顺序。拖至窗口外松手，或右键选择「移至新窗口」。最大化时也可向下拖到编辑区，看到「在新窗口打开」后松手。按 Esc 取消拖动。
- 标签转移时携带当前文本、编码、未保存状态、撤销记录、选区和折叠状态。新窗口成功接收后原标签才会移除。各窗口可单独关闭，关闭最后一个窗口时退出。普通启动和资源管理器打开仍交给现有窗口。
- 点击标签栏右侧的分栏图标，或按 Ctrl+\ 切换左右分栏。每栏标题可选文档。点击某栏后再选新标签会更新该栏。两栏可分别滚动，点击左右箭头交换位置。拖动分隔条调节宽度，双击恢复等宽。栏内的 × 只收起该栏，标签保留。
- 仅有一个文档时，分栏会显示同一文档的同步只读副本。多个文档时可通过「视图 → 同一文档对照阅读」启用。左侧编辑，右侧内容同步，两侧独立滚动。
- 开启启动恢复时，正常退出后恢复最后关闭的窗口中已保存文件的标签顺序、分栏和宽度。先关闭的其他窗口不会在启动时重新弹出。未保存的草稿仍需在退出前保存。
- 深色模式的标题栏、标签栏与编辑区使用相同的炭灰底色，保留 rf-glass 玻璃调节。
- 「设置 → 启动与系统 → 一键注册全部 65 种扩展名并打开默认应用」会把 GlassNote 添加到当前用户的 Windows 默认应用候选列表，随后打开系统设置。由你在 Windows 中确认默认打开方式。若系统没有批量设置选项，请分别选择扩展名。对于 .bat、.cmd、.ps1 等脚本，选择文本编辑器可能改变双击执行行为。仅注册不会替换当前关联。

## 0.2.0 更新

- 记住上次的窗口宽高、位置和最大化状态。按逻辑像素适配屏幕缩放，显示器断开时回到主屏，空间不足时按比例缩小。关闭会话恢复不影响窗口记忆。
- 开启自动换行后，右侧的 ↵ 标记表示该行还有后续内容。标记不会被复制或保存。「视图」可以单独切换行号、折叠栏和换行符。
- TOML、INI 支持分节与连续注释折叠。Rust、JSON、Python 等按语法结构折叠。点击左侧减号收起，点击加号或省略号展开。普通文本没有语法折叠块。
- 36 种格式图标内置于 EXE。标签页和最近记录自动使用新图标。图标类型不代表新增文件解析能力，例如 RTF 仍按源码显示。
- 如需在资源管理器中使用，打开「设置 → 启动与系统 → 注册文档类型与图标」，然后在「Windows 设置 → 应用 → 默认应用」中选择 GlassNote，指定需要的扩展名。仅注册当前用户的候选项，原默认应用保持不变。取消注册前请先为相应文件类型更换默认应用。独立图标包提供 ICO、512 像素 PNG、SVG 和预览图。

## 使用

- 支持多选、拖放、命令行和资源管理器右键打开。再次启动时将路径转交给当前用户已有窗口。双击顶部空白处可最大化，滚轮可横向浏览标签。中键关闭标签，右键可另存、复制路径或关闭其他标签。
- 按 Ctrl+, 或点右上角设置。支持浅色、深色、跟随系统。软件字体和代码字体可以分别选择，支持独立字号。行号、折叠、缩进宽度和自动换行可调。
- 默认启用最近记录与重启恢复。两者独立控制。最近列表最多保留 40 条。恢复记录包含本地文件路径、语法模式、读取编码、位置与活动文件。退出时对未保存的修改逐个询问。不会把未命名草稿或编辑内容写到会话文件中，异常退出可能丢失未保存的修改。配置文件位于 %LOCALAPPDATA%\GlassNote\session.json。
- 在设置的「启动与系统」中切换「用GlassNote打开」。仅写入当前用户 HKCU\Software\Classes\*\shell\GlassNote。Windows 11 通常在「显示更多选项」中显示。移动程序后请重新注册，删除程序前请先取消注册。也可以运行 GlassNote.exe --register 或 GlassNote.exe --unregister。
- 文件大小上限为 32 MiB。面向纯文本与源代码，不解析 Word、PDF、压缩包或二进制文档。单行极长的文本可能影响性能。编辑器列号与字符统计基于 UTF-16 代码单元。

## 读取、转换与保存

点击底栏的语言、编码或换行符即可更改格式。自动识别文件后缀，支持 Rust、Python、JavaScript、TypeScript、C/C++、C#、Java、Go、Kotlin、HTML、CSS、JSON、Markdown、SQL、XML、PHP、YAML、TOML、INI、Shell、PowerShell、Ruby、Lua、Swift 和纯文本。

- 「文件 → 指定编码打开」或「格式 → 以其他编码重新读取」会重新读取原始字节。无 BOM 的旧编码只能推测，短文本尤其容易误判。乱码时先重新读取，确认正确后再保存。
- 「格式 → 文本编码」指定写出编码，按 Ctrl+S 生效。支持 UTF-8 和 UTF-16 大小端的有无 BOM 版本，以及 GB18030、GBK、Big5、Shift_JIS、EUC-JP、EUC-KR、Windows-1252/1251/1250、ISO-8859-2 和 KOI8-R。无法无损表示字符时会拒绝保存。
- 支持 CRLF、LF、CR。混合换行会在保存前要求确认统一格式。使用同目录临时文件写入再替换，符号链接需打开真实目标。替换文件可能改变文件标识、硬链接关系或额外文件属性。
- 每约 480 毫秒检查所有已打开文件的大小与修改时间。外部修改时可重新载入或保留编辑。删除、移走时可另存。相同时间和大小的改写可能不会实时提示，原位置保存前还会比对文件内容摘要。

## 快捷键

| 操作 | 快捷键 |
|---|---|
| 新建、打开、保存 | Ctrl+N、Ctrl+O、Ctrl+S |
| 另存为、全部保存 | Ctrl+Shift+S、Ctrl+Alt+S |
| 切换标签、关闭标签 | Ctrl+Tab、Ctrl+W |
| 查找、替换、跳转 | Ctrl+F、Ctrl+H、Ctrl+G |
| 自动换行、从磁盘重新读取 | Alt+Z、F5 |
| 折叠或展开当前块 | Ctrl+Shift+F |
| 全部折叠、全部展开 | Ctrl+Alt+[、Ctrl+Alt+] |
| 调整代码字号、恢复字号 | Ctrl++、Ctrl+-、Ctrl+0 |

「编辑」菜单包含清除空行、行尾空白和删除重复行。以上操作作用于整篇文档，支持 Ctrl+Z 撤销。查找支持正则、区分大小写及全词匹配。只读模式用于防止编辑区误输入。

## 玻璃渲染

Rust 通过 Tao 管理窗口，调用 RustyFiles 的 [rf-glass 指定版本](https://github.com/gelenmedya/rustyfiles/tree/63fc05072b71a05a74ba8441cfd3857201500262/crates/rf-glass)。磨砂、折射、饱和度、染色强度直接调用 LookParams，界面色调和遮罩在透明 WebView2 层实现。编辑区使用内置 CodeMirror 6，工具图标使用 Lucide。

rf-glass 在本机捕获并渲染窗口后方的桌面。兼容模式可能使窗口在截图、录屏或屏幕共享中不可见，必要时请关闭玻璃。渲染失败时自动使用纯色背景。README 展示图将 WebView2 分栏界面与 rf-glass 离屏渲染的湖景合成。实际效果随窗口后方的内容及玻璃设置而变化。

## 从源码构建

需要 Windows x64、Rust 稳定版 MSVC 工具链、Visual Studio C++ 构建工具、Windows SDK。已在 Rust 1.100.1 上验证。已包含 ui/bundle.js，直接编译无需 Node。首次构建需联网获取 Cargo 依赖及固定的 rf-glass Git 提交。

```powershell
cargo build --release --locked
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
.\target\release\GlassNote.exe
```

更改 ui/app.js 或 ui/editor.js 时，先运行 npm.cmd ci 和 npm.cmd run build，随后重新编译。node tools/smoke.mjs 在独立测试目录启动本地发行版，使用 WebView2 调试端口 49364 测试，结果保存在 .work。正式运行不启用调试端口。tools/icon.py 用 resvg-py 和 Pillow 重建多尺寸 ICO。tools/notices.py 根据已安装的 npm 和 Cargo 依赖生成第三方声明。详见 THIRD-PARTY-NOTICES.txt。

运行 node tools/windows.mjs 测试多窗口拖出、左右分栏、重启恢复和未命名草稿转移，使用 WebView2 调试端口 49372。运行 node tools/features.mjs 检查窗口恢复、折叠、换行与图标，测试使用独立目录与 WebView2 调试端口 49368。图标已经预生成。重新绘制时，在 Windows 上安装 Pillow、resvg-py、fonttools 并运行 python tools/formats.py，再运行 npm.cmd run build 和 cargo build --release --locked。用 .\tools\check-icons.ps1 验证 ICO 文件与 EXE 资源。运行 python tools/package.py 生成并核对便携包、源码包和图标包。


运行 node tools/release.mjs 可检查 0.4.0 排版、菜单、玻璃开关、版本检查与偏好持久化，测试需要本机图形桌面，并会查询 GitHub。安装 Inno Setup 6.5 或更高版本后，运行 ISCC.exe installer\GlassNote.iss 生成安装程序。
