<p align="center">
  <img src="assets/note.png" width="84" alt="">
</p>
<h1 align="center">GlassNote</h1>
<p align="center">A native Windows text reader and code editor built with Rust and <strong>GPUI</strong>. Read side by side against a live glass background.</p>
<p align="center">
  <a href="./README.md">简体中文</a> ·
  <a href="https://github.com/Evelynn226/GlassNote/releases">Downloads</a> ·
  <a href="#glass-effects">Glass effects</a> ·
  <a href="#languages-and-encodings">Languages and encodings</a> ·
  <a href="#shortcuts">Shortcuts</a> ·
  <a href="#build-from-source">Build from source</a>
</p>

> **GlassNote 1.0.0 brings the entire interface to [GPUI](https://github.com/gelenmedya/rf-gpui).** GPUI draws the window, menus and editor natively. No WebView2 runtime is required.
>
> Screenshots from 1.0.0　[Menus](assets/native-menu.webp) · [Settings](assets/native-settings.webp) · [Link previews](assets/link-preview.webp)

![GlassNote in dark mode with Markdown notes about a lakeside trail on the left and Rust code for estimating walking times on the right](assets/glassnote.webp)

Keep your route notes in view while you write a few lines of code to estimate how long each section of the trail will take. Drop two files into GlassNote and press **Ctrl + Backslash** to read them side by side. With one file open, the right pane shows a synchronized, read-only copy. Keep a definition from the top of the file on the right while you continue writing further down on the left.

> If you enjoy the Glass projects, please give this one a star in the top right. Thank you! 🙏

## Glass effects

Press **Ctrl + ,** to open Theme and Glass (主题与玻璃). [RustyFiles’ rf-glass](https://github.com/gelenmedya/rustyfiles/tree/63fc05072b71a05a74ba8441cfd3857201500262/crates/rf-glass) renders the scene behind the window locally. Text is drawn separately, so it stays sharp as the colors shift when you move the window. Menus and settings sample the content inside the current window. By default, edge refraction turns off when you maximize the window and returns to its previous strength when you restore it.

| Goal | Settings |
| --- | --- |
| Let more background color through | Lower the overlay opacity and raise saturation slightly |
| Read dense code | Increase frost and overlay opacity to soften distracting details |
| Make edge refraction more visible | Increase refraction and use a non-maximized window |
| Match the colors in the main image | Dark mode, frost 72, refraction 75, saturation 32, tint 55, hue 183, overlay 18 |

<p align="center">
  <a href="assets/menu.webp"><img src="assets/menu.webp" width="49%" alt="File menu in dark mode"></a>
  <a href="assets/appearance.webp"><img src="assets/appearance.webp" width="49%" alt="Theme and glass settings in light mode"></a>
</p>

The main image and the two previews above combine the 0.4.0 interface with a lake scene rendered offscreen by rf-glass. Click any of the three images to see the 3840 × 2304 original.

> On some systems, compatibility mode can hide the window from screenshots, recordings and screen sharing. Turn glass off temporarily to share the window. GlassNote falls back to a solid background when capture is unavailable.

## Reading and editing

- **Organize tabs.** Drag tabs to reorder them or drop one outside the window to open it separately. Drag the divider to resize the panes or double-click it to restore equal widths.
- **Preview links.** Hover over a Markdown link or an HTTP or HTTPS URL in text to see where it leads. Click to open it in your default browser. By default, GlassNote requests titles and descriptions from eligible sites. Turn off online previews in Settings → Startup and System (设置 → 启动与系统).
- **Adjust typography.** Choose separate fonts for the interface and editor. The default font sizes are 12 for the interface and 13 for the editor, with a line height of 1.6. The interface range is 10–15 and the editor range is 8–18. Set line height from 1.2 to 2.4 and letter spacing from 0 to 4 px.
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
| Text encodings | UTF-8 and UTF-16 LE/BE with or without a BOM, GB18030, GBK, Big5, Shift_JIS, EUC-JP, EUC-KR, Windows-1250/1251/1252, ISO-8859-2, KOI8-R |

If text looks garbled, use **Format → Reopen with Encoding** (格式 → 以其他编码重新读取) to read the original bytes again. Once the text looks right, choose the output encoding in the status bar and save. GlassNote stops the save if the target encoding cannot represent a character.

## Shortcuts

| Action | Shortcut |
| --- | --- |
| Open / Save / Save as | Ctrl + O / Ctrl + S / Ctrl + Shift + S |
| Switch / Close tab | Ctrl + Tab / Ctrl + W |
| Toggle split view | <kbd>Ctrl</kbd> + <kbd>\</kbd> |
| Find / Replace / Go to line | Ctrl + F / Ctrl + H / Ctrl + G |
| Toggle word wrap / Toggle current fold | Alt + Z / Ctrl + Shift + F |
| Reset editor font size / Open settings | Ctrl + 0 / Ctrl + , |

## Why I started this project

> Take image viewers, for example. I’ve never found one that quite suits me.
>
> Open-source viewers often have gaps in their support for newer formats like AVIF and JXL, especially when it comes to displaying HDR images correctly. In some apps, the layout, interactions and animations could use more polish. Many also come with features I rarely need in everyday use.
>
> Some commercial viewers handle HDR well, but I find their closed ecosystems and pricing hard to accept.
>
> So I decided to try rebuilding a few of the apps I use most, starting from scratch in Rust.
>
> My approach is simple. Keep the features I actually use and put more time into performance, interaction design, visual details and polish.
>
> I want these apps to be simple, smooth and beautiful.
>
> Less clutter, more of the little details that feel just right.

## 🎉 More lightweight apps rebuilt in Rust (work in progress)

- 🌟 [GlassImage](https://github.com/Evelynn226/GlassImage) — All-purpose image viewer
- 🌟 [GlassReader](https://github.com/Evelynn226/GlassReader) — PDF, Markdown and EPUB reader
- 🌟 [GlassPlayer](https://github.com/Evelynn226/GlassPlayer) — Modern video player
- [GlassClip](https://github.com/Evelynn226/GlassClip) — Clipboard manager
- [GlassZip](https://github.com/Evelynn226/GlassZip) — File archiver
- [GlassPulse](https://github.com/Evelynn226/GlassPulse) — Floating performance monitor
- [GlassNote](https://github.com/Evelynn226/GlassNote) — Text and code editor

## Build from source

Use Windows x64, stable Rust with the MSVC toolchain, Visual Studio C++ Build Tools and the Windows SDK. The first build needs network access to fetch dependencies. Cargo builds the GPUI interface and editor together with the rest of the Rust project.

```powershell
cargo build --release --locked
cargo test --release --locked
.\target\release\GlassNote.exe
```

To build the installer, install Inno Setup 6.5 or later and run `ISCC.exe installer\GlassNote.iss`.

[User guide (Chinese)](GUIDE.md) · [Third-party notices](THIRD-PARTY-NOTICES.txt) · [Report an issue](https://github.com/Evelynn226/GlassNote/issues)
