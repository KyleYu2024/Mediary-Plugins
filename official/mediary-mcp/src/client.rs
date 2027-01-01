use std::env;
use std::time::Duration;

use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderValue};
use reqwest::{Client, Method, StatusCode};
use serde_json::{Value, json};
use url::Url;

const DEFAULT_TIMEOUT_SECS: u64 = 30;
const MIN_TIMEOUT_SECS: u64 = 5;
const MAX_TIMEOUT_SECS: u64 = 120;

#[derive(Debug, Clone)]
pub struct MediaryConfig {
    pub base_url: String,
    pub token: Option<String>,
    pub timeout: Duration,
}

impl MediaryConfig {
    pub fn from_env() -> Result<Self, String> {
        let raw_base_url = env::var("MEDIARY_BASE_URL").unwrap_or_default();
        let raw_token = env::var("MEDIARY_TOKEN").ok();
        let raw_timeout = env::var("MEDIARY_TIMEOUT_SECS").ok();
        Self::from_parts(&raw_base_url, raw_token.as_deref(), raw_timeout.as_deref())
    }

    pub fn from_parts(
        raw_base_url: &str,
        raw_token: Option<&str>,
        raw_timeout: Option<&str>,
    ) -> Result<Self, String> {
        let trimmed_url = raw_base_url.trim().trim_end_matches('/');
        if trimmed_url.is_empty() {
            return Err(
                "MEDIARY_BASE_URL is required (e.g. http://192.168.1.50:8000)".to_string(),
            );
        }
        let parsed = Url::parse(trimmed_url)
            .map_err(|err| format!("MEDIARY_BASE_URL is not a valid URL: {err}"))?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err("MEDIARY_BASE_URL must start with http:// or https://".to_string());
        }

        let token = raw_token
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);

        let timeout_secs = match raw_timeout.map(str::trim).filter(|value| !value.is_empty()) {
            Some(raw) => raw
                .parse::<u64>()
                .map_err(|_| "MEDIARY_TIMEOUT_SECS must be a positive integer".to_string())?
                .clamp(MIN_TIMEOUT_SECS, MAX_TIMEOUT_SECS),
            None => DEFAULT_TIMEOUT_SECS,
        };

        Ok(Self {
            base_url: trimmed_url.to_string(),
            token,
            timeout: Duration::from_secs(timeout_secs),
        })
    }
}

#[derive(Debug, Clone)]
pub struct ApiResponse {
    pub status: StatusCode,
    pub body: Value,
    pub log_before: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: Option<StatusCode>,
    pub code: Option<String>,
    pub message: String,
    pub hint: Option<String>,
}

impl ApiError {
    pub fn to_tool_payload(&self) -> Value {
        json!({
            "error": self.message,
            "status": self.status.map(|s| s.as_u16()),
            "code": self.code,
            "hint": self.hint,
        })
    }
}

#[derive(Clone)]
pub struct MediaryClient {
    http: Client,
    config: MediaryConfig,
}

impl MediaryClient {
    pub fn new(config: MediaryConfig) -> Result<Self, String> {
        let http = Client::builder()
            .timeout(config.timeout)
            .user_agent(format!(
                "{}/{}",
                crate::SERVER_NAME,
                crate::SERVER_VERSION
            ))
            .build()
            .map_err(|err| format!("failed to build HTTP client: {err}"))?;
        Ok(Self { http, config })
    }

    pub fn base_url(&self) -> &str {
        &self.config.base_url
    }

    pub async fn get_public(&self, path: &str) -> Result<ApiResponse, ApiError> {
        self.request(Method::GET, path, &[], None, false).await
    }

    pub async fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<ApiResponse, ApiError> {
        self.request(Method::GET, path, query, None, true).await
    }

    pub async fn post(
        &self,
        path: &str,
        body: Option<Value>,
    ) -> Result<ApiResponse, ApiError> {
        self.request(Method::POST, path, &[], body, true).await
    }

    async fn request(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<Value>,
        require_auth: bool,
    ) -> Result<ApiResponse, ApiError> {
        let mut headers = HeaderMap::new();
        if require_auth {
            let Some(token) = self.config.token.as_deref() else {
                return Err(ApiError {
                    status: None,
                    code: Some("missing_token".to_string()),
                    message: "MEDIARY_TOKEN is not configured".to_string(),
                    hint: Some(
                        "Set MEDIARY_TOKEN to a Mediary Plugin API Token (with required scopes) or System API Token."
                            .to_string(),
                    ),
                });
            };
            let auth_value = HeaderValue::from_str(&format!("Bearer {token}")).map_err(|_| {
                ApiError {
                    status: None,
                    code: Some("invalid_token".to_string()),
                    message: "MEDIARY_TOKEN contains invalid HTTP header characters".to_string(),
                    hint: None,
                }
            })?;
            headers.insert(AUTHORIZATION, auth_value);
        }

        let url = format!("{}{}", self.config.base_url, path);
        let mut req = self.http.request(method, &url).headers(headers);
        if !query.is_empty() {
            req = req.query(query);
        }
        if let Some(payload) = body {
            req = req
                .header(CONTENT_TYPE, "application/json")
                .json(&payload);
        }

        let resp = req.send().await.map_err(|err| ApiError {
            status: None,
            code: Some("network_error".to_string()),
            message: format!("request to {path} failed: {err}"),
            hint: Some(format!(
                "Verify MEDIARY_BASE_URL ({}) is reachable from this machine.",
                self.config.base_url
            )),
        })?;

        let status = resp.status();
        let log_before = resp
            .headers()
            .get("x-log-before")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.trim().parse::<u64>().ok());

        let text = resp.text().await.unwrap_or_default();
        let parsed_body = if text.trim().is_empty() {
            json!({})
        } else {
            serde_json::from_str::<Value>(&text).unwrap_or_else(|_| json!({ "raw": text }))
        };

        if status.is_success() {
            return Ok(ApiResponse {
                status,
                body: parsed_body,
                log_before,
            });
        }

        let code = parsed_body
            .get("code")
            .and_then(Value::as_str)
            .map(str::to_string);
        let server_error = parsed_body
            .get("error")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| format!("HTTP {}", status.as_u16()));

        let hint = match (status, code.as_deref()) {
            (StatusCode::FORBIDDEN, Some("plugin_forbidden")) => Some(
                "Mediary host guardrail rejects plugin tokens for schedule/total-episodes writeback. Configure MEDIARY_TOKEN with your Mediary System API Token (Settings -> Security -> API Token) to enable writeback."
                    .to_string(),
            ),
            (StatusCode::UNAUTHORIZED, _) => Some(
                "Check that MEDIARY_TOKEN is valid, the plugin is enabled, and required scopes are granted in Mediary Plugin Center."
                    .to_string(),
            ),
            (StatusCode::FORBIDDEN, _) => Some(
                "Grant the missing scope to this plugin in Mediary Plugin Center, or use a System API Token."
                    .to_string(),
            ),
            _ => None,
        };

        Err(ApiError {
            status: Some(status),
            code,
            message: server_error,
            hint,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_trims_trailing_slash_and_clamps_timeout() {
        let cfg = MediaryConfig::from_parts(
            " http://127.0.0.1:8000/// ",
            Some("  tok-123  "),
            Some("999"),
        )
        .expect("valid config");
        assert_eq!(cfg.base_url, "http://127.0.0.1:8000");
        assert_eq!(cfg.token.as_deref(), Some("tok-123"));
        assert_eq!(cfg.timeout, Duration::from_secs(MAX_TIMEOUT_SECS));
    }

    #[test]
    fn config_rejects_empty_or_non_http_url() {
        assert!(MediaryConfig::from_parts("", None, None).is_err());
        assert!(MediaryConfig::from_parts("ftp://example.com", None, None).is_err());
    }
}
