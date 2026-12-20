use anyhow::{Context, Result, bail, ensure};
use chardetng::{EncodingDetector, Iso2022JpDetection, Utf8Detection};
use encoding_rs::{Encoding, GB18030};
use serde_json::{Value, json};
use std::{
    fs,
    hash::{DefaultHasher, Hasher},
    io::Write,
    path::Path,
    time::UNIX_EPOCH,
};

pub const LIMIT: u64 = 32 * 1024 * 1024;
pub const ENCODINGS: &[&str] = &[
    "UTF-8",
    "UTF-8 BOM",
    "UTF-16LE",
    "UTF-16BE",
    "UTF-16LE 无 BOM",
    "UTF-16BE 无 BOM",
    "GB18030",
    "GBK",
    "Big5",
    "Shift_JIS",
    "EUC-JP",
    "EUC-KR",
    "windows-1252",
    "windows-1251",
    "windows-1250",
    "ISO-8859-2",
    "KOI8-R",
];

fn detect(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[239, 187, 191]) {
        return "UTF-8 BOM";
    }
    if bytes.starts_with(&[255, 254]) {
        return "UTF-16LE";
    }
    if bytes.starts_with(&[254, 255]) {
        return "UTF-16BE";
    }
    let n = bytes.len().min(4096) / 2;
    if n > 0 && bytes.len().is_multiple_of(2) {
        for (i, enc) in [(1, "UTF-16LE 无 BOM"), (0, "UTF-16BE 无 BOM")] {
            if bytes
                .as_chunks::<2>()
                .0
                .iter()
                .take(n)
                .filter(|p| p[i] == 0 && p[1 - i] != 0)
                .count()
                * 2
                > n
            {
                return enc;
            }
        }
    }
    if std::str::from_utf8(bytes).is_ok() {
        return "UTF-8";
    }
    let mut detector = EncodingDetector::new(Iso2022JpDetection::Deny);
    detector.feed(bytes, true);
    let guess = detector.guess(Some(b"cn"), Utf8Detection::Deny);
    if guess == encoding_rs::GBK
        || (bytes.len() < 12
            && GB18030
                .decode_without_bom_handling_and_without_replacement(bytes)
                .is_some())
    {
        "GB18030"
    } else {
        guess.name()
    }
}

fn decode(bytes: &[u8], enc: &str) -> Result<String> {
    let invalid = "无法按所选编码无损读取，请尝试其他编码";
    let s = match enc {
        "UTF-8" | "UTF-8 BOM" => {
            std::str::from_utf8(bytes.strip_prefix(&[239, 187, 191]).unwrap_or(bytes))
                .context(invalid)?
                .to_owned()
        }
        e if e.starts_with("UTF-16") => {
            let le = e.contains("LE");
            let bom = if le { [255, 254] } else { [254, 255] };
            let buf = bytes.strip_prefix(&bom).unwrap_or(bytes);
            ensure!(buf.len().is_multiple_of(2), invalid);
            let words: Vec<_> = buf
                .as_chunks::<2>()
                .0
                .iter()
                .map(|p| {
                    if le {
                        u16::from_le_bytes([p[0], p[1]])
                    } else {
                        u16::from_be_bytes([p[0], p[1]])
                    }
                })
                .collect();
            String::from_utf16(&words).context(invalid)?
        }
        e => Encoding::for_label(e.as_bytes())
            .context("未知编码")?
            .decode_without_bom_handling_and_without_replacement(bytes)
            .context(invalid)?
            .into_owned(),
    };
    ensure!(
        !s.contains('\0'),
        "检测到空字符，可能是二进制文件或编码不匹配"
    );
    Ok(s)
}

fn encode(text: &str, enc: &str) -> Result<Vec<u8>> {
    match enc {
        "UTF-8" => Ok(text.as_bytes().to_vec()),
        "UTF-8 BOM" => Ok([&[239, 187, 191][..], text.as_bytes()].concat()),
        e if e.starts_with("UTF-16") => {
            let le = e.contains("LE");
            let mut out = Vec::new();
            for w in (!e.contains("无"))
                .then_some(0xfeff)
                .into_iter()
                .chain(text.encode_utf16())
            {
                out.extend(if le { w.to_le_bytes() } else { w.to_be_bytes() });
            }
            Ok(out)
        }
        e => {
            let encoding = Encoding::for_label(e.as_bytes()).context("未知编码")?;
            let (data, _, loss) = encoding.encode(text);
            ensure!(
                !loss && decode(&data, e).is_ok_and(|s| s == text),
                "部分字符无法用 {e} 无损保存，请改用 UTF-8"
            );
            Ok(data.into_owned())
        }
    }
}

pub fn stamp(p: &Path) -> String {
    match fs::metadata(p) {
        Ok(m) => format!(
            "{}:{}",
            m.len(),
            m.modified()
                .ok()
                .and_then(|v| v.duration_since(UNIX_EPOCH).ok())
                .map(|v| v.as_nanos())
                .unwrap_or_default()
        ),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => "missing".into(),
        Err(_) => "unavailable".into(),
    }
}
fn digest(bytes: &[u8]) -> String {
    let mut h = DefaultHasher::new();
    h.write(bytes);
    format!("{:016x}", h.finish())
}

pub fn read(p: &Path, requested: &str) -> Result<Value> {
    let m = fs::metadata(p)?;
    ensure!(m.is_file(), "请选择文本文件");
    ensure!(m.len() <= LIMIT, "文件超过 32 MiB，暂不支持");
    let before = stamp(p);
    let data = fs::read(p)?;
    ensure!(before == stamp(p), "读取时文件正在变化，请重试");
    let enc = if requested.is_empty() {
        detect(&data)
    } else {
        requested
    };
    let s = decode(&data, enc)?;
    let crlf = s.matches("\r\n").count();
    let lf = s.matches('\n').count() - crlf;
    let cr = s.matches('\r').count() - crlf;
    let mixed = [crlf, lf, cr].iter().filter(|&&x| x > 0).count() > 1;
    let eol = if lf > crlf && lf >= cr {
        "LF"
    } else if cr > crlf {
        "CR"
    } else {
        "CRLF"
    };
    Ok(
        json!({"path":p,"enc":enc,"eol":eol,"mixed":mixed,"text":s,"stamp":before,"digest":digest(&data)}),
    )
}

pub fn atomic_write(p: &Path, data: &[u8]) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(p.parent().context("目标路径无效")?)?;
    tmp.write_all(data)?;
    tmp.as_file().sync_all()?;
    tmp.persist(p)?;
    Ok(())
}
pub fn save(v: &Value) -> Result<Value> {
    let p = Path::new(v["path"].as_str().context("缺少路径")?);
    let sep = match v["eol"].as_str() {
        Some("LF") => "\n",
        Some("CR") => "\r",
        _ => "\r\n",
    };
    let text = v["text"].as_str().context("缺少内容")?.replace('\n', sep);
    let data = encode(&text, v["enc"].as_str().context("缺少编码")?)?;
    ensure!(data.len() as u64 <= LIMIT, "保存结果超过 32 MiB");
    if v["force"] != true {
        let current = stamp(p);
        if v["stamp"] != current || (current != "missing" && v["digest"] != digest(&fs::read(p)?)) {
            return Ok(json!({"conflict":true,"stamp":current}));
        }
    }
    if fs::symlink_metadata(p).is_ok_and(|m| m.is_symlink()) {
        bail!("目标是符号链接，请另存到实际文件")
    }
    atomic_write(p, &data)?;
    Ok(json!({"stamp":stamp(p),"digest":digest(&data),"path":p}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_roundtrip() {
        for enc in &ENCODINGS[..7] {
            let s = "GlassNote 玻璃🌌\r\n\n";
            let data = encode(s, enc).unwrap();
            assert_eq!(decode(&data, enc).unwrap(), s);
            if !enc.contains("无") && *enc != "GB18030" {
                assert_eq!(detect(&data), *enc)
            }
        }
    }
    #[test]
    fn legacy_roundtrip() {
        for (enc, s) in [
            ("GBK", "简体中文"),
            ("Big5", "繁體中文"),
            ("Shift_JIS", "日本語"),
            ("EUC-KR", "한글"),
            ("windows-1252", "café"),
            ("windows-1251", "текст"),
        ] {
            assert_eq!(decode(&encode(s, enc).unwrap(), enc).unwrap(), s)
        }
        assert_eq!(
            detect(&encode("你好，世界！这是中文编码测试。", "GBK").unwrap()),
            "GB18030"
        );
    }
    #[test]
    fn reject_loss() {
        assert!(encode("你好", "windows-1252").is_err());
        assert!(decode(&[255, 254, 128], "UTF-16LE").is_err());
        assert!(decode(&[0xff], "UTF-8").is_err());
        assert!(decode(b"abc\0def", "UTF-8").is_err());
    }
    #[test]
    fn mixed_eol() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("甲.txt");
        fs::write(&p, b"a\r\nb\r\nc\nd\r").unwrap();
        let v = read(&p, "").unwrap();
        assert_eq!(v["mixed"], true);
        assert_eq!(v["eol"], "CRLF");
    }
    #[test]
    fn replace_and_verify() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("file.txt");
        fs::write(&p, "旧文件").unwrap();
        let mut v = read(&p, "").unwrap();
        v["text"] = json!("a\nb\n");
        v["enc"] = json!("UTF-8 BOM");
        v["eol"] = json!("CRLF");
        save(&v).unwrap();
        assert_eq!(&fs::read(&p).unwrap(), b"\xef\xbb\xbfa\r\nb\r\n");
        assert_eq!(read(&p, "").unwrap()["enc"], "UTF-8 BOM");
    }
    #[test]
    fn detect_same_size_change_even_with_matching_time() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("file.txt");
        fs::write(&p, "old").unwrap();
        let mut v = read(&p, "").unwrap();
        fs::write(&p, "new").unwrap();
        v["stamp"] = json!(stamp(&p));
        assert_eq!(save(&v).unwrap()["conflict"], true);
        assert_eq!(fs::read_to_string(&p).unwrap(), "new");
    }
    #[test]
    fn refuse_unconfirmed_recreation() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("file.txt");
        fs::write(&p, "a").unwrap();
        let v = read(&p, "").unwrap();
        fs::remove_file(&p).unwrap();
        assert_eq!(save(&v).unwrap()["conflict"], true);
        assert!(!p.exists());
    }
    #[test]
    fn failed_conversion_leaves_file_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("file.txt");
        fs::write(&p, "原文").unwrap();
        let mut v = read(&p, "").unwrap();
        v["enc"] = json!("windows-1252");
        assert!(save(&v).is_err());
        assert_eq!(fs::read_to_string(&p).unwrap(), "原文");
    }
}
