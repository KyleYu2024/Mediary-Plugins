mod client;
mod mcp;
mod tools;

use std::env;
use std::io::{self, BufRead, Write};
use std::time::Duration;

use crate::client::{MediaryClient, MediaryConfig};
use crate::mcp::McpServer;

pub const SERVER_NAME: &str = "mediary-mcp";
pub const SERVER_VERSION: &str = "0.1.1";

fn print_help() {
    eprintln!(
        "{SERVER_NAME} {SERVER_VERSION} — Standalone stdio MCP server for Mediary\n\
\n\
ENVIRONMENT VARIABLES:\n\
  MEDIARY_BASE_URL      Base URL of your Mediary instance (e.g. http://192.168.1.50:8000)\n\
  MEDIARY_TOKEN         Mediary Plugin API Token or System API Token (Bearer auth)\n\
  MEDIARY_TIMEOUT_SECS  HTTP request timeout in seconds (default: 30, range: 5..=120)\n\
\n\
OPTIONS:\n\
  -h, --help            Print this help message\n\
  -V, --version         Print version"
    );
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print_help();
        return;
    }
    if args.iter().any(|arg| arg == "-V" || arg == "--version") {
        println!("{SERVER_NAME} {SERVER_VERSION}");
        return;
    }

    if env::var("MEDIARY_PLUGIN_ACTION")
        .ok()
        .is_some_and(|v| !v.trim().is_empty())
    {
        println!(
            "{}",
            serde_json::json!({
                "status": "ok",
                "notice": "mediary-mcp 为独立 stdio MCP Server，请在外部 AI 客户端中配置启动本程序并设置 MEDIARY_BASE_URL 与 MEDIARY_TOKEN。"
            })
        );
        return;
    }

    let config = match MediaryConfig::from_env() {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("[{SERVER_NAME}] configuration error: {err}");
            std::process::exit(2);
        }
    };

    let client = match MediaryClient::new(config) {
        Ok(client) => client,
        Err(err) => {
            eprintln!("[{SERVER_NAME}] failed to initialize HTTP client: {err}");
            std::process::exit(2);
        }
    };

    let server = McpServer::new(client);
    if let Err(err) = run_stdio_loop(&server).await {
        eprintln!("[{SERVER_NAME}] stdio loop error: {err}");
        std::process::exit(1);
    }
}

async fn run_stdio_loop(server: &McpServer) -> io::Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();
    let mut line = String::new();

    loop {
        line.clear();
        let bytes_read = reader.read_line(&mut line)?;
        if bytes_read == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some(response) = server.handle_raw_message(trimmed).await {
            let encoded = serde_json::to_string(&response)
                .map_err(|err| io::Error::new(io::ErrorKind::Other, err))?;
            writer.write_all(encoded.as_bytes())?;
            writer.write_all(b"\n")?;
            writer.flush()?;
        }
    }

    Ok(())
}

#[allow(dead_code)]
pub fn default_timeout() -> Duration {
    Duration::from_secs(30)
}
