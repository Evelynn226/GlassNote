<p align="center">
  <img src="assets/note.png" width="84" alt="">
</p>
<h1 align="center">GlassNote</h1>
<p align="center">基于 Rust 和 <strong>GPUI</strong> 的 Windows 原生文本阅读器与代码编辑器，支持实时玻璃背景与双栏阅读。</p>
<p align="center">
  <a href="./README.en.md">English</a> ·
  <a href="https://github.com/Evelynn226/GlassNote/releases">下载</a> ·
  <a href="#玻璃效果">玻璃效果</a> ·
  <a href="#语言与编码">语言与编码</a> ·
  <a href="#快捷键">快捷键</a> ·
  <a href="#从源码构建">从源码构建</a>
</p>

> **GlassNote 1.0.0 全面迁移到 [GPUI](https://github.com/gelenmedya/rf-gpui)**。窗口、菜单和代码编辑区均由 GPUI 原生绘制，无需 WebView2。
>
> 1.0.0 实机截图　[菜单](assets/native-menu.webp) · [设置](assets/native-settings.webp) · [链接预览](assets/link-preview.webp)

![GlassNote 深色模式，左栏是环湖步道的 Markdown 笔记，右栏是估算步行时间的 Rust 代码](assets/glassnote.webp)

一边看路线笔记，一边写几行代码估算每段步道的用时。把两个文件拖进 GlassNote，按 **Ctrl + 反斜杠** 即可并排阅读。只有一个文件时，右栏会显示同步的只读副本。你可以把开头的定义留在右边，在左边继续往下写。
> 喜欢Glass项目的朋友，恳请帮忙右上角点个Star，感谢🙏

## 玻璃效果

按 **Ctrl + ,** 打开「主题与玻璃」。[RustyFiles 的 rf-glass](https://github.com/gelenmedya/rustyfiles/tree/63fc05072b71a05a74ba8441cfd3857201500262/crates/rf-glass) 在本机渲染窗口后方的画面，文字单独绘制。拖动窗口时，桌面的颜色会随之变化。菜单和设置面板的磨砂背景则来自当前窗口内的内容。默认开启「最大化时关闭边缘折射」，还原窗口后恢复原来的折射度。

| 想要的效果 | 调整方法 |
| --- | --- |
| 看清背景的色彩 | 调低界面遮罩，适当提高饱和度 |
| 阅读密集的代码 | 提高磨砂度和界面遮罩，减少背景细节 |
| 突出边缘折射 | 适当提高折射度，使用非最大化窗口 |
| 尝试主图的配色 | 深色模式，磨砂 72、折射 75、饱和度 32、染色强度 55、色调 183、界面遮罩 18 |

<p align="center">
  <a href="assets/menu.webp"><img src="assets/menu.webp" width="49%" alt="深色模式下的文件菜单"></a>
  <a href="assets/appearance.webp"><img src="assets/appearance.webp" width="49%" alt="浅色模式下的主题与玻璃设置"></a>
</p>

主图和上方两张展示图由 0.4.0 的实际界面与 rf-glass 离屏渲染的湖景合成。点击图片可查看 3840 × 2304 原图。

> 部分系统的兼容模式会让窗口在截图、录屏或屏幕共享中不可见。需要分享时可暂时关闭玻璃。捕获不可用时，应用会回退到纯色背景。

## 阅读与编辑

- **整理标签**　左右拖动调整顺序，拖到窗口外独立打开。分栏时拖动中线调宽度，双击恢复等宽。
- **预览链接**　悬停在 Markdown 链接或文本中的 HTTP、HTTPS 地址上可预览目标，单击用默认浏览器打开。默认会向符合条件的网站请求标题和摘要，可在「设置 → 启动与系统」关闭联网预览。
- **调整排版**　软件与代码字体分别设置，默认软件字号 12、代码字号 13、行间距 1.6 倍。软件字号 10–15，代码字号 8–18，行间距 1.2–2.4 倍，字间距 0–4 px。
- **处理长文本**　自动换行处的 ↵ 只用于显示。支持代码折叠、正则查找替换、删除重复行和清除空行。
- **跟踪外部修改**　磁盘上的文件发生变化时，可重新载入或保留当前编辑。保存前会再次检查冲突。
- **恢复工作进度**　可记住窗口大小、已保存文件的标签顺序和分栏比例。未保存的草稿不会写入会话文件，退出前请保存。

## 语言与编码

支持纯文本及 24 种语法模式，单个文件上限为 **32 MiB**。Markdown 显示源文本。

| 类别 | 支持内容 |
| --- | --- |
| 编程语言 | Rust、Python、C/C++、C#、Java、Go、Kotlin、Swift、PHP、Ruby、Lua |
| Web 与脚本 | HTML、CSS、JavaScript、TypeScript、Shell、PowerShell |
| 文档与数据 | Markdown、JSON、XML、SQL、YAML、TOML、INI |
| 文本编码 | UTF-8、UTF-16 LE/BE（均含有无 BOM 的选项）、GB18030、GBK、Big5、Shift_JIS、EUC-JP、EUC-KR、Windows-1250/1251/1252、ISO-8859-2、KOI8-R |

遇到乱码时，先用「格式 → 以其他编码重新读取」检查原文。确认内容正确后，再通过底栏选择目标编码并保存。目标编码无法表示某个字符时，GlassNote 会停止保存，避免丢字。

## 快捷键

| 操作 | 快捷键 |
| --- | --- |
| 打开 / 保存 / 另存为 | Ctrl + O / Ctrl + S / Ctrl + Shift + S |
| 切换 / 关闭标签 | Ctrl + Tab / Ctrl + W |
| 切换左右分栏 | <kbd>Ctrl</kbd> + <kbd>\</kbd> |
| 查找 / 替换 / 跳转到行 | Ctrl + F / Ctrl + H / Ctrl + G |
| 自动换行 / 折叠当前块 | Alt + Z / Ctrl + Shift + F |
| 重置代码字号 / 打开设置 | Ctrl + 0 / Ctrl + , |

## 项目初衷
>以图片查看器为例，市面上始终没有一款真正让我满意的软件。
开源软件往往对 AVIF、JXL 等新一代图像格式的支持不够完善，尤其缺乏对 HDR 显示特性的完整支持。同时，部分软件在界面设计、交互细节和动画流畅度上也不尽如人意，还堆砌了许多日常高频使用中并不需要的功能。
另一方面，一些闭源商业软件虽然具备不错的 HDR 显示能力，却让我难以接受其封闭的生态和收费模式。
因此，我决定尝试使用 Rust，从零开始重新打造一系列自己高频使用的软件。
我的理念很简单：不追求大而全，不盲目堆砌功能，只保留真正高频、实用的核心需求。 把更多精力放在性能、交互、视觉设计和细节打磨上。
我希望做出来的软件足够简洁、足够流畅、足够美观。
少一些不必要的功能，多一些恰到好处的体验。

## 🎉同类轻量级Rust重写软件（完善中）
- 🌟 [GlassImage](https://github.com/Evelynn226/GlassImage) 全能图片查看器
- 🌟 [GlassReader](https://github.com/Evelynn226/GlassReader) PDF、MD、EPUB三合一阅读器
- 🌟 [GlassPlayer](https://github.com/Evelynn226/GlassPlayer) 现代视频播放器
- [GlassClip](https://github.com/Evelynn226/GlassClip) 剪贴板 
- [GlassZip](https://github.com/Evelynn226/GlassZip) 解压缩软件 
- [GlassPulse](https://github.com/Evelynn226/GlassPulse) 性能监控浮窗
- [GlassNote](https://github.com/Evelynn226/GlassNote) 文本代码编辑器
## 从源码构建

准备 Windows x64、Rust stable MSVC、Visual Studio C++ 构建工具和 Windows SDK。首次编译需联网获取依赖。GPUI 界面与编辑器会随 Rust 项目一起编译。

```powershell
cargo build --release --locked
cargo test --release --locked
.\target\release\GlassNote.exe
```

要生成安装包，请安装 Inno Setup 6.5 或更新版本并运行 `ISCC.exe installer\GlassNote.iss`。

[使用指南](GUIDE.md) · [第三方软件声明](THIRD-PARTY-NOTICES.txt) · [反馈问题](https://github.com/Evelynn226/GlassNote/issues)
