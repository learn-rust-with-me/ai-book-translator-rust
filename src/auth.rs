//! OAuth resource server, using an external RFC 7662 authorization server.
use anyhow::{bail, Context, Result};
use axum::{
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde_json::{json, Value};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
#[derive(Clone)]
pub struct Auth {
    pub resource: String,
    issuer: String,
    endpoint: String,
    client_id: String,
    secret: zeroize::Zeroizing<String>,
    subject: String,
    client: reqwest::Client,
    resource_file: Option<std::path::PathBuf>,
    bound: std::sync::Arc<std::sync::OnceLock<String>>,
}
fn env(k: &str) -> Result<String> {
    let v = std::env::var(k).with_context(|| format!("Missing {k}"))?;
    if v.trim().is_empty() {
        bail!("Empty {k}")
    }
    Ok(v)
}
fn https(s: &str) -> Result<url::Url> {
    let u = url::Url::parse(s)?;
    if u.scheme() != "https"
        || u.host_str().is_none()
        || !u.username().is_empty()
        || u.password().is_some()
        || u.fragment().is_some()
        || u.query().is_some()
    {
        bail!("Expected HTTPS URL without credentials, query or fragment")
    }
    Ok(u)
}
impl Auth {
    pub fn from_env() -> Result<Option<Self>> {
        if std::env::var("BOOK_AUTH_MODE").unwrap_or_else(|_| "local".into()) == "local" {
            return Ok(None);
        }
        if env("BOOK_AUTH_MODE")? != "oauth" {
            bail!("BOOK_AUTH_MODE must be local or oauth")
        }
        let resource_file =
            std::env::var_os("BOOK_OAUTH_RESOURCE_FILE").map(std::path::PathBuf::from);
        let resource = if resource_file.is_some() {
            String::new()
        } else {
            env("BOOK_PUBLIC_URL")?
        };
        if resource_file.is_none() {
            let u = https(&resource)?;
            if u.path() != "/mcp" {
                bail!("BOOK_PUBLIC_URL must end in /mcp")
            }
        }
        let issuer = env("BOOK_OAUTH_ISSUER")?;
        https(&issuer)?;
        let endpoint = env("BOOK_OAUTH_INTROSPECTION_URL")?;
        https(&endpoint)?;
        Ok(Some(Self {
            resource,
            issuer,
            endpoint,
            client_id: env("BOOK_OAUTH_CLIENT_ID")?,
            secret: security_core::secret("BOOK_OAUTH_CLIENT_SECRET")?,
            subject: env("BOOK_OAUTH_SUBJECT")?,
            resource_file,
            bound: Default::default(),
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .redirect(reqwest::redirect::Policy::none())
                .no_proxy()
                .build()?,
        }))
    }
    // A pending discovery file is local-only and never accepted as an OAuth audience.
    // All HTTP handlers must call current() and deny access while it is empty.
    pub fn current(&self) -> Option<Self> {
        let Some(path) = &self.resource_file else {
            return Some(self.clone());
        };
        let resource = String::from_utf8(security_core::bounded_read(path, 4096).ok()?)
            .ok()?
            .trim()
            .to_owned();
        let u = https(&resource).ok()?;
        if u.path() != "/mcp" {
            return None;
        }
        let pinned = self.bound.get_or_init(|| resource.clone());
        if pinned != &resource {
            return None;
        }
        let mut bound = self.clone();
        bound.resource = resource;
        Some(bound)
    }
    #[cfg(test)]
    pub(crate) fn pending_for_test(path: std::path::PathBuf) -> Self {
        Self {
            resource: String::new(),
            issuer: "https://auth.example.com".into(),
            endpoint: "https://auth.example.com/introspect".into(),
            client_id: "test".into(),
            secret: zeroize::Zeroizing::new("test".into()),
            subject: "owner".into(),
            client: reqwest::Client::new(),
            resource_file: Some(path),
            bound: Default::default(),
        }
    }
    pub fn metadata_url(&self) -> String {
        self.resource.trim_end_matches("/mcp").to_owned()
            + "/.well-known/oauth-protected-resource/mcp"
    }
    pub fn metadata(&self) -> Value {
        json!({"resource":self.resource,"authorization_servers":[self.issuer],"scopes_supported":["books:translate"],"bearer_methods_supported":["header"]})
    }
    pub fn challenge(&self) -> Response {
        let v = format!(
            "Bearer resource_metadata=\"{}\", scope=\"books:translate\"",
            self.metadata_url()
        );
        (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, v)],
            Json(json!({"error":"unauthorized"})),
        )
            .into_response()
    }
    pub async fn authorized(&self, headers: &HeaderMap) -> bool {
        if self.resource.is_empty() {
            return false;
        }
        let Some(token) = headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| {
                s.split_once(' ')
                    .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("Bearer"))
                    .map(|(_, token)| token)
            })
            .filter(|s| !s.is_empty() && s.len() <= 8192 && !s.chars().any(char::is_whitespace))
        else {
            return false;
        };
        let Ok(mut r) = self
            .client
            .post(&self.endpoint)
            .basic_auth(&self.client_id, Some(self.secret.as_str()))
            .form(&[("token", token), ("token_type_hint", "access_token")])
            .send()
            .await
        else {
            return false;
        };
        if !r.status().is_success() {
            return false;
        }
        let mut body = Vec::new();
        loop {
            match r.chunk().await {
                Ok(Some(chunk)) => {
                    if body.len().saturating_add(chunk.len()) > 65536 {
                        return false;
                    }
                    body.extend_from_slice(&chunk)
                }
                Ok(None) => break,
                Err(_) => return false,
            }
        }
        let Ok(v) = serde_json::from_slice::<Value>(&body) else {
            return false;
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        self.valid_claims(&v, now)
    }
    fn valid_claims(&self, v: &Value, now: u64) -> bool {
        let aud = &v["aud"];
        let audience = aud.as_str() == Some(self.resource.as_str())
            || aud
                .as_array()
                .is_some_and(|a| a.iter().any(|x| x.as_str() == Some(self.resource.as_str())));
        v["active"].as_bool() == Some(true)
            && v["iss"].as_str() == Some(self.issuer.as_str())
            && v["sub"].as_str() == Some(self.subject.as_str())
            && audience
            && v["exp"].as_u64().is_some_and(|e| e > now)
            && v.get("nbf")
                .map_or(true, |n| n.as_u64().is_some_and(|n| n <= now))
            && v["scope"]
                .as_str()
                .is_some_and(|s| s.split_whitespace().any(|x| x == "books:translate"))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn claims_fail_closed() {
        let a = Auth {
            resource: "https://books.example.com/mcp".into(),
            issuer: "https://auth.example.com".into(),
            endpoint: "https://auth.example.com/introspect".into(),
            client_id: "test".into(),
            secret: zeroize::Zeroizing::new("test".into()),
            subject: "owner".into(),
            resource_file: None,
            bound: Default::default(),
            client: reqwest::Client::new(),
        };
        let v = json!({"active":true,"iss":a.issuer,"sub":"owner","aud":a.resource,"exp":100,"scope":"books:translate"});
        assert!(a.valid_claims(&v, 99));
        assert!(!a.valid_claims(&v, 100));
        for k in ["active", "iss", "sub", "aud", "scope", "exp"] {
            let mut bad = v.clone();
            bad.as_object_mut().unwrap().remove(k);
            assert!(!a.valid_claims(&bad, 99));
        }
    }
}
