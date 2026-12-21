# GlassNote

用 Rust 编写的 Windows 文本阅读器与代码编辑器。可以把笔记和代码并排打开，也可以在左右两栏查看同一文件的不同段落。

![GlassNote 深色玻璃界面，左栏是环湖步道笔记，右栏是计算步行时间的 Rust 代码](assets/glassnote.webp)

*深色模式下的分栏阅读。展示图使用 GlassNote 实际界面与 [rf-glass](https://github.com/gelenmedya/rustyfiles/tree/ef1bb6a6e28c8a36db47745cf823df3bd2cbafc5/crates/rf-glass) 离屏渲染的湖景合成。*

## 主要功能

- **玻璃外观**　调节磨砂、折射、饱和度、染色强度、色调和界面遮罩。支持浅色、深色或跟随系统，界面与代码可分别设置字体和字号。
- **标签与分栏**　拖动标签排序，拖出窗口即可独立打开。左右两栏可分别滚动，重启时可恢复已保存文件的布局。
- **阅读与编辑**　支持 Rust、Python、Markdown、JSON 等格式的语法高亮，以及代码折叠、自动换行、正则查找替换和清除空行。
- **编码与文件**　支持 UTF-8、GBK、Big5 等编码的读取与转换。文件被其他程序修改时，可选择重新载入或保留当前编辑。

## 快速开始

在 Windows x64 上解压便携包，运行 `GlassNote.exe`。如果系统缺少 WebView2，请先安装 [Microsoft WebView2 运行时](https://developer.microsoft.com/microsoft-edge/webview2/)。

把文件拖进窗口，按 `Ctrl + \` 切换分栏，按 `Alt + Z` 切换自动换行。想让背景更清晰，按 `Ctrl + ,` 打开「主题与玻璃」，调低「界面遮罩」。如果背景影响阅读，可以调高遮罩或关闭玻璃。

> GlassNote 支持最大 32 MiB 的纯文本和源代码文件。玻璃效果会在本机捕获窗口后方的画面，屏幕共享时若看不到窗口，请关闭玻璃。

## 从源码构建

安装 Rust 稳定版（MSVC）、Visual Studio C++ 构建工具和 Windows SDK。在项目根目录运行以下命令。

```powershell
cargo build --release --locked
.\target\release\GlassNote.exe
```

仓库已包含打包好的编辑器。修改前端源码后，先运行 `npm.cmd ci` 和 `npm.cmd run build`，再重新编译。

[使用指南与快捷键](GUIDE.md) · [第三方软件声明](THIRD-PARTY-NOTICES.txt)
