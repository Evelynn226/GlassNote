//! Native link hit testing. Only the bounded HTML head is read, never rendered.
use gpui::{App, Pixels, Point};
use gpui_component::input::{EditorState, InputHitArea, RopeExt};
use regex::Regex;
use std::{io::Read, net::IpAddr, ops::Range, sync::LazyLock, time::Duration};
use ureq::unversioned::{
    resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver},
    transport::{DefaultConnector, NextTimeout},
};
use url::Url;

#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub url: String,
    pub host: String,
    pub label: String,
    span: Range<usize>,
}
#[derive(Clone, Default, Debug)]
pub struct Meta {
    pub title: String,
    pub description: String,
}

pub fn validated(s: &str) -> Option<Url> {
    let u = Url::parse(s).ok()?;
    (matches!(u.scheme(), "http" | "https")
        && u.has_host()
        && u.username().is_empty()
        && u.password().is_none()
        && s.len() <= 4096
        && !s.contains(['\\', '\r', '\n']))
    .then_some(u)
}
fn at(line: &str, pos: usize) -> Option<Link> {
    static URL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)https?://[^\s<>"'\x60，。；！？、【】「」“”‘’（）]+"#).unwrap()
    });
    let mut scan = 0;
    while let Some(m) = URL.find_at(line, scan) {
        scan = m.end();
        let prefix = &line[..m.start()];
        let mut raw = m.as_str();
        if raw.len() > 4096 {
            continue;
        }
        let mut label = String::new();
        let mut start = m.start();
        if let Some(left) = prefix
            .strip_suffix("](")
            .or_else(|| prefix.strip_suffix("](<"))
            && let Some((pre, l)) = left.rsplit_once('[')
        {
            start = pre.len();
            label = l.into();
        }
        let mut level = 0;
        for (j, ch) in raw.char_indices() {
            match ch {
                '(' => level += 1,
                ')' if level == 0 => {
                    raw = &raw[..j];
                    scan = m.start() + j + 1;
                    break;
                }
                ')' => level -= 1,
                _ => {}
            }
        }
        raw = raw.trim_end_matches(['.', ',', ';', ':', '!', '?', '}', ']']);
        if (start..m.start() + raw.len()).contains(&pos) {
            let url = validated(raw)?;
            return Some(Link {
                host: url.host_str()?.to_owned(),
                url: url.into(),
                label,
                span: start..m.start() + raw.len(),
            });
        }
    }
    None
}
pub fn hit(ed: &EditorState, p: Point<Pixels>, _: &App) -> Option<Link> {
    let h = ed.hit_test(p)?;
    let InputHitArea::Text { offset, .. } = h.area else {
        return None;
    };
    let row = h.row?;
    let rope = ed.text();
    let base = rope.line_start_offset(row);
    // Restrict work on minified JSON and data URIs.
    let lo = offset.saturating_sub(4608).max(base);
    let hi = (offset + 4608).min(rope.line_end_offset(row));
    let lo = rope.clip_offset(lo, gpui_sum_tree::Bias::Right);
    let hi = rope.clip_offset(hi, gpui_sum_tree::Bias::Left);
    if offset < lo || offset > hi || lo >= hi {
        return None;
    }
    let line = rope.slice(lo..hi).to_string();
    let caret = ed.range_to_bounds(&(offset..offset))?;
    if h.spacer || !ed.row_bounds(row)?.contains(&p) {
        return None;
    }
    let off = if p.x < caret.left() {
        line[..offset - lo].char_indices().next_back()?.0
    } else {
        offset - lo
    };
    let mut link = at(&line, off)?;
    link.span = link.span.start + lo..link.span.end + lo;
    if let Some(end) = ed.range_to_bounds(&(link.span.end..link.span.end))
        && p.y >= end.top()
        && p.x > end.left() + gpui::px(1.)
    {
        return None;
    }
    if let Some(begin) = ed.range_to_bounds(&(link.span.start..link.span.start))
        && p.y < begin.bottom()
        && p.x < begin.left()
    {
        return None;
    }
    Some(link)
}
fn public(addr: IpAddr) -> bool {
    match addr {
        IpAddr::V4(v) => {
            let [a, b, ..] = v.octets();
            !(v.is_private()
                || v.is_loopback()
                || v.is_link_local()
                || v.is_documentation()
                || a == 0
                || a >= 224
                || (a == 100 && (64..128).contains(&b))
                || (a == 192 && b == 0)
                || (a == 198 && (18..=19).contains(&b)))
        }
        IpAddr::V6(v) => {
            let [a, b, ..] = v.segments();
            (0x2000..0x4000).contains(&a)
                && a != 0x2002
                && !(a == 0x2001 && (b < 0x200 || b == 0xdb8))
        }
    }
}
#[derive(Debug)]
struct PublicOnly;
impl Resolver for PublicOnly {
    fn resolve(
        &self,
        uri: &ureq::http::Uri,
        config: &ureq::config::Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let addrs = DefaultResolver::default().resolve(uri, config, timeout)?;
        // Some system TUN proxies synthesize benchmark addresses. For HTTPS domain names only, TLS still authenticates the requested host.
        let synthetic = uri.scheme_str() == Some("https")
            && uri
                .host()
                .is_some_and(|h| h.contains('.') && h.parse::<IpAddr>().is_err());
        if addrs.iter().any(|s| {
            let benchmark = match s.ip() {
                IpAddr::V4(v) => matches!(v.octets(), [198, 18 | 19, _, _]),
                IpAddr::V6(v) => matches!(v.segments(), [0x2001, 2, 0, ..]),
            };
            !(public(s.ip()) || (synthetic && benchmark))
        }) {
            return Err(ureq::Error::HostNotFound);
        }
        Ok(addrs)
    }
}
fn clean(s: &str, limit: usize) -> String {
    s.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        .take(limit)
        .collect()
}
fn extract(s: &str) -> Meta {
    let title = Regex::new(r"(?is)<title\b[^>]*>([^<]+)")
        .unwrap()
        .captures(s)
        .map(|c| clean(&c[1], 90))
        .unwrap_or_default();
    let mut meta = Meta {
        title,
        ..Meta::default()
    };
    let attr =
        Regex::new(r#"(?i)\b(name|property|content)\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap();
    for tag in Regex::new(r"(?is)<meta\s+[^>]+>").unwrap().find_iter(s) {
        let (mut name, mut value) = ("", "");
        for a in attr.captures_iter(tag.as_str()) {
            let v = a.get(2).or(a.get(3)).unwrap().as_str();
            if a[1].eq_ignore_ascii_case("content") {
                value = v
            } else {
                name = v
            }
        }
        match name.to_lowercase().as_str() {
            "og:title" if meta.title.is_empty() => meta.title = clean(value, 90),
            "description" | "og:description" if meta.description.is_empty() => {
                meta.description = clean(value, 165)
            }
            _ => {}
        }
    }
    meta
}
pub fn fetch(url: &str) -> Option<Meta> {
    let mut url = validated(url)?;
    let host = url.domain()?;
    if !host.contains('.')
        || host.ends_with(".local")
        || url.port().is_some()
        || url.query().is_some()
    {
        return None;
    }
    url.set_fragment(None);
    let cfg = ureq::Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(7)))
        .build();
    let agent = ureq::Agent::with_parts(cfg, DefaultConnector::default(), PublicOnly);
    let mut res = agent
        .get(url.as_str())
        .header("Accept", "text/html")
        .call()
        .ok()?;
    if !res.status().is_success() || !res.body().mime_type()?.eq_ignore_ascii_case("text/html") {
        return None;
    }
    let mut buf = Vec::new();
    let mut r = res.body_mut().as_reader().take(128 * 1024);
    let mut chunk = [0; 4096];
    loop {
        let n = r.read(&mut chunk).ok()?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf[buf.len().saturating_sub(n + 8)..]
            .windows(7)
            .any(|s| s.eq_ignore_ascii_case(b"</head>"))
        {
            break;
        }
    }
    Some(extract(&String::from_utf8_lossy(&buf)))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markdown_and_text() {
        let s = "看[官网](https://example.org/a_(b))，再看 https://rust-lang.org。";
        assert_eq!(at(s, 4).unwrap().url, "https://example.org/a_(b)");
        assert_eq!(
            at(s, s.find("rust").unwrap()).unwrap().host,
            "rust-lang.org"
        );
        assert!(at(s, 0).is_none());
        assert!(at("[x](javascript:alert(1))", 1).is_none());
        assert!(validated("https://user:pw@site.com").is_none());
    }
    #[test]
    fn adjacent_and_offline_links() {
        let line = "[甲](https://example.com)[乙](https://example.org/a?q=1)";
        let link = at(line, line.find('乙').unwrap()).unwrap();
        assert_eq!(link.label, "乙");
        assert_eq!(link.url, "https://example.org/a?q=1");
        assert!(fetch(&link.url).is_none());
        for target in [
            "http://127.0.0.1",
            "http://intranet",
            "https://example.com:8443/",
        ] {
            assert!(fetch(target).is_none());
        }
    }
    #[test]
    fn private_networks() {
        for s in [
            "::1",
            "127.0.0.1",
            "169.254.169.254",
            "10.0.1.2",
            "192.168.1.1",
            "::ffff:127.0.0.1",
            "fc00::1",
        ] {
            assert!(!public(s.parse().unwrap()))
        }
    }
    #[test]
    #[ignore = "uses the public example domain"]
    fn live_preview() {
        let m = fetch("https://example.com/")
            .expect("example.com must be reachable for this optional test");
        assert!(m.title.contains("Example Domain"))
    }
    #[test]
    fn metadata() {
        let m = extract("<title>Glass &amp; Note</title><meta content='hello' name='description'>");
        assert_eq!(m.title, "Glass & Note");
        assert_eq!(m.description, "hello");
    }
}
