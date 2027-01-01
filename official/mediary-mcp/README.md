# Mediary MCP 外部托管服务（mediary-mcp）

独立运行的 **stdio MCP Server**，复用 Mediary 现有 API（Bearer Token + Scope），宿主零改动、不新增任何 API。让未使用 Muse 的用户也可以通过 **Claude Desktop、Claude Code、Cursor、Windsurf、Cherry Studio** 等任意支持 MCP（Model Context Protocol）的 AI 客户端托管 Mediary。

## 核心能力

- **订阅列表与搜索**：列出/筛选订阅（按 TMDB ID、类型、季数、关键词、状态）、查看单订阅详情与单集入库状态、查看当日/指定日期更新剧集、触发订阅全站搜索。
- **排播与总集数回写**：回写单集排播时间（`POST /api/subscriptions/:id/schedule`）与已验证总集数冻结（`POST /api/subscriptions/:id/total-episodes`）。
- **巡查状态与日志查询**：查看仪表盘总览与入库趋势、按范围（`general` / `pt_scheduled_fetch` / `cloudhub_broadcast` / `plugin` / `flowlink` / `all`）与历史日期分页查询运行日志。
- **下载状态监控**：查看当前活动下载数、监控列表、下载历史、整理历史以及下载器（qBittorrent / Transmission）实时任务列表。

## 环境变量配置

| 变量名 | 必填 | 说明 |
| --- | --- | --- |
| `MEDIARY_BASE_URL` | 是 | Mediary 访问地址，例如 `http://192.168.1.50:8000` 或 `https://mediary.example.com` |
| `MEDIARY_TOKEN` | 是 | 认证令牌（支持插件 API Token 或系统 API Token，见下方权限说明） |
| `MEDIARY_TIMEOUT_SECS` | 否 | HTTP 超时秒数，默认 `30`（范围 `5..=120`） |

## 令牌与权限说明

Mediary 现有 API 支持两种 `MEDIARY_TOKEN` 接入模式：

1. **插件 API Token（推荐，遵循最小权限原则）**
   - 在 Mediary「插件中心」安装并启用 **Mediary MCP 外部托管服务**，勾选所需权限后复制插件 API Token。
   - 所需 Scope：
     - `dashboard:read`（仪表盘总览与活动下载数）
     - `subscriptions:read`（订阅列表、详情、当日更新剧集）
     - `subscriptions:write`（触发订阅搜索）
     - `schedule:write`（回写单集排播与冻结确认总集数，Mediary `>= 3.7.4` 支持）
     - `downloads:read`（下载列表、下载历史、整理历史）
     - `downloader:read`（下载器信息与实时种子列表）
     - `logs:read`（运行与巡查日志查询）
2. **系统 API Token（兼容 Mediary `3.6.9`–`3.7.3` 执行排播回写）**
   - Mediary `3.7.4` 起已支持通过 `schedule:write` scope 为插件令牌放行排播与总集数回写；未勾选该 scope 仍返回 `403 plugin_forbidden`。
   - 若宿主尚未升级到 `3.7.4`，可将 `MEDIARY_TOKEN` 配置为 Mediary **系统 API Token**（Mediary「设置 → 安全 → API Token」），即可同时使用全部 14 个工具。

## 获取可执行文件

### 方式一：从插件商店 / GitHub Releases 下载

从 [Mediary-Plugins Releases](https://github.com/KyleYu2024/Mediary-Plugins/releases) 下载对应运行 AI 客户端的平台包（`darwin-arm64`、`darwin-amd64`、`linux-amd64`、`linux-arm64`），解压后获得 `plugin` 可执行文件：

```bash
tar -xzf mediary-mcp-v0.1.0-darwin-arm64.tar.gz
chmod +x plugin
mv plugin /usr/local/bin/mediary-mcp
```

### 方式二：从源码编译

```bash
git clone https://github.com/KyleYu2024/Mediary-Plugins.git
cd Mediary-Plugins
cargo build --manifest-path official/Cargo.toml --release --bin mediary-mcp-plugin
# 编译产物位于 official/target/release/mediary-mcp-plugin
```

## 各 AI 客户端接入配置示例

以下示例假设可执行文件路径为 `/usr/local/bin/mediary-mcp`（请按实际路径替换）。

### 1. Claude Desktop

编辑 `~/Library/Application Support/Claude/claude_desktop_config.json`（macOS）或 `%APPDATA%\Claude\claude_desktop_config.json`（Windows）：

```json
{
  "mcpServers": {
    "mediary": {
      "command": "/usr/local/bin/mediary-mcp",
      "env": {
        "MEDIARY_BASE_URL": "http://192.168.1.50:8000",
        "MEDIARY_TOKEN": "你的_MEDIARY_TOKEN"
      }
    }
  }
}
```

### 2. Claude Code

命令行一键添加：

```bash
claude mcp add mediary \
  -e MEDIARY_BASE_URL="http://192.168.1.50:8000" \
  -e MEDIARY_TOKEN="你的_MEDIARY_TOKEN" \
  -- /usr/local/bin/mediary-mcp
```

或写入项目根目录 `.mcp.json`：

```json
{
  "mcpServers": {
    "mediary": {
      "command": "/usr/local/bin/mediary-mcp",
      "args": [],
      "env": {
        "MEDIARY_BASE_URL": "http://192.168.1.50:8000",
        "MEDIARY_TOKEN": "你的_MEDIARY_TOKEN"
      }
    }
  }
}
```

### 3. Cursor

编辑 `~/.cursor/mcp.json`（全局）或项目内 `.cursor/mcp.json`：

```json
{
  "mcpServers": {
    "mediary": {
      "command": "/usr/local/bin/mediary-mcp",
      "env": {
        "MEDIARY_BASE_URL": "http://192.168.1.50:8000",
        "MEDIARY_TOKEN": "你的_MEDIARY_TOKEN"
      }
    }
  }
}
```

### 4. Windsurf / Cherry Studio / 通用 MCP 客户端（含 GPT MCP 桥接）

在客户端的「MCP 服务器 → 添加 stdio 服务器」中填写：

- **传输类型（Transport）**：`stdio`
- **命令（Command）**：`/usr/local/bin/mediary-mcp`
- **参数（Args）**：留空
- **环境变量（Env）**：
  - `MEDIARY_BASE_URL=http://192.168.1.50:8000`
  - `MEDIARY_TOKEN=你的_MEDIARY_TOKEN`

## 工具清单（14 个）

| 工具名 | 对应 Mediary API | 所需权限 | 说明 |
| --- | --- | --- | --- |
| `mediary_health` | `GET /api/health` | 无需认证 | 检查 Mediary 连通性 |
| `mediary_dashboard_summary` | `GET /api/dashboard/summary` | `dashboard:read` | 获取订阅、站点、下载、整理与近 N 天入库总览 |
| `mediary_list_subscriptions` | `GET /api/subscriptions` | `subscriptions:read` | 列出/搜索订阅（支持 `tmdb_id`/`media_type`/`season`/`limit`/`keyword`/`state`） |
| `mediary_get_subscription_detail` | `GET /api/subscriptions/:id/detail` | `subscriptions:read` | 获取单订阅每集入库状态、下载记录与可选日志 |
| `mediary_list_airing_subscriptions` | `GET /api/plugin/subscriptions/airing` | `subscriptions:read` | 查询当日或指定日期更新的剧集订阅 |
| `mediary_search_subscription` | `POST /api/subscriptions/:id/search` | `subscriptions:write` | 触发指定订阅立即执行全站搜索 |
| `mediary_writeback_schedule` | `POST /api/subscriptions/:id/schedule` | `schedule:write`（或系统 API Token） | 回写单集排播日期/精确播出时间 |
| `mediary_writeback_total_episodes` | `POST /api/subscriptions/:id/total-episodes` | `schedule:write`（或系统 API Token） | 回写并冻结已确认的季总集数 |
| `mediary_get_logs` | `GET /api/logs` | `logs:read` | 按范围/日期/游标分页查询巡查与运行日志，支持关键词过滤 |
| `mediary_list_downloads` | `GET /api/downloads` | `downloads:read` | 查看监控中的下载任务与进度 |
| `mediary_get_active_downloads` | `GET /api/dashboard/active-downloads` | `dashboard:read` | 获取当前活动下载数量 |
| `mediary_get_download_history` | `GET /api/history/download` | `downloads:read` | 获取近期下载历史（最多 100 条） |
| `mediary_get_transfer_history` | `GET /api/history/transfer` | `downloads:read` | 获取近期整理/转移历史（最多 100 条） |
| `mediary_get_downloader_status` | `GET /api/plugin/downloader` + `/torrents` | `downloader:read` | 查看下载器配置能力与实时种子列表 |

## 快速自检

```bash
MEDIARY_BASE_URL="http://127.0.0.1:8000" MEDIARY_TOKEN="test" \
  printf '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"smoke","version":"1.0"}}}\n{"jsonrpc":"2.0","id":2,"method":"tools/list"}\n' \
  | /usr/local/bin/mediary-mcp
```

## 兼容性

- 最低 Mediary 版本：`3.6.9`（排播与总集数回写端点自 `3.6.9` 起提供；通过插件令牌 `schedule:write` 回写自 `3.7.4` 起支持）。
