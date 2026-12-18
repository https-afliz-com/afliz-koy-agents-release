//! The read-only Browser: what a page, feed or data response looks like to an agent. Pure parsing. Fetching the pages is
//! the host's job and isn't part of this crate.

use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;
use url::Url;

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Cookie {
    pub name: String,
    pub secure: bool,
    pub http_only: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub same_site: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Max-Age or Expires as sent; none = a session cookie
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifetime: Option<String>,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct JsonLd {
    pub valid: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// What one page looks like to a reader that doesn't run JavaScript.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub final_url: Option<String>,
    /// 0 when the page couldn't be reached at all (see `error`)
    pub status: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub content_type: String,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub headers: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cookies: Vec<Cookie>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canonical: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub robots: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub og_image: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub h1: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub json_ld: Vec<JsonLd>,
    /// hosts other than this site's that the page loads scripts, styles, fonts, images, frames or media from
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub third_party: Vec<String>,
    /// links to other pages of the same site (absolute, without #fragments)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub internal_links: Vec<String>,
    /// the readable text, shortened
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct LinkCheck {
    pub url: String,
    pub status: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Everything one run read.
#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub fetched_at: String,
    pub pages: Vec<Page>,
    /// sitemaps and robots.txt files: reachable or not, and what they list
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<Page>,
    /// internal links found on the pages that weren't read in full, with their status
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub link_checks: Vec<LinkCheck>,
    pub notes: Vec<String>,
}

impl Report {
    pub fn fetched(&self) -> usize {
        self.pages.len() + self.files.len() + self.link_checks.len()
    }
}

// ───────────────────────── extraction (pure) ─────────────────────────

pub static RE_URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"https?://[^\s<>"'()\[\]{}`]+"#).unwrap());
pub static RE_TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<title\b[^>]*>(.*?)</title>").unwrap());
pub static RE_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<(meta|link|script|img|iframe|source|video|audio|embed|object|form|a|input|track)\b([^>]*)>").unwrap());
pub static RE_ATTR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)([a-z_:][-a-z0-9_:.]*)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'=<>`]+))"#).unwrap());
pub static RE_H1: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<h1\b[^>]*>(.*?)</h1\s*>").unwrap());
pub static RE_SCRIPT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<script\b([^>]*)>(.*?)</script\s*>").unwrap());
pub static RE_STYLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<style\b[^>]*>(.*?)</style\s*>").unwrap());
pub static RE_CSS_URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)(?:url\(\s*["']?|@import\s+["'])([^"')\s]+)"#).unwrap());
pub static RE_ANY_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]*>").unwrap());
pub static RE_HIDDEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<head\b.*?</head\s*>|<!--.*?-->").unwrap());
pub static RE_SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
pub static RE_NUM_ENTITY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"&#(x[0-9a-fA-F]+|[0-9]+);").unwrap());
pub static RE_ITEM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<(item|entry)\b[^>]*>(.*?)</(item|entry)\s*>").unwrap());
pub static RE_CDATA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!\[CDATA\[(.*?)\]\]>").unwrap());

/// how much of a feed or a data response (JSON, CSV, text) the model gets — they're the data itself, so more
/// than a page's readable text
pub const DATA_CHARS: usize = 8_000;
/// the most items of one feed
pub const FEED_ITEMS: usize = 25;

/// Response headers worth showing (security, caching, robots); Set-Cookie is parsed separately.
pub const KEEP_HEADERS: &[&str] = &[
    "cache-control",
    "content-security-policy",
    "content-security-policy-report-only",
    "last-modified",
    "location",
    "permissions-policy",
    "referrer-policy",
    "server",
    "strict-transport-security",
    "x-content-type-options",
    "x-frame-options",
    "x-robots-tag",
];

/// The http(s) links written in an agent's skill, in order, without trailing punctuation.
pub fn urls_in(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for m in RE_URL.find_iter(text) {
        let u = m.as_str().trim_end_matches(['.', ',', ';', ':', '!', '?', '\'', '"', '—']);
        if Url::parse(u).is_ok() && !out.iter().any(|x| x == u) {
            out.push(u.to_string());
        }
    }
    out
}

/// One `Set-Cookie` header → the cookie's name and attributes. The value is left out on purpose.
pub fn parse_cookie(header: &str) -> Option<Cookie> {
    let mut parts = header.split(';');
    let name = parts.next()?.split('=').next()?.trim();
    if name.is_empty() {
        return None;
    }
    let mut c = Cookie { name: name.to_string(), ..Default::default() };
    for p in parts {
        let (k, v) = match p.split_once('=') {
            Some((k, v)) => (k.trim().to_ascii_lowercase(), Some(v.trim().to_string())),
            None => (p.trim().to_ascii_lowercase(), None),
        };
        match k.as_str() {
            "secure" => c.secure = true,
            "httponly" => c.http_only = true,
            "samesite" => c.same_site = v,
            "domain" => c.domain = v,
            "path" => c.path = v,
            "max-age" => c.lifetime = v.map(|s| format!("max-age {s}")),
            "expires" if c.lifetime.is_none() => c.lifetime = v.map(|s| format!("expires {s}")),
            _ => {}
        }
    }
    Some(c)
}

pub fn decode_entities(s: &str) -> String {
    let s = RE_NUM_ENTITY.replace_all(s, |c: &regex::Captures| {
        let n = &c[1];
        let code = if let Some(h) = n.strip_prefix('x') { u32::from_str_radix(h, 16).ok() } else { n.parse().ok() };
        code.and_then(char::from_u32).map(String::from).unwrap_or_default()
    });
    s.replace("&mdash;", "—").replace("&ndash;", "–").replace("&hellip;", "…").replace("&rsquo;", "’").replace("&lsquo;", "‘").replace("&ldquo;", "“").replace("&rdquo;", "”").replace("&copy;", "©").replace("&quot;", "\"").replace("&#39;", "'").replace("&apos;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ").replace("&amp;", "&")
}

pub fn clean(s: &str) -> String {
    RE_SPACE.replace_all(&decode_entities(&RE_ANY_TAG.replace_all(s, " ")), " ").trim().to_string()
}

pub fn attrs(s: &str) -> BTreeMap<String, String> {
    RE_ATTR
        .captures_iter(s)
        .map(|c| {
            let v = c.get(2).or(c.get(3)).or(c.get(4)).map(|m| m.as_str()).unwrap_or("");
            (c[1].to_ascii_lowercase(), decode_entities(v.trim()))
        })
        .collect()
}

/// "www.example.com" and "example.com" are the same site; "cdn.example.com" belongs to it too.
pub fn same_site(host: &str, site: &str) -> bool {
    let h = host.trim_start_matches("www.");
    let s = site.trim_start_matches("www.");
    h == s || h.ends_with(&format!(".{s}"))
}

pub fn shorten(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        return s.to_string();
    }
    let mut t: String = s.chars().take(n).collect();
    t.push('…');
    t
}

/// rel values of a <link> that make the browser load something
pub fn link_loads(rel: &str) -> bool {
    rel.split_whitespace().any(|r| matches!(r, "stylesheet" | "preconnect" | "dns-prefetch" | "preload" | "prefetch" | "modulepreload" | "icon" | "apple-touch-icon" | "manifest" | "mask-icon"))
}

/// Read one HTML page: SEO fields, JSON-LD, outside hosts it loads from, its internal links and its text.
pub fn extract_html(page: &mut Page, html: &str, text_chars: usize) {
    let base = Url::parse(page.final_url.as_deref().unwrap_or(&page.url)).ok();
    let site = base.as_ref().and_then(|b| b.host_str()).unwrap_or("").to_string();
    let resolve = |href: &str| -> Option<Url> {
        let href = href.trim();
        if href.is_empty() || href.starts_with('#') || href.starts_with("data:") || href.starts_with("javascript:") || href.starts_with("mailto:") || href.starts_with("tel:") {
            return None;
        }
        let u = match &base { Some(b) => b.join(href).ok()?, None => Url::parse(href).ok()? };
        matches!(u.scheme(), "http" | "https").then_some(u)
    };
    let mut third: BTreeSet<String> = BTreeSet::new();
    let mut internal: Vec<String> = vec![];
    let note_host = |u: &Url, third: &mut BTreeSet<String>| {
        if let Some(h) = u.host_str() {
            if !same_site(h, &site) {
                third.insert(h.to_string());
            }
        }
    };

    page.title = RE_TITLE.captures(html).map(|c| clean(&c[1])).filter(|t| !t.is_empty());
    page.h1 = RE_H1.captures_iter(html).map(|c| clean(&c[1])).collect();

    // tags written inside inline scripts (templates) aren't on the page: scan with script bodies blanked out
    let markup = RE_SCRIPT.replace_all(html, "<script$1></script>");
    for c in RE_TAG.captures_iter(&markup) {
        let tag = c[1].to_ascii_lowercase();
        let a = attrs(&c[2]);
        let get = |k: &str| a.get(k).map(String::as_str);
        match tag.as_str() {
            "meta" => {
                let key = get("name").or(get("property")).unwrap_or("").to_ascii_lowercase();
                let content = get("content").map(|s| s.to_string());
                match key.as_str() {
                    "description" if page.description.is_none() => page.description = content.clone(),
                    "robots" => page.robots = content.clone(),
                    "og:image" if page.og_image.is_none() => page.og_image = content.clone(),
                    _ => {}
                }
                if get("http-equiv").is_some_and(|h| h.eq_ignore_ascii_case("set-cookie")) {
                    page.cookies.extend(content.as_deref().and_then(parse_cookie));
                }
            }
            "link" => {
                let rel = get("rel").unwrap_or("").to_ascii_lowercase();
                if rel.split_whitespace().any(|r| r == "canonical") && page.canonical.is_none() {
                    page.canonical = get("href").map(|s| s.to_string());
                }
                if link_loads(&rel) {
                    if let Some(u) = get("href").and_then(&resolve) {
                        note_host(&u, &mut third);
                    }
                }
            }
            "a" => {
                if let Some(mut u) = get("href").and_then(&resolve) {
                    if u.host_str().is_some_and(|h| same_site(h, &site)) {
                        u.set_fragment(None);
                        let s = u.to_string();
                        if !internal.contains(&s) {
                            internal.push(s);
                        }
                    }
                }
            }
            _ => {
                for k in ["src", "data", "poster", "action", "href"] {
                    if tag == "form" && k != "action" {
                        continue;
                    }
                    if let Some(u) = get(k).and_then(&resolve) {
                        note_host(&u, &mut third);
                    }
                }
                if let Some(set) = get("srcset") {
                    for part in set.split(',') {
                        if let Some(u) = part.split_whitespace().next().and_then(&resolve) {
                            note_host(&u, &mut third);
                        }
                    }
                }
            }
        }
        if let Some(style) = get_style(&a) {
            for m in RE_CSS_URL.captures_iter(&style) {
                if let Some(u) = resolve(&m[1]) {
                    note_host(&u, &mut third);
                }
            }
        }
    }
    // inline CSS (@import, fonts, backgrounds) and inline scripts that load from elsewhere
    for c in RE_STYLE.captures_iter(html) {
        for m in RE_CSS_URL.captures_iter(&c[1]) {
            if let Some(u) = resolve(&m[1]) {
                note_host(&u, &mut third);
            }
        }
    }
    for c in RE_SCRIPT.captures_iter(html) {
        let a = attrs(&c[1]);
        let kind = a.get("type").map(|t| t.to_ascii_lowercase()).unwrap_or_default();
        let body = c[2].trim();
        if kind == "application/ld+json" {
            page.json_ld.push(match serde_json::from_str::<serde_json::Value>(body) {
                Ok(v) => JsonLd { valid: true, types: ld_types(&v), error: None },
                Err(e) => JsonLd { valid: false, types: vec![], error: Some(e.to_string()) },
            });
        } else if !body.is_empty() && !kind.contains("json") {
            for m in RE_URL.find_iter(body) {
                if let Ok(u) = Url::parse(m.as_str().trim_end_matches(['\\', ',', ';'])) {
                    note_host(&u, &mut third);
                }
            }
        }
    }
    page.third_party = third.into_iter().collect();
    page.internal_links = internal;

    let body = RE_HIDDEN.replace_all(html, " ");
    let body = RE_SCRIPT.replace_all(&body, " ");
    let body = RE_STYLE.replace_all(&body, " ");
    let body = Regex::new(r"(?is)<(noscript|svg|template)\b.*?</(noscript|svg|template)\s*>").unwrap().replace_all(&body, " ");
    page.text = shorten(&clean(&body), text_chars);
}

pub fn get_style(a: &BTreeMap<String, String>) -> Option<String> {
    a.get("style").filter(|s| s.contains("url(")).cloned()
}

/// The schema.org @type values of a JSON-LD block (including inside @graph).
pub fn ld_types(v: &serde_json::Value) -> Vec<String> {
    let mut out = vec![];
    let mut walk = vec![v];
    while let Some(v) = walk.pop() {
        match v {
            serde_json::Value::Array(a) => walk.extend(a.iter()),
            serde_json::Value::Object(o) => {
                match o.get("@type") {
                    Some(serde_json::Value::String(t)) => out.push(t.clone()),
                    Some(serde_json::Value::Array(ts)) => out.extend(ts.iter().filter_map(|t| t.as_str().map(String::from))),
                    _ => {}
                }
                if let Some(g) = o.get("@graph") {
                    walk.push(g);
                }
            }
            _ => {}
        }
    }
    out
}

/// Whether a body is an RSS or Atom feed.
pub fn is_feed(content_type: &str, body: &str) -> bool {
    let ct = content_type.to_ascii_lowercase();
    let head: String = body.trim_start().chars().take(600).collect::<String>().to_ascii_lowercase();
    ct.contains("rss") || ct.contains("atom") || ((ct.contains("xml") || ct.is_empty() || ct.contains("text/plain")) && (head.contains("<rss") || head.contains("<feed") || head.contains("<rdf:rdf")))
}

/// The text inside the first of these tags in a feed item (CDATA unwrapped, entities and markup removed).
pub fn feed_field(item: &str, tags: &[&str]) -> Option<String> {
    for t in tags {
        let re = Regex::new(&format!(r"(?is)<{t}\b[^>]*>(.*?)</{t}\s*>")).unwrap();
        if let Some(c) = re.captures(item) {
            let inner = RE_CDATA.replace_all(&c[1], "$1");
            // descriptions often carry escaped HTML: decode first, then drop the tags
            let v = clean(&decode_entities(&inner));
            if !v.is_empty() {
                return Some(v);
            }
        }
    }
    None
}

/// A feed as compact lines, newest first as the feed lists them: date · title — link, then a short summary.
pub fn feed_text(xml: &str, max_chars: usize) -> (Option<String>, String) {
    let channel = RE_ITEM.split(xml).next().and_then(|head| feed_field(head, &["title"]));
    let mut out = String::new();
    let mut n = 0;
    for c in RE_ITEM.captures_iter(xml).take(FEED_ITEMS) {
        let it = &c[2];
        let title = feed_field(it, &["title"]).unwrap_or_else(|| "(no title)".into());
        // Atom keeps the address in <link href>; its <id> is often only a name
        let link = feed_field(it, &["link"])
            .or_else(|| Regex::new(r#"(?is)<link\b[^>]*href\s*=\s*["']([^"']+)["']"#).unwrap().captures(it).map(|m| decode_entities(&m[1])))
            .or_else(|| feed_field(it, &["guid", "id"]));
        let date = feed_field(it, &["pubDate", "published", "updated", "dc:date"]);
        let summary = feed_field(it, &["description", "summary", "content:encoded", "content"]).map(|s| shorten(&s, 240));
        let mut line = format!("- {}{}", date.map(|d| format!("{d} · ")).unwrap_or_default(), title);
        if let Some(l) = link {
            line.push_str(&format!(" — {l}"));
        }
        if let Some(s) = summary.filter(|s| !title.starts_with(s.trim_end_matches('…'))) {
            line.push_str(&format!("\n  {s}"));
        }
        line.push('\n');
        if out.chars().count() + line.chars().count() > max_chars {
            out.push_str("- (more items left out to stay short)\n");
            break;
        }
        out.push_str(&line);
        n += 1;
    }
    if n == 0 {
        out = "This feed has no items.".into();
    }
    (channel, out.trim_end().to_string())
}

/// Fill a page from a response: status, kept headers, cookies, and the body by its content type.
pub fn read_response(page: &mut Page, status: u16, headers: &[(String, String)], body: &str, text_chars: usize) {
    page.status = status;
    for (k, v) in headers {
        let k = k.to_ascii_lowercase();
        if k == "set-cookie" {
            page.cookies.extend(parse_cookie(v));
        } else if k == "content-type" {
            page.content_type = v.clone();
        } else if KEEP_HEADERS.contains(&k.as_str()) {
            page.headers.insert(k, shorten(v, 600));
        }
    }
    let ct = page.content_type.to_ascii_lowercase();
    let looks_html = ct.is_empty() && body.trim_start().starts_with('<') && !body.trim_start().starts_with("<?xml");
    if is_feed(&ct, body) {
        let (title, items) = feed_text(body, text_chars.max(DATA_CHARS));
        page.title = title;
        page.text = items;
    } else if ct.contains("html") || looks_html {
        extract_html(page, body, text_chars);
    } else if ct.contains("json") || ct.contains("csv") {
        // public data (an API): the data is the point, so it gets more room
        page.text = shorten(body.trim(), text_chars.max(DATA_CHARS));
    } else {
        // XML (a sitemap) or plain text (robots.txt): keep the text as is, shortened
        page.text = shorten(body.trim(), text_chars);
    }
}
