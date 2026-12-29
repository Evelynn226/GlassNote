use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    ffi::c_void,
    ptr::{null, null_mut},
};
use windows_sys::Win32::Networking::WinHttp::*;

const HOME: &str = "https://github.com/Evelynn226/GlassNote";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn homepage(releases: bool) -> String {
    let mut url = HOME.to_string();
    if releases {
        url.push_str("/releases");
    }
    url
}
pub fn browse(url: &str) -> Result<()> {
    ensure!(crate::links::validated(url).is_some(), "不支持此链接");
    let wide: Vec<_> = url.encode_utf16().chain([0]).collect();
    let status = unsafe {
        windows_sys::Win32::UI::Shell::ShellExecuteW(
            null_mut(),
            null(),
            wide.as_ptr(),
            null(),
            null(),
            1,
        )
    };
    ensure!(status as isize > 32, "无法打开浏览器，请访问 {url}");
    Ok(())
}

struct Handle(*mut c_void);
impl Handle {
    fn new(p: *mut c_void) -> Result<Self> {
        if p.is_null() {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(Self(p))
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
fn checked(ok: i32) -> Result<()> {
    if ok == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(())
}
fn version(tag: &str) -> Result<[u32; 3]> {
    let s = tag.trim().trim_start_matches(['v', 'V']);
    let fields: Vec<_> = s.split('.').map(str::parse).collect::<Result<_, _>>()?;
    fields
        .try_into()
        .map_err(|_| anyhow::anyhow!("无法识别版本号"))
}
fn parse(status: u32, body: &[u8]) -> Result<Value> {
    if status == 404 {
        return Ok(json!({"available":false,"missing":true}));
    }
    ensure!(status == 200, "GitHub 返回 HTTP {status}");
    let data: Value = serde_json::from_slice(body)?;
    let name = data["tag_name"].as_str().context("没有版本号")?;
    ensure!(
        data["draft"] != true && data["prerelease"] != true,
        "未找到稳定版本"
    );
    compare(name)
}
fn compare(tag: &str) -> Result<Value> {
    let newer = version(tag)? > version(VERSION)?;
    Ok(json!({"available":newer,"tag":tag}))
}
fn redirect(location: &str) -> Result<Value> {
    let prefix = format!("{HOME}/releases/tag/");
    let name = location
        .strip_prefix(&prefix)
        .context("未找到 GlassNote 稳定版标签")?;
    compare(name)
}

// Only request public release metadata, never document or session data.
pub fn check() -> Result<Value> {
    // HEAD on the public latest-release link avoids consuming the GitHub
    // API quota. Some proxies strip Location, so also support the JSON API.
    request(true).or_else(|_| request(false))
}
fn request(page: bool) -> Result<Value> {
    use windows_sys::w;
    unsafe {
        let session = Handle::new(WinHttpOpen(
            w!("GlassNote"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        checked(WinHttpSetTimeouts(session.0, 4000, 5000, 5000, 8000))?;
        let (domain, verb, path) = if page {
            (
                w!("github.com"),
                w!("HEAD"),
                w!("/Evelynn226/GlassNote/releases/latest"),
            )
        } else {
            (
                w!("api.github.com"),
                w!("GET"),
                w!("/repos/Evelynn226/GlassNote/releases/latest"),
            )
        };
        let host = Handle::new(WinHttpConnect(session.0, domain, 443, 0))?;
        let req = Handle::new(WinHttpOpenRequest(
            host.0,
            verb,
            path,
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let flags = WINHTTP_DISABLE_REDIRECTS;
        checked(WinHttpSetOption(
            req.0,
            WINHTTP_OPTION_DISABLE_FEATURE,
            (&flags as *const u32).cast(),
            4,
        ))?;
        checked(WinHttpSendRequest(req.0, null(), 0, null(), 0, 0, 0))?;
        checked(WinHttpReceiveResponse(req.0, null_mut()))?;
        let mut status = 0u32;
        let mut len = 4;
        checked(WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_FLAG_NUMBER | WINHTTP_QUERY_STATUS_CODE,
            null(),
            (&mut status as *mut u32).cast(),
            &mut len,
            null_mut(),
        ))?;
        if page {
            ensure!((300..400).contains(&status), "GitHub 返回 HTTP {status}");
            let mut location = [0u16; 1024];
            let mut size = std::mem::size_of_val(&location) as u32;
            checked(WinHttpQueryHeaders(
                req.0,
                WINHTTP_QUERY_LOCATION,
                null(),
                location.as_mut_ptr().cast(),
                &mut size,
                null_mut(),
            ))?;
            return redirect(&String::from_utf16(&location[..size as usize / 2])?);
        }
        let mut bytes = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let mut n = 0;
            checked(WinHttpReadData(
                req.0,
                buf.as_mut_ptr().cast(),
                buf.len() as _,
                &mut n,
            ))?;
            if n == 0 {
                break;
            }
            ensure!(bytes.len() + n as usize <= 2_000_000, "响应过长");
            bytes.extend_from_slice(&buf[..n as usize]);
        }
        parse(status, &bytes)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_link() {
        assert_eq!(
            redirect(&format!("{HOME}/releases/tag/0.3.0")).unwrap()["available"],
            false
        );
        assert_eq!(
            redirect(&format!("{HOME}/releases/tag/v8.0.0")).unwrap()["available"],
            true
        );
        assert!(redirect("https://example.com/releases/tag/v9.0.0").is_err());
        assert!(redirect(&format!("{HOME}/releases/tag/v9.0.0-beta")).is_err());
    }
    #[test]
    fn latest_stable() {
        assert!(version("v0.10.1").unwrap() > version("0.9.10").unwrap());
        assert_eq!(
            parse(200, br#"{"tag_name":"v9.0.0"}"#).unwrap()["available"],
            true
        );
        assert_eq!(
            parse(200, br#"{"tag_name":"v0.3.0"}"#).unwrap()["available"],
            false
        );
        assert!(parse(200, br#"{"tag_name":"v5.0.0","prerelease":true}"#).is_err());
        assert!(parse(200, b"{}").is_err());
        assert_eq!(parse(404, b"").unwrap()["missing"], true);
        assert!(parse(403, b"").is_err());
    }
}
