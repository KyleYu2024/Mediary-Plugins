use serde_json::{Map, Value, json};

use crate::client::{ApiError, MediaryClient};

const VALID_LOG_SCOPES: &[&str] = &[
    "general",
    "cloudhub_broadcast",
    "pt_scheduled_fetch",
    "plugin",
    "flowlink",
    "all",
];

pub struct ToolOutcome {
    pub payload: Value,
    pub is_error: bool,
}

impl ToolOutcome {
    fn ok(payload: Value) -> Self {
        Self {
            payload,
            is_error: false,
        }
    }

    fn err(message: impl Into<String>) -> Self {
        Self {
            payload: json!({ "error": message.into() }),
            is_error: true,
        }
    }

    fn from_api_error(err: ApiError) -> Self {
        Self {
            payload: err.to_tool_payload(),
            is_error: true,
        }
    }
}

pub fn tool_definitions() -> Vec<Value> {
    vec![
        tool_def(
            "mediary_health",
            "Check Mediary server connectivity via GET /api/health (no auth required).",
            json!({
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }),
            true,
            false,
            true,
        ),
        tool_def(
            "mediary_dashboard_summary",
            "Get Mediary dashboard overview (active/total subscriptions, sites, active downloads, transfer stats, and 7-day/N-day admission trends). Requires scope dashboard:read.",
            json!({
                "type": "object",
                "properties": {
                    "days": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": 90,
                        "description": "Optional trend window in days (e.g. 7, 14, 30)."
                    }
                },
                "additionalProperties": false
            }),
            true,
            false,
            true,
        ),
        tool_def(
            "mediary_list_subscriptions",
            "List or search Mediary subscriptions via GET /api/subscriptions. Supports server-side tmdb_id/media_type/season/limit filters plus optional client-side keyword and state filters. Requires scope subscriptions:read.",
            json!({
                "type": "object",
                "properties": {
                    "tmdb_id": {
                        "type": "integer",
                        "minimum": 1,
                        "description": "Filter by exact TMDB ID."
                    },
                    "media_type": {
                        "type": "string",
                        "enum": ["movie", "tv"],
                        "description": "Filter by media type."
                    },
                    "season": {
                        "type": "integer",
                        "minimum": 1,
                        "description": "Filter by season number (TV)."
                    },
                    "limit": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": 1000,
                        "description": "Maximum number of subscriptions to fetch from Mediary (1..=1000)."
                    },
                    "keyword": {
                        "type": "string",
                        "description": "Optional case-insensitive keyword filter applied to subscription name, original_name, or tmdb_id."
                    },
                    "state": {
                        "type": "string",
                        "enum": ["active", "paused", "completed"],
                        "description": "Optional client-side filter by subscription state."
                    }
                },
                "additionalProperties": false
            }),
            true,
            false,
            true,
        ),
        tool_def(
            "mediary_get_subscription_detail",
            "Get detailed episode availability, download records, and optional subscription logs for a subscription via GET /api/subscriptions/{id}/detail. Requires scope subscriptions:read.",
            json!({
                "type": "object",
                "required": ["subscription_id"],
                "properties": {
                    "subscription_id": {
                        "type": "integer",
                        "minimum": 1,
                        "description": "Mediary subscription ID."
                    },
                    "include_logs": {
                        "type": "boolean",
                        "default": false,
                        "description": "Include per-subscription patrol/search logs."
                    }
                },
                "additionalProperties": false
            }),
            true,
            false,
            true,
        ),
        tool_def(
            "mediary_list_airing_subscriptions",
            "List TV subscriptions airing on a given date (defaults to today in Mediary timezone) via GET /api/plugin/subscriptions/airing. Requires scope subscriptions:read.",
            json!({
                "type": "object",
                "properties": {
                    "date": {
                        "type": "string",
                        "description": "Optional date in YYYY-MM-DD format (defaults to today)."
                    }
                },
                "additionalProperties": false
            }),
            true,
            false,
            true,
        ),
        tool_def(
            "mediary_search_subscription",
            "Trigger an immediate full search for a subscription via POST /api/subscriptions/{id}/search. Requires scope subscriptions:write.",
            json!({
                "type": "object",
                "required": ["subscription_id"],
                "properties": {
                    "subscription_id": {
                        "type": "integer",
                        "minimum": 1,
                        "description": "Mediary subscription ID to search."
                    }
                },
                "additionalProperties": false
            }),
            false,
            false,
            false,
        ),
        tool_def(
            "mediary_writeback_schedule",
            "Write back an episode air schedule via POST /api/subscriptions/{id}/schedule. Provide air_date (YYYY-MM-DD) and/or air_at (RFC3339). Note: Mediary host guardrail requires System API Token (not a plugin token).",
            json!({
                "type": "object",
                "required": ["subscription_id", "episode_number", "source", "confidence"],
                "properties": {
                    "subscription_id": {
                        "type": "integer",
                        "minimum": 1,
                        "description": "Target TV subscription ID."
                    },
                    "episode_number": {
                        "type": "integer",
                        "minimum": 1,
                        "description": "Target episode number within the season."
                    },
                    "air_date": {
                        "type": "string",
                        "description": "Air date in YYYY-MM-DD format (Beijing date)."
                    },
                    "air_at": {
                        "type": "string",
                        "description": "Optional exact air timestamp in RFC3339 / ISO-8601 format (e.g. 2026-12-20T20:00:00+08:00)."
                    },
                    "source": {
                        "type": "string",
                        "maxLength": 64,
                        "description": "Source identifier for audit trail (e.g. claude-mcp, official-weibo)."
                    },
                    "confidence": {
                        "oneOf": [
                            { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                            { "type": "string", "enum": ["low", "medium", "high"] }
                        ],
                        "description": "Confidence score in [0.0, 1.0] or label (low, medium, high)."
                    },
                    "platform": {
                        "type": "string",
                        "maxLength": 32,
                        "description": "Optional streaming/broadcast platform (e.g. bilibili, iqiyi, tencent)."
                    },
                    "source_url": {
                        "type": "string",
                        "description": "Optional reference URL (http:// or https://)."
                    }
                },
                "additionalProperties": false
            }),
            false,
            false,
            true,
        ),
        tool_def(
            "mediary_writeback_total_episodes",
            "Write back and freeze confirmed total episodes for a TV subscription via POST /api/subscriptions/{id}/total-episodes. Note: Mediary host guardrail requires System API Token (not a plugin token).",
            json!({
                "type": "object",
                "required": ["subscription_id", "total_episodes", "source", "confidence"],
                "properties": {
                    "subscription_id": {
                        "type": "integer",
                        "minimum": 1,
                        "description": "Target TV subscription ID."
                    },
                    "total_episodes": {
                        "type": "integer",
                        "minimum": 1,
                        "description": "Confirmed total episode count for the season."
                    },
                    "source": {
                        "type": "string",
                        "maxLength": 64,
                        "description": "Source identifier for audit trail."
                    },
                    "confidence": {
                        "oneOf": [
                            { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                            { "type": "string", "enum": ["low", "medium", "high"] }
                        ],
                        "description": "Confidence score in [0.0, 1.0] or label (low, medium, high)."
                    },
                    "source_url": {
                        "type": "string",
                        "description": "Optional reference URL (http:// or https://)."
                    },
                    "reason": {
                        "type": "string",
                        "description": "Optional explanation of how total_episodes was verified."
                    },
                    "force": {
                        "type": "boolean",
                        "default": false,
                        "description": "Override a user's manual expected_episodes setting and freeze it."
                    }
                },
                "additionalProperties": false
            }),
            false,
            false,
            true,
        ),
        tool_def(
            "mediary_get_logs",
            "Query Mediary runtime and patrol logs via GET /api/logs. Supports scope filtering, historical date/before pagination, and optional substring filtering. Requires scope logs:read.",
            json!({
                "type": "object",
                "properties": {
                    "limit": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": 800,
                        "default": 200,
                        "description": "Maximum log lines to retrieve (1..=800, default 200)."
                    },
                    "scope": {
                        "type": "string",
                        "enum": ["general", "cloudhub_broadcast", "pt_scheduled_fetch", "plugin", "flowlink", "all"],
                        "default": "all",
                        "description": "Log scope to inspect."
                    },
                    "date": {
                        "type": "string",
                        "description": "Optional historical log date in YYYY-MM-DD format."
                    },
                    "before": {
                        "type": "integer",
                        "minimum": 0,
                        "description": "Optional byte offset cursor returned by previous call's next_before for older lines."
                    },
                    "contains": {
                        "type": "string",
                        "description": "Optional case-insensitive substring filter applied to returned log lines."
                    }
                },
                "additionalProperties": false
            }),
            true,
            false,
            true,
        ),
        tool_def(
            "mediary_list_downloads",
            "List active and monitored downloads via GET /api/downloads. Requires scope downloads:read.",
            json!({
                "type": "object",
                "properties": {
                    "q": {
                        "type": "string",
                        "description": "Optional keyword to filter downloads."
                    }
                },
                "additionalProperties": false
            }),
            true,
            false,
            true,
        ),
        tool_def(
            "mediary_get_active_downloads",
            "Get count of currently active downloads via GET /api/dashboard/active-downloads. Requires scope dashboard:read.",
            json!({
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }),
            true,
            false,
            true,
        ),
        tool_def(
            "mediary_get_download_history",
            "Get recent download history via GET /api/history/download (up to 100 items). Requires scope downloads:read.",
            json!({
                "type": "object",
                "properties": {
                    "limit": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": 100,
                        "default": 50,
                        "description": "Maximum number of history records to return (1..=100, default 50)."
                    }
                },
                "additionalProperties": false
            }),
            true,
            false,
            true,
        ),
        tool_def(
            "mediary_get_transfer_history",
            "Get recent organize/transfer history via GET /api/history/transfer. Requires scope downloads:read.",
            json!({
                "type": "object",
                "properties": {
                    "limit": {
                        "type": "integer",
                        "minimum": 1,
                        "maximum": 100,
                        "default": 50,
                        "description": "Maximum number of transfer records to return (1..=100, default 50)."
                    }
                },
                "additionalProperties": false
            }),
            true,
            false,
            true,
        ),
        tool_def(
            "mediary_get_downloader_status",
            "Inspect configured downloaders (qBittorrent / Transmission) and live torrent list via GET /api/plugin/downloader and GET /api/plugin/downloader/torrents. Requires scope downloader:read.",
            json!({
                "type": "object",
                "properties": {
                    "include_torrents": {
                        "type": "boolean",
                        "default": true,
                        "description": "Whether to also fetch the live torrent list from the downloader."
                    },
                    "downloader": {
                        "type": "string",
                        "enum": ["qbittorrent", "transmission"],
                        "description": "Optional downloader filter for the torrent list."
                    }
                },
                "additionalProperties": false
            }),
            true,
            false,
            true,
        ),
    ]
}

fn tool_def(
    name: &str,
    description: &str,
    input_schema: Value,
    read_only: bool,
    destructive: bool,
    idempotent: bool,
) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": input_schema,
        "annotations": {
            "readOnlyHint": read_only,
            "destructiveHint": destructive,
            "idempotentHint": idempotent,
            "openWorldHint": true
        }
    })
}

pub async fn call_tool(client: &MediaryClient, name: &str, args: &Value) -> ToolOutcome {
    let Some(obj) = args.as_object() else {
        return ToolOutcome::err("Tool arguments must be a JSON object");
    };

    match name {
        "mediary_health" => handle_health(client).await,
        "mediary_dashboard_summary" => handle_dashboard_summary(client, obj).await,
        "mediary_list_subscriptions" => handle_list_subscriptions(client, obj).await,
        "mediary_get_subscription_detail" => handle_get_subscription_detail(client, obj).await,
        "mediary_list_airing_subscriptions" => handle_list_airing_subscriptions(client, obj).await,
        "mediary_search_subscription" => handle_search_subscription(client, obj).await,
        "mediary_writeback_schedule" => handle_writeback_schedule(client, obj).await,
        "mediary_writeback_total_episodes" => handle_writeback_total_episodes(client, obj).await,
        "mediary_get_logs" => handle_get_logs(client, obj).await,
        "mediary_list_downloads" => handle_list_downloads(client, obj).await,
        "mediary_get_active_downloads" => handle_get_active_downloads(client).await,
        "mediary_get_download_history" => handle_get_download_history(client, obj).await,
        "mediary_get_transfer_history" => handle_get_transfer_history(client, obj).await,
        "mediary_get_downloader_status" => handle_get_downloader_status(client, obj).await,
        other => ToolOutcome::err(format!("Unknown tool: {other}")),
    }
}

async fn handle_health(client: &MediaryClient) -> ToolOutcome {
    match client.get_public("/api/health").await {
        Ok(resp) => ToolOutcome::ok(json!({
            "base_url": client.base_url(),
            "health": resp.body
        })),
        Err(err) => ToolOutcome::from_api_error(err),
    }
}

async fn handle_dashboard_summary(
    client: &MediaryClient,
    args: &Map<String, Value>,
) -> ToolOutcome {
    let mut query = Vec::new();
    if let Some(days) = optional_positive_i64(args, "days") {
        match days {
            Ok(val) => query.push(("days", val.to_string())),
            Err(msg) => return ToolOutcome::err(msg),
        }
    }
    match client.get("/api/dashboard/summary", &query).await {
        Ok(resp) => ToolOutcome::ok(resp.body),
        Err(err) => ToolOutcome::from_api_error(err),
    }
}

async fn handle_list_subscriptions(
    client: &MediaryClient,
    args: &Map<String, Value>,
) -> ToolOutcome {
    let mut query = Vec::new();
    if let Some(res) = optional_positive_i64(args, "tmdb_id") {
        match res {
            Ok(v) => query.push(("tmdb_id", v.to_string())),
            Err(msg) => return ToolOutcome::err(msg),
        }
    }
    if let Some(media_type) = optional_non_empty_str(args, "media_type") {
        let lower = media_type.to_ascii_lowercase();
        if !matches!(lower.as_str(), "movie" | "tv") {
            return ToolOutcome::err("media_type must be 'movie' or 'tv'");
        }
        query.push(("media_type", lower));
    }
    if let Some(res) = optional_positive_i64(args, "season") {
        match res {
            Ok(v) => query.push(("season", v.to_string())),
            Err(msg) => return ToolOutcome::err(msg),
        }
    }
    if let Some(res) = optional_positive_i64(args, "limit") {
        match res {
            Ok(v) if (1..=1000).contains(&v) => query.push(("limit", v.to_string())),
            Ok(_) => return ToolOutcome::err("limit must be between 1 and 1000"),
            Err(msg) => return ToolOutcome::err(msg),
        }
    }

    let keyword = optional_non_empty_str(args, "keyword").map(|s| s.to_ascii_lowercase());
    let state_filter = optional_non_empty_str(args, "state").map(|s| s.to_ascii_lowercase());

    match client.get("/api/subscriptions", &query).await {
        Ok(resp) => {
            if let Some(items) = resp.body.as_array() {
                let filtered: Vec<Value> = items
                    .iter()
                    .filter(|item| {
                        let state_ok = match state_filter.as_deref() {
                            Some(expected) => item
                                .get("state")
                                .and_then(Value::as_str)
                                .is_some_and(|s| s.eq_ignore_ascii_case(expected)),
                            None => true,
                        };
                        let keyword_ok = match keyword.as_deref() {
                            Some(kw) => {
                                let name_hit = item
                                    .get("name")
                                    .and_then(Value::as_str)
                                    .is_some_and(|s| s.to_ascii_lowercase().contains(kw));
                                let orig_hit = item
                                    .get("original_name")
                                    .and_then(Value::as_str)
                                    .is_some_and(|s| s.to_ascii_lowercase().contains(kw));
                                let tmdb_hit = item
                                    .get("tmdb_id")
                                    .and_then(Value::as_i64)
                                    .is_some_and(|id| id.to_string() == kw);
                                name_hit || orig_hit || tmdb_hit
                            }
                            None => true,
                        };
                        state_ok && keyword_ok
                    })
                    .cloned()
                    .collect();
                ToolOutcome::ok(json!({
                    "count": filtered.len(),
                    "total_fetched": items.len(),
                    "items": filtered
                }))
            } else {
                ToolOutcome::ok(resp.body)
            }
        }
        Err(err) => ToolOutcome::from_api_error(err),
    }
}

async fn handle_get_subscription_detail(
    client: &MediaryClient,
    args: &Map<String, Value>,
) -> ToolOutcome {
    let sub_id = match require_positive_i64(args, "subscription_id") {
        Ok(v) => v,
        Err(msg) => return ToolOutcome::err(msg),
    };
    let mut query = Vec::new();
    if let Some(include_logs) = args.get("include_logs").and_then(Value::as_bool) {
        query.push(("include_logs", include_logs.to_string()));
    }
    let path = format!("/api/subscriptions/{sub_id}/detail");
    match client.get(&path, &query).await {
        Ok(resp) => ToolOutcome::ok(resp.body),
        Err(err) => ToolOutcome::from_api_error(err),
    }
}

async fn handle_list_airing_subscriptions(
    client: &MediaryClient,
    args: &Map<String, Value>,
) -> ToolOutcome {
    let mut query = Vec::new();
    if let Some(date) = optional_non_empty_str(args, "date") {
        query.push(("date", date.to_string()));
    }
    match client.get("/api/plugin/subscriptions/airing", &query).await {
        Ok(resp) => ToolOutcome::ok(resp.body),
        Err(err) => ToolOutcome::from_api_error(err),
    }
}

async fn handle_search_subscription(
    client: &MediaryClient,
    args: &Map<String, Value>,
) -> ToolOutcome {
    let sub_id = match require_positive_i64(args, "subscription_id") {
        Ok(v) => v,
        Err(msg) => return ToolOutcome::err(msg),
    };
    let path = format!("/api/subscriptions/{sub_id}/search");
    match client.post(&path, None).await {
        Ok(resp) => ToolOutcome::ok(json!({
            "subscription_id": sub_id,
            "status": resp.status.as_u16(),
            "result": resp.body
        })),
        Err(err) => ToolOutcome::from_api_error(err),
    }
}

async fn handle_writeback_schedule(
    client: &MediaryClient,
    args: &Map<String, Value>,
) -> ToolOutcome {
    let sub_id = match require_positive_i64(args, "subscription_id") {
        Ok(v) => v,
        Err(msg) => return ToolOutcome::err(msg),
    };
    let episode_number = match require_positive_i64(args, "episode_number") {
        Ok(v) => v,
        Err(msg) => return ToolOutcome::err(msg),
    };
    let source = match require_non_empty_str(args, "source") {
        Ok(v) => v,
        Err(msg) => return ToolOutcome::err(msg),
    };
    let confidence = match validate_confidence(args.get("confidence")) {
        Ok(v) => v,
        Err(msg) => return ToolOutcome::err(msg),
    };
    let air_date = optional_non_empty_str(args, "air_date");
    let air_at = optional_non_empty_str(args, "air_at");
    if air_date.is_none() && air_at.is_none() {
        return ToolOutcome::err("At least one of air_date (YYYY-MM-DD) or air_at (RFC3339) is required");
    }

    let mut body = Map::new();
    body.insert("subscription_id".to_string(), json!(sub_id));
    body.insert("episode_number".to_string(), json!(episode_number));
    body.insert("source".to_string(), json!(source));
    body.insert("confidence".to_string(), confidence);
    if let Some(val) = air_date {
        body.insert("air_date".to_string(), json!(val));
    }
    if let Some(val) = air_at {
        body.insert("air_at".to_string(), json!(val));
    }
    if let Some(val) = optional_non_empty_str(args, "platform") {
        body.insert("platform".to_string(), json!(val));
    }
    if let Some(val) = optional_non_empty_str(args, "source_url") {
        body.insert("source_url".to_string(), json!(val));
    }

    let path = format!("/api/subscriptions/{sub_id}/schedule");
    match client.post(&path, Some(Value::Object(body))).await {
        Ok(resp) => ToolOutcome::ok(resp.body),
        Err(err) => ToolOutcome::from_api_error(err),
    }
}

async fn handle_writeback_total_episodes(
    client: &MediaryClient,
    args: &Map<String, Value>,
) -> ToolOutcome {
    let sub_id = match require_positive_i64(args, "subscription_id") {
        Ok(v) => v,
        Err(msg) => return ToolOutcome::err(msg),
    };
    let total_episodes = match require_positive_i64(args, "total_episodes") {
        Ok(v) => v,
        Err(msg) => return ToolOutcome::err(msg),
    };
    let source = match require_non_empty_str(args, "source") {
        Ok(v) => v,
        Err(msg) => return ToolOutcome::err(msg),
    };
    let confidence = match validate_confidence(args.get("confidence")) {
        Ok(v) => v,
        Err(msg) => return ToolOutcome::err(msg),
    };

    let mut body = Map::new();
    body.insert("subscription_id".to_string(), json!(sub_id));
    body.insert("total_episodes".to_string(), json!(total_episodes));
    body.insert("source".to_string(), json!(source));
    body.insert("confidence".to_string(), confidence);
    if let Some(val) = optional_non_empty_str(args, "source_url") {
        body.insert("source_url".to_string(), json!(val));
    }
    if let Some(val) = optional_non_empty_str(args, "reason") {
        body.insert("reason".to_string(), json!(val));
    }
    if let Some(force) = args.get("force").and_then(Value::as_bool) {
        body.insert("force".to_string(), json!(force));
    }

    let path = format!("/api/subscriptions/{sub_id}/total-episodes");
    match client.post(&path, Some(Value::Object(body))).await {
        Ok(resp) => ToolOutcome::ok(resp.body),
        Err(err) => ToolOutcome::from_api_error(err),
    }
}

async fn handle_get_logs(client: &MediaryClient, args: &Map<String, Value>) -> ToolOutcome {
    let mut query = Vec::new();
    let limit = match optional_positive_i64(args, "limit") {
        Some(Ok(v)) if (1..=800).contains(&v) => v,
        Some(Ok(_)) => return ToolOutcome::err("limit must be between 1 and 800"),
        Some(Err(msg)) => return ToolOutcome::err(msg),
        None => 200,
    };
    query.push(("limit", limit.to_string()));

    if let Some(scope) = optional_non_empty_str(args, "scope") {
        if !VALID_LOG_SCOPES.contains(&scope) {
            return ToolOutcome::err(format!(
                "scope must be one of: {}",
                VALID_LOG_SCOPES.join(", ")
            ));
        }
        query.push(("scope", scope.to_string()));
    }
    if let Some(date) = optional_non_empty_str(args, "date") {
        query.push(("date", date.to_string()));
    }
    if let Some(before) = args.get("before") {
        let Some(val) = before.as_u64() else {
            return ToolOutcome::err("before must be a non-negative integer");
        };
        query.push(("before", val.to_string()));
    }

    let contains = optional_non_empty_str(args, "contains").map(|s| s.to_ascii_lowercase());

    match client.get("/api/logs", &query).await {
        Ok(resp) => {
            let lines = resp
                .body
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .filter(|line| match contains.as_deref() {
                    Some(needle) => line.to_ascii_lowercase().contains(needle),
                    None => true,
                })
                .collect::<Vec<_>>();
            ToolOutcome::ok(json!({
                "count": lines.len(),
                "next_before": resp.log_before,
                "lines": lines
            }))
        }
        Err(err) => ToolOutcome::from_api_error(err),
    }
}

async fn handle_list_downloads(client: &MediaryClient, args: &Map<String, Value>) -> ToolOutcome {
    let mut query = Vec::new();
    if let Some(q) = optional_non_empty_str(args, "q") {
        query.push(("q", q.to_string()));
    }
    match client.get("/api/downloads", &query).await {
        Ok(resp) => {
            if let Some(items) = resp.body.as_array() {
                ToolOutcome::ok(json!({
                    "count": items.len(),
                    "items": items
                }))
            } else {
                ToolOutcome::ok(resp.body)
            }
        }
        Err(err) => ToolOutcome::from_api_error(err),
    }
}

async fn handle_get_active_downloads(client: &MediaryClient) -> ToolOutcome {
    match client.get("/api/dashboard/active-downloads", &[]).await {
        Ok(resp) => ToolOutcome::ok(resp.body),
        Err(err) => ToolOutcome::from_api_error(err),
    }
}

async fn handle_get_download_history(
    client: &MediaryClient,
    args: &Map<String, Value>,
) -> ToolOutcome {
    let limit = match optional_positive_i64(args, "limit") {
        Some(Ok(v)) if (1..=100).contains(&v) => v as usize,
        Some(Ok(_)) => return ToolOutcome::err("limit must be between 1 and 100"),
        Some(Err(msg)) => return ToolOutcome::err(msg),
        None => 50,
    };
    match client.get("/api/history/download", &[]).await {
        Ok(resp) => {
            if let Some(items) = resp.body.as_array() {
                let sliced: Vec<Value> = items.iter().take(limit).cloned().collect();
                ToolOutcome::ok(json!({
                    "count": sliced.len(),
                    "total_available": items.len(),
                    "items": sliced
                }))
            } else {
                ToolOutcome::ok(resp.body)
            }
        }
        Err(err) => ToolOutcome::from_api_error(err),
    }
}

async fn handle_get_transfer_history(
    client: &MediaryClient,
    args: &Map<String, Value>,
) -> ToolOutcome {
    let limit = match optional_positive_i64(args, "limit") {
        Some(Ok(v)) if (1..=100).contains(&v) => v,
        Some(Ok(_)) => return ToolOutcome::err("limit must be between 1 and 100"),
        Some(Err(msg)) => return ToolOutcome::err(msg),
        None => 50,
    };
    let query = vec![("limit", limit.to_string())];
    match client.get("/api/history/transfer", &query).await {
        Ok(resp) => {
            if let Some(items) = resp.body.as_array() {
                ToolOutcome::ok(json!({
                    "count": items.len(),
                    "items": items
                }))
            } else {
                ToolOutcome::ok(resp.body)
            }
        }
        Err(err) => ToolOutcome::from_api_error(err),
    }
}

async fn handle_get_downloader_status(
    client: &MediaryClient,
    args: &Map<String, Value>,
) -> ToolOutcome {
    let include_torrents = args
        .get("include_torrents")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let downloader = optional_non_empty_str(args, "downloader");
    if let Some(dl) = downloader
        && !matches!(dl, "qbittorrent" | "transmission")
    {
        return ToolOutcome::err("downloader must be 'qbittorrent' or 'transmission'");
    }

    let info = match client.get("/api/plugin/downloader", &[]).await {
        Ok(resp) => resp.body,
        Err(err) => return ToolOutcome::from_api_error(err),
    };

    if !include_torrents {
        return ToolOutcome::ok(json!({
            "downloader": info
        }));
    }

    let mut query = Vec::new();
    if let Some(dl) = downloader {
        query.push(("downloader", dl.to_string()));
    }
    match client.get("/api/plugin/downloader/torrents", &query).await {
        Ok(torrents_resp) => ToolOutcome::ok(json!({
            "downloader": info,
            "torrents": torrents_resp.body
        })),
        Err(err) => ToolOutcome::ok(json!({
            "downloader": info,
            "torrents_error": err.to_tool_payload()
        })),
    }
}

fn require_positive_i64(args: &Map<String, Value>, key: &str) -> Result<i64, String> {
    match args.get(key).and_then(Value::as_i64) {
        Some(v) if v > 0 => Ok(v),
        _ => Err(format!("{key} must be a positive integer")),
    }
}

fn optional_positive_i64(args: &Map<String, Value>, key: &str) -> Option<Result<i64, String>> {
    let val = args.get(key)?;
    if val.is_null() {
        return None;
    }
    match val.as_i64() {
        Some(v) if v > 0 => Some(Ok(v)),
        _ => Some(Err(format!("{key} must be a positive integer"))),
    }
}

fn require_non_empty_str<'a>(args: &'a Map<String, Value>, key: &str) -> Result<&'a str, String> {
    optional_non_empty_str(args, key).ok_or_else(|| format!("{key} must be a non-empty string"))
}

fn optional_non_empty_str<'a>(args: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn validate_confidence(raw: Option<&Value>) -> Result<Value, String> {
    let Some(value) = raw else {
        return Err("confidence is required (number in 0.0..=1.0 or low/medium/high)".to_string());
    };
    if let Some(score) = value.as_f64() {
        if score.is_finite() && (0.0..=1.0).contains(&score) {
            return Ok(json!(score));
        }
        return Err("confidence number must be between 0.0 and 1.0".to_string());
    }
    if let Some(label) = value.as_str() {
        let lower = label.trim().to_ascii_lowercase();
        if matches!(lower.as_str(), "low" | "medium" | "high") {
            return Ok(json!(lower));
        }
        return Err("confidence string must be low, medium, or high".to_string());
    }
    Err("confidence must be a number (0.0..=1.0) or string (low/medium/high)".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::MediaryConfig;
    use axum::{
        Json, Router,
        extract::{Path, Query},
        http::{HeaderMap, StatusCode},
        response::IntoResponse,
        routing::{get, post},
    };
    use std::collections::HashMap;

    async fn spawn_mock_mediary() -> String {
        let app = Router::new()
            .route("/api/health", get(|| async { Json(json!({"status": "ok"})) }))
            .route(
                "/api/subscriptions",
                get(|headers: HeaderMap, Query(q): Query<HashMap<String, String>>| async move {
                    if headers.get("authorization").and_then(|v| v.to_str().ok())
                        != Some("Bearer secret-token")
                    {
                        return (
                            StatusCode::UNAUTHORIZED,
                            Json(json!({"error": "Token 无效"})),
                        )
                            .into_response();
                    }
                    let mut items = vec![
                        json!({"id": 1, "name": "庆余年", "media_type": "tv", "tmdb_id": 91001, "state": "active"}),
                        json!({"id": 2, "name": "流浪地球2", "media_type": "movie", "tmdb_id": 842675, "state": "completed"}),
                    ];
                    if let Some(mt) = q.get("media_type") {
                        items.retain(|i| i["media_type"] == mt.as_str());
                    }
                    Json(Value::Array(items)).into_response()
                }),
            )
            .route(
                "/api/subscriptions/:id/schedule",
                post(|headers: HeaderMap, Path(id): Path<i64>, Json(body): Json<Value>| async move {
                    if headers.get("authorization").and_then(|v| v.to_str().ok())
                        == Some("Bearer plugin-token")
                    {
                        return (
                            StatusCode::FORBIDDEN,
                            Json(json!({
                                "code": "plugin_forbidden",
                                "error": "插件令牌无权回写订阅排播"
                            })),
                        )
                            .into_response();
                    }
                    Json(json!({
                        "subscription_id": id,
                        "episode_number": body["episode_number"],
                        "air_date": body["air_date"],
                        "applied_to_gate": true
                    }))
                    .into_response()
                }),
            )
            .route(
                "/api/logs",
                get(|| async {
                    let mut headers = HeaderMap::new();
                    headers.insert("x-log-before", "12345".parse().unwrap());
                    (
                        headers,
                        Json(json!([
                            "2026-12-31 INFO patrol ok",
                            "2026-12-31 ERROR site timeout"
                        ])),
                    )
                }),
            );

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind mock server");
        let addr = listener.local_addr().expect("local addr");
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("serve mock");
        });
        format!("http://{addr}")
    }

    #[tokio::test]
    async fn list_subscriptions_supports_keyword_and_state_filters() {
        let base_url = spawn_mock_mediary().await;
        let client = MediaryClient::new(
            MediaryConfig::from_parts(&base_url, Some("secret-token"), Some("5")).unwrap(),
        )
        .unwrap();

        let outcome = call_tool(
            &client,
            "mediary_list_subscriptions",
            &json!({ "keyword": "庆余年", "state": "active" }),
        )
        .await;
        assert!(!outcome.is_error);
        assert_eq!(outcome.payload["count"], 1);
        assert_eq!(outcome.payload["items"][0]["id"], 1);
    }

    #[tokio::test]
    async fn writeback_schedule_surfaces_plugin_forbidden_hint_and_succeeds_with_system_token() {
        let base_url = spawn_mock_mediary().await;

        let plugin_client = MediaryClient::new(
            MediaryConfig::from_parts(&base_url, Some("plugin-token"), Some("5")).unwrap(),
        )
        .unwrap();
        let forbidden = call_tool(
            &plugin_client,
            "mediary_writeback_schedule",
            &json!({
                "subscription_id": 1,
                "episode_number": 12,
                "air_date": "2027-01-05",
                "source": "claude-mcp",
                "confidence": "high"
            }),
        )
        .await;
        assert!(forbidden.is_error);
        assert_eq!(forbidden.payload["code"], "plugin_forbidden");
        assert!(
            forbidden.payload["hint"]
                .as_str()
                .unwrap_or_default()
                .contains("System API Token")
        );

        let sys_client = MediaryClient::new(
            MediaryConfig::from_parts(&base_url, Some("secret-token"), Some("5")).unwrap(),
        )
        .unwrap();
        let ok = call_tool(
            &sys_client,
            "mediary_writeback_schedule",
            &json!({
                "subscription_id": 1,
                "episode_number": 12,
                "air_date": "2027-01-05",
                "source": "claude-mcp",
                "confidence": 0.95
            }),
        )
        .await;
        assert!(!ok.is_error);
        assert_eq!(ok.payload["applied_to_gate"], true);
    }

    #[tokio::test]
    async fn get_logs_returns_pagination_cursor_and_applies_contains_filter() {
        let base_url = spawn_mock_mediary().await;
        let client = MediaryClient::new(
            MediaryConfig::from_parts(&base_url, Some("secret-token"), Some("5")).unwrap(),
        )
        .unwrap();

        let outcome = call_tool(&client, "mediary_get_logs", &json!({ "contains": "error" })).await;
        assert!(!outcome.is_error);
        assert_eq!(outcome.payload["next_before"], 12345);
        assert_eq!(outcome.payload["count"], 1);
        assert!(
            outcome.payload["lines"][0]
                .as_str()
                .unwrap()
                .contains("site timeout")
        );
    }
}
