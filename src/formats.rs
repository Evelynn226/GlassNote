//! Optional per-user Default Apps registration. Do not set the default handler
//! or edit UserChoice, extension defaults, or other applications' ProgIDs.
use anyhow::Result;
use winreg::{
    RegKey,
    enums::{HKEY_CURRENT_USER, KEY_SET_VALUE},
};

const FORMATS: &str = include_str!("../assets/formats.txt");
const REGISTERED: &str = r"Software\RegisteredApplications";
const CAPABILITIES: &str = r"Software\GlassNote\Capabilities";

// All extensions recognized by the editor, grouped by their icon resource.
fn extensions() -> impl Iterator<Item = (&'static str, usize)> {
    FORMATS.lines().enumerate().flat_map(|(i, name)| {
        let aliases = match name {
            "txt" => "text",
            "md" => "markdown mdx",
            "json" => "jsonl jsonc",
            "xml" => "xaml rss",
            "yaml" => "yml",
            "cfg" => "conf",
            "ini" => "properties",
            "html" => "htm svelte",
            "js" => "jsx mjs cjs",
            "ts" => "tsx mts cts",
            "py" => "pyw",
            "kt" => "kts",
            "cpp" => "cc cxx ino",
            "h" => "hpp",
            "sh" => "bash zsh",
            "ps1" => "psm1 psd1",
            "bat" => "cmd",
            _ => "",
        };
        std::iter::once(name)
            .chain(aliases.split_whitespace())
            .map(move |suffix| (suffix, 101 + i))
    })
}
pub fn count() -> usize {
    extensions().count()
}
pub fn defaults() -> Result<serde_json::Value> {
    anyhow::ensure!(register(Some(true))?, "未能注册文件类型");
    let uri: Vec<u16> = "ms-settings:defaultapps?registeredAppUser=GlassNote\0"
        .encode_utf16()
        .collect();
    let opened = unsafe {
        use std::ptr::{null, null_mut};
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        ShellExecuteW(null_mut(), null(), uri.as_ptr(), null(), null(), 1) as isize > 32
    };
    Ok(serde_json::json!({"opened":opened,"count":count()}))
}
pub fn register(enable: Option<bool>) -> Result<bool> {
    let exe = std::env::current_exe()?;
    update(
        &RegKey::predef(HKEY_CURRENT_USER),
        &exe.display().to_string(),
        enable,
    )
}

fn ignore_missing(r: std::io::Result<()>) -> Result<()> {
    match r {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        _ => Ok(r?),
    }
}
fn update(root: &RegKey, exe: &str, enable: Option<bool>) -> Result<bool> {
    let icon = format!("\"{exe}\",0");
    match enable {
        Some(true) => {
            let (cap, _) = root.create_subkey(CAPABILITIES)?;
            cap.set_value("ApplicationName", &"GlassNote")?;
            cap.set_value("ApplicationDescription", &"文本阅读与代码编辑器")?;
            cap.set_value("ApplicationIcon", &icon)?;
            let (assocs, _) = cap.create_subkey("FileAssociations")?;
            for (ext, resource) in extensions() {
                let id = format!("GlassNote.Document.{ext}");
                let (key, _) = root.create_subkey(format!(r"Software\Classes\{id}"))?;
                key.set_value("", &format!("{} 文档", ext.to_uppercase()))?;
                key.create_subkey("DefaultIcon")?
                    .0
                    .set_value("", &format!("\"{exe}\",-{}", resource))?;
                key.create_subkey(r"shell\open\command")?
                    .0
                    .set_value("", &format!("\"{exe}\" \"%1\""))?;
                assocs.set_value(format!(".{ext}"), &id)?;
            }
            root.create_subkey(REGISTERED)?
                .0
                .set_value("GlassNote", &CAPABILITIES)?;
        }
        Some(false) => {
            if let Ok(reg) = root.open_subkey_with_flags(REGISTERED, KEY_SET_VALUE) {
                ignore_missing(reg.delete_value("GlassNote"))?;
            }
            ignore_missing(root.delete_subkey_all(CAPABILITIES))?;
            for (ext, _) in extensions() {
                ignore_missing(
                    root.delete_subkey_all(format!(r"Software\Classes\GlassNote.Document.{ext}")),
                )?;
            }
        }
        None => {}
    }
    Ok(root
        .open_subkey(REGISTERED)
        .and_then(|k| k.get_value::<String, _>("GlassNote"))
        .is_ok_and(|s| s == CAPABILITIES)
        && root
            .open_subkey(CAPABILITIES)
            .and_then(|k| k.get_value::<String, _>("ApplicationIcon"))
            .is_ok_and(|s| s == icon))
}

pub fn icon(name: &str) -> String {
    let ext = name.rsplit('.').next().unwrap_or("");
    let i = extensions()
        .find(|(e, _)| e.eq_ignore_ascii_case(ext))
        .map_or(0, |(_, i)| i - 101);
    format!("formats/{}.png", FORMATS.lines().nth(i).unwrap_or("txt"))
}

pub fn tab_icon(name: &str) -> &'static str {
    let suffix = name.rsplit_once('.').map_or("", |(_, suffix)| suffix);
    let lower = suffix.to_ascii_lowercase();
    let ext = lower.as_str();
    include!(concat!(env!("OUT_DIR"), "/tab_icons.rs"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn includes_all_editor_extensions() {
        let names: std::collections::HashSet<_> = extensions().map(|(suffix, _)| suffix).collect();
        assert_eq!(names.len(), count());
        for (_, _, suffixes) in crate::syntax::LANG {
            for suffix in suffixes.split_whitespace() {
                assert!(names.contains(suffix), "{suffix}");
            }
        }
        assert!(names.contains("tsx") && names.contains("psd1") && names.contains("jsonc"));
    }
    #[test]
    fn separate_tab_artwork() {
        assert_eq!(tab_icon("README.MD"), "tabs/md.png");
        assert_eq!(tab_icon("test.tsx"), "tabs/tsx.png");
        assert_eq!(tab_icon("untitled"), "tabs/txt.png");
        assert_eq!(tab_icon("index.d.TS"), "tabs/ts.png");
        assert_eq!(tab_icon(".gitignore"), "tabs/gitignore.png");
        assert_eq!(tab_icon("note.unknown"), "tabs/txt.png");
        for (ext, id) in extensions() {
            let file = format!("doc.{ext}");
            let name = FORMATS.lines().nth(id - 101).unwrap();
            assert_eq!(icon(&file), format!("formats/{name}.png"));
            assert_eq!(tab_icon(&file), format!("tabs/{ext}.png"));
            assert_eq!(tab_icon(&file.to_uppercase()), tab_icon(&file));
        }
    }
    #[test]
    fn private_registry_tree() {
        let name = format!(r"Software\GlassNote.Test.{}", std::process::id());
        let hk = RegKey::predef(HKEY_CURRENT_USER);
        let (root, disposition) = hk.create_subkey(&name).unwrap();
        assert_eq!(disposition, winreg::enums::REG_CREATED_NEW_KEY);
        let path = r"B:\测试 文件\GlassNote.exe";
        let ext = root.create_subkey(r"Software\Classes\.txt").unwrap().0;
        ext.set_value("", &"Original").unwrap();
        assert!(update(&root, path, Some(true)).unwrap());
        let cap = root
            .open_subkey(format!(r"{CAPABILITIES}\FileAssociations"))
            .unwrap();
        assert_eq!(cap.enum_values().count(), count());
        for (suffix, resource) in extensions() {
            let id: String = cap.get_value(format!(".{suffix}")).unwrap();
            let key = root.open_subkey(format!(r"Software\Classes\{id}")).unwrap();
            let icon: String = key
                .open_subkey("DefaultIcon")
                .unwrap()
                .get_value("")
                .unwrap();
            assert_eq!(icon, format!("\"{path}\",-{}", resource));
        }
        assert!(!update(&root, path, Some(false)).unwrap());
        assert_eq!(ext.get_value::<String, _>("").unwrap(), "Original");
        hk.delete_subkey_all(name).unwrap();
    }
}
