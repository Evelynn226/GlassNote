use crate::document;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};
use windows_sys::Win32::Graphics::Gdi::*;
use winreg::{RegKey, enums::HKEY_CURRENT_USER};

const KEY: &str = r"Software\Classes\*\shell\GlassNote";
pub fn menu(on: Option<bool>) -> Result<bool> {
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let exe = env::current_exe()?;
    let cmd = format!("\"{}\" \"%1\"", exe.display());
    match on {
        Some(true) => {
            let (k, _) = root.create_subkey(KEY)?;
            k.set_value("", &"用GlassNote打开")?;
            k.set_value("Icon", &format!("\"{}\",0", exe.display()))?;
            k.set_value("MultiSelectModel", &"Document")?;
            k.create_subkey("command")?.0.set_value("", &cmd)?;
        }
        Some(false) => {
            if let Err(e) = root.delete_subkey_all(KEY)
                && e.kind() != std::io::ErrorKind::NotFound
            {
                return Err(e.into());
            }
        }
        None => {}
    }
    Ok(root
        .open_subkey(format!(r"{KEY}\command"))
        .and_then(|k| k.get_value::<String, _>(""))
        .is_ok_and(|s| s == cmd))
}

pub fn fonts() -> BTreeSet<String> {
    unsafe extern "system" fn add(
        l: *const LOGFONTW,
        _: *const TEXTMETRICW,
        _: u32,
        ctx: isize,
    ) -> i32 {
        let name = unsafe { (*l).lfFaceName };
        let s = String::from_utf16_lossy(
            &name[..name.iter().position(|&c| c == 0).unwrap_or(name.len())],
        );
        if !s.starts_with('@') && !s.is_empty() {
            unsafe { &mut *(ctx as *mut BTreeSet<String>) }.insert(s);
        }
        1
    }
    let mut out = BTreeSet::new();
    unsafe {
        let dc = GetDC(std::ptr::null_mut());
        if !dc.is_null() {
            let lf = LOGFONTW {
                lfCharSet: DEFAULT_CHARSET,
                ..Default::default()
            };
            EnumFontFamiliesExW(
                dc,
                &lf,
                Some(add),
                (&mut out as *mut BTreeSet<String>) as isize,
                0,
            );
            ReleaseDC(std::ptr::null_mut(), dc);
        }
    }
    out
}

pub fn cloak(hwnd: isize, hidden: bool) -> bool {
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_CLOAK, DWMWA_TRANSITIONS_FORCEDISABLED, DwmSetWindowAttribute,
    };
    let flag = hidden as i32;
    let set = |attr| unsafe {
        DwmSetWindowAttribute(hwnd as _, attr, (&flag as *const i32).cast(), 4) >= 0
    };
    if hidden {
        set(DWMWA_TRANSITIONS_FORCEDISABLED as _);
    }
    let ok = set(DWMWA_CLOAK as _);
    if !hidden {
        set(DWMWA_TRANSITIONS_FORCEDISABLED as _);
    }
    ok
}
pub fn lens(hwnd: isize, v: &Value) {
    let slot = if v["settings"] == true { 1 } else { 0 };
    let lens = serde_json::from_value::<[f32; 4]>(v["rect"].clone())
        .ok()
        .map(|rect| rf_glass::LensSpec {
            key: 1,
            rect,
            clip: rect,
            radius: v["radius"].as_f64().unwrap_or(13.) as f32,
        });
    rf_glass::set_lens(hwnd, slot, lens, false);
}

pub fn look(hwnd: isize, v: &Value) {
    let dark = v["dark"] == true;
    let dwm = |id, n: i32| unsafe {
        windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(
            hwnd as _,
            id,
            (&n as *const i32).cast(),
            4,
        )
    };
    dwm(20, dark as i32);
    dwm(33, 2);
    if v["glass"] == false {
        rf_glass::detach(hwnd);
        return;
    }
    let number = |k: &str, default| v[k].as_f64().unwrap_or(default) as f32;
    rf_glass::set_look(
        rf_glass::LookParams {
            frost: number("frost", 64.),
            tint: number("tint", 54.),
            saturation: number("saturation", 62.),
            refraction: number("refraction", 67.),
        }
        .clamped(),
    );
    if matches!(
        rf_glass::state(hwnd),
        rf_glass::GlassState::Starting | rf_glass::GlassState::Running
    ) {
        rf_glass::set_dark(hwnd, dark)
    } else {
        rf_glass::attach(hwnd, dark);
    }
}
pub fn status(hwnd: isize) -> Value {
    use rf_glass::GlassState::*;
    let state = match rf_glass::state(hwnd) {
        Running => "running",
        Starting => "starting",
        Off => "off",
        Failed(_) => "failed",
    };
    json!({"state":state,"mode":format!("{:?}",rf_glass::capture_mode())})
}
pub fn data_dir() -> Result<PathBuf> {
    let d = PathBuf::from(env::var_os("LOCALAPPDATA").context("找不到本地应用数据目录")?)
        .join("GlassNote");
    fs::create_dir_all(d.join("queue"))?;
    Ok(d)
}

// A per-user file lock and atomic local requests avoid opening a listening socket.
pub fn instance(d: &Path, args: &[PathBuf]) -> Result<Option<fs::File>> {
    let f = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .read(true)
        .open(d.join("instance.lock"))?;
    match f.try_lock() {
        Ok(()) => Ok(Some(f)),
        Err(std::fs::TryLockError::WouldBlock) => {
            let q = d.join("queue");
            let mut t = tempfile::NamedTempFile::new_in(&q)?;
            t.write_all(&serde_json::to_vec(args)?)?;
            t.persist(q.join(format!("{}.json", std::process::id())))?;
            Ok(None)
        }
        Err(e) => Err(e.into()),
    }
}

pub fn monitor(
    d: PathBuf,
    rx: std::sync::mpsc::Receiver<Vec<(String, String)>>,
    send: impl Fn(Value) -> bool,
) {
    let mut watched = Vec::<(String, String)>::new();
    loop {
        for list in rx.try_iter() {
            watched = list
        }
        for file in fs::read_dir(d.join("queue"))
            .into_iter()
            .flatten()
            .flatten()
        {
            let p = file.path();
            if p.extension().is_some_and(|s| s == "json")
                && let Ok(data) = fs::read(&p)
            {
                if let Ok(paths) = serde_json::from_slice::<Vec<PathBuf>>(&data)
                    && !send(json!({"event":"open","paths":paths}))
                {
                    return;
                }
                let _ = fs::remove_file(p);
            }
        }
        for (path, prev) in &mut watched {
            let now = document::stamp(Path::new(path));
            if now != *prev {
                if !send(json!({"event":"change","path":path,"stamp":now})) {
                    return;
                }
                *prev = now;
            }
        }
        std::thread::sleep(Duration::from_millis(480));
    }
}

// Only called by the explicit Paste menu action. WebView2's about:blank origin
// does not consistently support the asynchronous Clipboard API.
pub fn clipboard_text() -> Result<String> {
    use windows_sys::Win32::System::{DataExchange::*, Memory::*};
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            unsafe {
                CloseClipboard();
            }
        }
    }
    // CF_UNICODETEXT is a system-owned null-terminated UTF-16 buffer. Keep
    // it locked while borrowing and copy the text before closing the clipboard.
    unsafe {
        anyhow::ensure!(
            OpenClipboard(std::ptr::null_mut()) != 0,
            "剪贴板正忙，请重试"
        );
        let _guard = Guard;
        let handle = GetClipboardData(13);
        anyhow::ensure!(!handle.is_null(), "剪贴板中没有文本");
        let len = GlobalSize(handle) / 2;
        anyhow::ensure!(len <= document::LIMIT as usize, "剪贴板内容过大");
        let raw = GlobalLock(handle) as *const u16;
        anyhow::ensure!(!raw.is_null(), "无法获取剪贴板文本");
        let words = std::slice::from_raw_parts(raw, len);
        let text =
            String::from_utf16_lossy(&words[..words.iter().position(|&w| w == 0).unwrap_or(len)]);
        GlobalUnlock(handle);
        Ok(text)
    }
}
