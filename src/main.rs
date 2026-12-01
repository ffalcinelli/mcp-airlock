use mcp_airlock::config::Config;
use std::io::IsTerminal;
use tracing::{info, warn};
use tracing_subscriber::fmt;
use tracing_subscriber::prelude::*;
use tracing_subscriber::EnvFilter;

/// How many daily log files are kept.
const LOG_FILES_KEPT: usize = 7;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut config = <Config as clap::Parser>::parse();
    let deprecated_env = config.apply_deprecated_env();

    // Log files can contain session metadata: keep the directory private.
    let log_dir = config.resolved_log_dir();
    if let Err(e) = mcp_airlock::logging::prepare_log_dir(&log_dir) {
        eprintln!("{:#}", e);
        std::process::exit(1);
    }

    // One file per day (mcp-airlock.YYYY-MM-DD.log), keeping a week of them.
    let file_appender = match tracing_appender::rolling::Builder::new()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("mcp-airlock")
        .filename_suffix("log")
        .max_log_files(LOG_FILES_KEPT)
        .build(&log_dir)
    {
        Ok(appender) => appender,
        Err(e) => {
            eprintln!("Failed to open a log file in {}: {}", log_dir.display(), e);
            std::process::exit(1);
        }
    };
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    let env_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(&config.log_level));

    // Initialize tracing with dual outputs: stderr (for human/client) and file (for debugging)
    tracing_subscriber::registry()
        .with(env_filter)
        // MCP clients usually save stderr to a file: no colour codes there.
        .with(
            fmt::layer()
                .with_ansi(std::io::stderr().is_terminal())
                .with_writer(std::io::stderr),
        )
        .with(fmt::layer().with_ansi(false).with_writer(non_blocking))
        .init();

    info!("mcp-airlock starting up (logs in {})...", log_dir.display());
    for (old, new) in mcp_airlock::config::DEPRECATED_ENV_VARS {
        if deprecated_env.contains(&old) {
            warn!("{} is deprecated; use {} instead.", old, new);
        }
    }
    info!("Configuration: {:?}", config);

    mcp_airlock::run(config, tokio::io::stdin(), tokio::io::stdout()).await
}
