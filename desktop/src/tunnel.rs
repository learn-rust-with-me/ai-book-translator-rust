//! Managed HTTPS tunnel processes. No credentials are persisted here.
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::Path,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Provider {
    #[default]
    Ngrok,
    Cloudflare,
    Quick,
}
impl std::fmt::Display for Provider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Ngrok => "NGROK",
            Self::Cloudflare => "CLOUDFLARE NAMED",
            Self::Quick => "CLOUDFLARE QUICK (TEST)",
        })
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub provider: Provider,
    pub ngrok_url: String,
    pub cloudflare_url: String,
    pub port: String,
    pub work: String,
    pub font: String,
    pub backend: String,
    pub retry: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            provider: Provider::Ngrok,
            ngrok_url: String::new(),
            cloudflare_url: String::new(),
            port: "8765".into(),
            work: String::new(),
            font: String::new(),
            backend: String::new(),
            retry: true,
        }
    }
}
impl Config {
    pub fn load(root: &Path) -> Result<Self, String> {
        let path = root.join("desktop-settings.json");
        match fs::read(path) {
            Ok(b) => serde_json::from_slice(&b).map_err(|e| e.to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.to_string()),
        }
    }
    pub fn save(&self, root: &Path) -> Result<(), String> {
        for value in [&self.ngrok_url, &self.cloudflare_url] {
            if !value.trim().is_empty() {
                canonical_url(value)?;
            }
        }
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        let tmp = root.join(format!("desktop-settings.{}.tmp", std::process::id()));
        fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
        if let Err(e) = fs::rename(&tmp, root.join("desktop-settings.json")) {
            let _ = fs::remove_file(tmp);
            return Err(e.to_string());
        }
        Ok(())
    }
    pub fn url(&self) -> &str {
        match self.provider {
            Provider::Ngrok => &self.ngrok_url,
            Provider::Cloudflare => &self.cloudflare_url,
            Provider::Quick => "",
        }
    }
    pub fn set_url(&mut self, v: String) {
        match self.provider {
            Provider::Ngrok => self.ngrok_url = v,
            Provider::Cloudflare => self.cloudflare_url = v,
            Provider::Quick => {}
        }
    }
}
pub fn canonical_url(s: &str) -> Result<String, String> {
    let u = url::Url::parse(s.trim()).map_err(|e| e.to_string())?;
    if u.scheme() != "https"
        || u.host_str().is_none()
        || !u.username().is_empty()
        || u.password().is_some()
        || u.query().is_some()
        || u.fragment().is_some()
        || !matches!(u.path(), "/" | "/mcp")
    {
        return Err(
            "Nhập HTTPS origin hoặc URL kết thúc /mcp; không có query, fragment hoặc credentials."
                .into(),
        );
    }
    let public = match u.host() {
        Some(url::Host::Domain(h)) => {
            let h = h.trim_end_matches('.').to_ascii_lowercase();
            h.contains('.')
                && !h.ends_with(".local")
                && !h.ends_with(".internal")
                && !h.ends_with(".localhost")
                && h != "localhost"
        }
        _ => false,
    };
    if !public {
        return Err(
            "Public MCP URL phải là hostname HTTPS công khai, không phải IP hoặc hostname nội bộ."
                .into(),
        );
    }
    Ok(format!("{}/mcp", u.origin().ascii_serialization()))
}
pub fn rate_limited(s: &str) -> bool {
    let s = s.to_ascii_lowercase();
    s.contains("429")
        && (s.contains("status")
            || s.contains("http")
            || s.contains("rate")
            || s.contains("provision"))
        || s.contains("too many requests")
        || s.contains("rate limit exceeded")
}
pub fn quick_url(log: &str) -> Option<String> {
    for word in log.split_whitespace() {
        let word = word.trim_matches(|c: char| {
            matches!(c, '|' | '"' | '\'' | ',' | ';' | ')' | '(' | '[' | ']')
        });
        if let Ok(u) = url::Url::parse(word) {
            if u.scheme() == "https"
                && u.host_str()
                    .is_some_and(|h| h.ends_with(".trycloudflare.com"))
            {
                if let Ok(v) = canonical_url(word) {
                    return Some(v);
                }
            }
        }
    }
    None
}
pub fn backoff(attempt: u32) -> Duration {
    Duration::from_secs(
        5u64.saturating_mul(2u64.pow(attempt.saturating_sub(1).min(6)))
            .min(300),
    )
}
#[derive(Default)]
pub struct Manager {
    pub child: Option<Child>,
    pub attempt: u32,
    pub retry_at: Option<Instant>,
    pub started: Option<Instant>,
    pub verified: bool,
    pub log_offset: u64,
    pub discovered: Option<String>,
}
impl Manager {
    pub fn active(&self) -> bool {
        self.child.is_some() || self.retry_at.is_some()
    }
    pub fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        self.retry_at = None;
        self.started = None;
        self.verified = false;
        self.discovered = None;
    }
    pub fn start(
        &mut self,
        root: &Path,
        provider: Provider,
        port: u16,
        resource: &str,
    ) -> Result<(), String> {
        let resource = if resource.trim().is_empty() && provider != Provider::Cloudflare {
            String::new()
        } else {
            canonical_url(resource)?
        };
        let origin = resource.trim_end_matches("/mcp");
        let dir = root.join("logs");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let log = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("tunnel.log"))
            .map_err(|e| e.to_string())?;
        self.log_offset = log.metadata().map_err(|e| e.to_string())?.len();
        let err = log.try_clone().map_err(|e| e.to_string())?;
        let mut c = match provider {
            Provider::Ngrok => {
                if std::net::TcpStream::connect_timeout(
                    &std::net::SocketAddr::from(([127, 0, 0, 1], 4040)),
                    Duration::from_millis(150),
                )
                .is_ok()
                {
                    return Err("Port 4040 đang được sử dụng. Dừng ngrok cũ trước khi chạy.".into());
                }
                let mut c = Command::new("ngrok");
                c.args([
                    "http",
                    &format!("http://127.0.0.1:{port}"),
                    "--inspect=false",
                    "--log=stdout",
                    "--log-format=json",
                ]);
                if !origin.is_empty() {
                    c.args(["--url", origin]);
                }
                c
            }
            Provider::Quick => {
                let mut c = Command::new("cloudflared");
                c.args(["tunnel", "--url", &format!("http://127.0.0.1:{port}")]);
                c.env_remove("TUNNEL_TOKEN");
                c
            }
            Provider::Cloudflare => {
                let mut c = Command::new("cloudflared");
                c.args(["tunnel", "run"]);
                c
            }
        };
        // Never pass OAuth resource-server secrets to the tunnel agent.
        security_core::strip_secrets(&mut c);
        if provider == Provider::Ngrok {
            if let Ok(v) = security_core::secret("NGROK_AUTHTOKEN") {
                c.env("NGROK_AUTHTOKEN", v.as_str());
            }
        }
        if provider == Provider::Cloudflare {
            let v = security_core::secret("TUNNEL_TOKEN").map_err(|e| e.to_string())?;
            c.env("TUNNEL_TOKEN", v.as_str());
        }
        c.stdin(Stdio::null())
            .stdout(Stdio::from(log))
            .stderr(Stdio::from(err));
        self.discovered = None;
        self.child = Some(
            c.spawn()
                .map_err(|e| format!("Không thể khởi động {provider}: {e}"))?,
        );
        self.started = Some(Instant::now());
        self.retry_at = None;
        self.verified = false;
        Ok(())
    }
    pub fn log_429(&mut self, root: &Path) -> bool {
        use std::io::{Read, Seek, SeekFrom};
        let Ok(mut f) = fs::File::open(root.join("logs/tunnel.log")) else {
            return false;
        };
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        let offset = self.log_offset.min(len).max(len.saturating_sub(131072));
        if f.seek(SeekFrom::Start(offset)).is_err() {
            return false;
        }
        let mut bytes = Vec::new();
        if f.take(131072).read_to_end(&mut bytes).is_err() {
            return false;
        }
        self.log_offset = offset + bytes.len() as u64;
        let log = String::from_utf8_lossy(&bytes);
        if self.discovered.is_none() {
            self.discovered = quick_url(&log);
        }
        rate_limited(&log)
    }
    pub fn retry(&mut self, enabled: bool) -> String {
        self.stop();
        if !enabled || self.attempt >= 5 {
            return "Tunnel dừng. Kiểm tra logs/tunnel.log; thử lại hoặc chọn provider khác."
                .into();
        }
        self.attempt += 1;
        let delay = backoff(self.attempt);
        self.retry_at = Some(Instant::now() + delay);
        format!(
            "Tunnel lỗi; retry {}/5 sau {} giây. STOP để hủy hoặc chọn provider sau khi dừng.",
            self.attempt,
            delay.as_secs()
        )
    }
}
impl Drop for Manager {
    fn drop(&mut self) {
        self.stop();
    }
}
#[derive(Debug, Clone)]
pub struct Probe {
    pub local: bool,
    pub oauth: bool,
    pub pending: bool,
    pub resource: Option<String>,
    pub public: bool,
    pub discovered: Option<String>,
    pub limited: bool,
    pub detail: String,
}
// Prefer the current endpoint API; retain the old tunnel response format as fallback.
fn ngrok_url(v: &serde_json::Value, port: u16, expected: Option<&str>) -> Option<String> {
    for (collection, addr_key, url_key) in [
        ("endpoints", "upstream", "url"),
        ("tunnels", "config", "public_url"),
    ] {
        if let Some(items) = v[collection].as_array() {
            for item in items {
                let key = if collection == "endpoints" {
                    "url"
                } else {
                    "addr"
                };
                let Some(addr) = item[addr_key][key].as_str() else {
                    continue;
                };
                let a = addr.trim_end_matches('/');
                if ![
                    format!("http://127.0.0.1:{port}"),
                    format!("127.0.0.1:{port}"),
                    format!("http://localhost:{port}"),
                    format!("localhost:{port}"),
                    port.to_string(),
                ]
                .iter()
                .any(|s| s.as_str() == a)
                {
                    continue;
                }
                if let Some(raw) = item[url_key].as_str() {
                    if let Ok(url) = canonical_url(raw) {
                        if expected.map_or(true, |e| e == url.as_str()) {
                            return Some(url);
                        }
                    }
                }
            }
        }
    }
    None
}
pub async fn probe(
    port: u16,
    provider: Provider,
    expected: Option<String>,
    running: bool,
    quick: Option<String>,
) -> Probe {
    let mut p = Probe {
        local: false,
        oauth: false,
        pending: false,
        resource: None,
        public: false,
        discovered: None,
        limited: false,
        detail: "MCP local chưa phản hồi".into(),
    };
    let Ok(client) = reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .build()
    else {
        return p;
    };
    let base = format!("http://127.0.0.1:{port}");
    let Ok(r) = client.get(format!("{base}/health")).send().await else {
        return p;
    };
    if !r.status().is_success() {
        return p;
    }
    let Ok(v) = r.json::<serde_json::Value>().await else {
        return p;
    };
    if v["service"] != "ai-book-translator" || v["status"] != "ok" {
        return p;
    }
    p.oauth = v["oauth"] == true;
    p.pending = p.oauth && v["oauth_pending"] == true;
    let init = serde_json::json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"translator-diagnostics","version":env!("CARGO_PKG_VERSION")}}});
    let Ok(r) = client
        .post(format!("{base}/mcp"))
        .header("Accept", "application/json, text/event-stream")
        .json(&init)
        .send()
        .await
    else {
        return p;
    };
    if p.pending {
        p.local = r.status().as_u16() == 503;
    } else if p.oauth {
        p.local = r.status().as_u16() == 401 && r.headers().get("www-authenticate").is_some();
        if let Ok(r) = client
            .get(format!("{base}/.well-known/oauth-protected-resource/mcp"))
            .send()
            .await
        {
            if r.status().is_success() {
                if let Ok(v) = r.json::<serde_json::Value>().await {
                    p.resource = v["resource"].as_str().map(str::to_owned)
                }
            }
        }
        p.local = p.local && p.resource.is_some();
    } else if r.status().is_success() {
        p.local = r.json::<serde_json::Value>().await.is_ok_and(|v| {
            v["id"] == 1 && v["result"]["serverInfo"]["name"] == "AI Book Translator"
        });
    }
    p.detail = if p.local {
        if p.pending {
            "Local MCP: OAuth pending — mọi tool bị khóa"
        } else if p.oauth {
            "Local MCP: OAuth challenge hợp lệ"
        } else {
            "Local MCP: initialize OK (chỉ local)"
        }
    } else {
        "Local MCP: protocol/auth check thất bại"
    }
    .into();
    if !running || !p.local || !p.oauth {
        return p;
    }
    if provider == Provider::Ngrok {
        for api in ["endpoints", "tunnels"] {
            if let Ok(r) = client
                .get(format!("http://127.0.0.1:4040/api/{api}"))
                .send()
                .await
            {
                if r.status().as_u16() == 429 {
                    p.limited = true;
                    p.detail = "Ngrok agent API: HTTP 429".into();
                    return p;
                }
                if r.status().is_success() {
                    if let Ok(v) = r.json::<serde_json::Value>().await {
                        p.discovered = ngrok_url(&v, port, expected.as_deref());
                        if p.discovered.is_some() {
                            break;
                        }
                    }
                }
            }
        }
        if p.discovered.is_none() {
            p.detail = "Ngrok chưa báo URL HTTPS của port này qua API 4040".into();
            return p;
        }
    } else if provider == Provider::Quick {
        p.discovered = quick.filter(|s| expected.as_ref().map_or(true, |e| e == s));
        if p.discovered.is_none() {
            p.detail = "Cloudflare Quick chưa cấp HTTPS URL".into();
            return p;
        }
    } else {
        p.discovered = expected.clone();
    }
    if p.pending {
        p.detail = "Đã tìm URL Ngrok; chờ gắn OAuth audience".into();
        return p;
    }
    let Some(expected) = expected else { return p };
    if p.resource.as_deref() != Some(expected.as_str()) {
        p.detail = "OAuth resource không khớp URL đã chọn".into();
        return p;
    }
    let origin = expected.trim_end_matches("/mcp");
    let Ok(r) = client
        .get(format!("{origin}/health"))
        .header("ngrok-skip-browser-warning", "1")
        .send()
        .await
    else {
        p.detail = "Public health chưa truy cập được".into();
        return p;
    };
    if r.status().as_u16() == 429 {
        p.limited = true;
        p.detail = "Public health: HTTP 429".into();
        return p;
    }
    if !r.status().is_success() {
        p.detail = format!("Public health: HTTP {}", r.status());
        return p;
    }
    if !r
        .json::<serde_json::Value>()
        .await
        .is_ok_and(|v| v["service"] == "ai-book-translator" && v["oauth"] == true)
    {
        p.detail = "Public health không xác nhận OAuth".into();
        return p;
    }
    let Ok(r) = client
        .post(&expected)
        .header("Accept", "application/json, text/event-stream")
        .header("ngrok-skip-browser-warning", "1")
        .json(&init)
        .send()
        .await
    else {
        return p;
    };
    if r.status().as_u16() == 429 {
        p.limited = true;
        p.detail = "Public MCP: HTTP 429".into();
        return p;
    }
    if r.status().as_u16() != 401
        || !r
            .headers()
            .get("www-authenticate")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| {
                v.contains(&format!(
                    "{origin}/.well-known/oauth-protected-resource/mcp"
                ))
            })
    {
        p.detail = format!("Public MCP: HTTP {} hoặc thiếu OAuth challenge", r.status());
        return p;
    }
    let Ok(r) = client
        .get(format!("{origin}/.well-known/oauth-protected-resource/mcp"))
        .header("ngrok-skip-browser-warning", "1")
        .send()
        .await
    else {
        return p;
    };
    if r.status().as_u16() == 429 {
        p.limited = true;
        p.detail = "Public metadata: HTTP 429".into();
        return p;
    }
    p.public = r.status().is_success()
        && r.json::<serde_json::Value>().await.is_ok_and(|v| {
            v["resource"].as_str() == Some(expected.as_str())
                && v["authorization_servers"]
                    .as_array()
                    .is_some_and(|a| !a.is_empty())
        });
    p.detail = if p.public {
        "Public HTTPS + OAuth challenge + metadata OK (chưa thử token thật)"
    } else {
        "Public OAuth metadata không hợp lệ"
    }
    .into();
    p
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delays() {
        assert_eq!(backoff(1).as_secs(), 5);
        assert_eq!(backoff(2).as_secs(), 10);
        assert_eq!(backoff(99).as_secs(), 300);
    }
    #[test]
    fn urls() {
        assert_eq!(
            canonical_url("https://demo.ngrok-free.app").unwrap(),
            "https://demo.ngrok-free.app/mcp"
        );
        for s in [
            "http://localhost:8765",
            "https://u:p@a.test/mcp",
            "https://a.test/other",
            "https://a.test/mcp?q=1",
        ] {
            assert!(canonical_url(s).is_err());
        }
    }
    #[test]
    fn limits() {
        assert!(rate_limited(
            "quick tunnel provisioning failed with status 429"
        ));
        assert!(rate_limited("Too Many Requests"));
        assert!(!rate_limited("pid 429"));
    }
    #[test]
    fn quick_detection() {
        assert_eq!(
            quick_url("| https://sample.trycloudflare.com |"),
            Some("https://sample.trycloudflare.com/mcp".into())
        );
        assert!(quick_url("https://sample.trycloudflare.com.evil.test").is_none());
    }
    #[test]
    fn ngrok_endpoint_discovery() {
        let v = serde_json::json!({"endpoints":[{"url":"https://demo.ngrok.app","upstream":{"url":"http://127.0.0.1:8765"}}]});
        assert_eq!(
            ngrok_url(&v, 8765, None),
            Some("https://demo.ngrok.app/mcp".into())
        );
        assert!(ngrok_url(&v, 8766, None).is_none());
        assert!(ngrok_url(&v, 8765, Some("https://wrong.ngrok.app/mcp")).is_none());
    }
}
