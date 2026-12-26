<p align="center">
  <img src="assets/note.png" width="84" alt="">
</p>
<h1 align="center">GlassNote</h1>
<p align="center">A Windows text and code editor built with Rust, with live glass backgrounds and side-by-side reading.</p>
<p align="center">
  <a href="./README.md">简体中文</a> ·
  <a href="https://github.com/Evelynn226/GlassNote/releases">Downloads</a> ·
  <a href="#glass-effects">Glass effects</a> ·
  <a href="#languages-and-encodings">Languages and encodings</a> ·
  <a href="#shortcuts">Shortcuts</a> ·
  <a href="#build-from-source">Build from source</a>
</p>

![GlassNote in dark mode with a Markdown trail guide on the left and Rust code for estimating walking times on the right](assets/glassnote.webp)

Keep your trail notes open while you write a few lines of Rust to estimate walking times. Drop both files into GlassNote and press **Ctrl + Backslash** to read them side by side. With a single file open, the right pane shows a synchronized, read-only copy. Keep a definition in view on the right while you edit further down the file on the left.

## Installation and updates

Choose a Windows x64 build from [GitHub Releases](https://github.com/Evelynn226/GlassNote/releases). The installer lets you pick a destination folder. For the portable edition, extract the archive and run `GlassNote.exe`. Both editions require the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).

**Version 0.4.0** improves how the window appears at startup and disappears on exit. Menus and settings now use glass too. Open **Help → About GlassNote** (帮助 → 关于 GlassNote) for the version, project homepage and update options. By default, GlassNote checks GitHub for the latest stable release after launch and prompts you to visit the download page when an update is available. You can turn off automatic checks here.

## Glass effects

Press **Ctrl + ,** to open Theme and Glass (主题与玻璃). [RustyFiles’ rf-glass](https://github.com/gelenmedya/rustyfiles/tree/63fc05072b71a05a74ba8441cfd3857201500262/crates/rf-glass) renders the desktop behind the window locally. The text is drawn separately, so it stays sharp as the background colors change when you move the window.

| Goal | Settings |
| --- | --- |
| Let more background color through | Lower the overlay opacity and raise saturation slightly |
| Read dense code | Increase frost and overlay opacity to soften distracting details |
| Make edge refraction more visible | Increase refraction and use a non-maximized window |
| Try the look in the main image | Dark mode, frost 72, refraction 75, saturation 32, tint 55, hue 183, overlay 18 |

<p align="center">
  <a href="assets/menu.webp"><img src="assets/menu.webp" width="49%" alt="File menu in dark mode"></a>
  <a href="assets/appearance.webp"><img src="assets/appearance.webp" width="49%" alt="Theme and glass settings in light mode"></a>
</p>

These previews combine the actual interface with a lake scene rendered offscreen by rf-glass. Click an image to view it at 3840 × 2304.

> On some systems, compatibility mode can hide the window from screenshots, recordings and screen sharing. Turn glass off temporarily to share the window. GlassNote falls back to a solid background when capture is unavailable.

## Reading and editing

- **Organize tabs.** Drag tabs to reorder them or drop one outside the window to open it separately. Drag the divider to resize the panes or double-click it to restore equal widths.
- **Adjust typography.** Choose separate fonts for the interface and editor. Both sizes default to 12. The interface range is 10–15 and the editor range is 8–18. Set line height from 1.2 to 2.4 and letter spacing from 0 to 4 px.
- **Work with long files.** The ↵ marker at a soft wrap is visual only. Fold code blocks, find and replace with regular expressions, and remove duplicate or blank lines.
- **Handle external changes.** When another program changes a file, reload it or keep your edits. GlassNote checks for conflicts again before saving.
- **Resume work.** Restore window dimensions, the order of saved tabs and the split ratio. Save drafts before quitting. The session file does not contain unsaved text.

## Languages and encodings

GlassNote supports plain text and 24 syntax modes, with a **32 MiB** limit per file. Markdown opens as source text.

| Category | Supported formats |
| --- | --- |
| Programming | Rust, Python, C/C++, C#, Java, Go, Kotlin, Swift, PHP, Ruby, Lua |
| Web and scripting | HTML, CSS, JavaScript, TypeScript, Shell, PowerShell |
| Documents and data | Markdown, JSON, XML, SQL, YAML, TOML, INI |
| Text encodings | UTF-8 and UTF-16 LE/BE with or without BOM, GB18030, GBK, Big5, Shift_JIS, EUC-JP, EUC-KR, Windows-1250/1251/1252, ISO-8859-2, KOI8-R |

If text looks garbled, use **Format → Reopen with Encoding** (格式 → 以其他编码重新读取) to read the original bytes again. Once the text looks right, choose the output encoding in the status bar and save. GlassNote stops the save if the target encoding cannot represent a character.

## Shortcuts

| Action | Shortcut |
| --- | --- |
| Open / Save / Save as | Ctrl + O / Ctrl + S / Ctrl + Shift + S |
| Switch / Close tab | Ctrl + Tab / Ctrl + W |
| Toggle split view | <kbd>Ctrl</kbd> + <kbd>\</kbd> |
| Find / Replace / Go to line | Ctrl + F / Ctrl + H / Ctrl + G |
| Toggle word wrap / Fold current block | Alt + Z / Ctrl + Shift + F |
| Reset editor font size / Open settings | Ctrl + 0 / Ctrl + , |

## Build from source

Use Windows x64, stable Rust with the MSVC toolchain, Visual Studio C++ Build Tools and the Windows SDK. The first build needs network access to fetch dependencies. The repository includes the bundled editor.

```powershell
cargo build --release --locked
cargo test --release --locked
.\target\release\GlassNote.exe
```

After changing the frontend JavaScript, run `npm.cmd ci` and `npm.cmd run build` before recompiling. To build the installer, install Inno Setup 6.5 or later and run `ISCC.exe installer\GlassNote.iss`.

[User guide (Chinese)](GUIDE.md) · [Third-party notices](THIRD-PARTY-NOTICES.txt) · [Report an issue](https://github.com/Evelynn226/GlassNote/issues)
