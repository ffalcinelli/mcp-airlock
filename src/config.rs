//! # Configuration
//!
//! Every option is a CLI flag and an `MCP_AIRLOCK_*` environment variable
//! (flags win). See `mcp-airlock --help`.

use clap::{Parser, ValueEnum};

/// The scheme of the `Authorization` header sent to the MCP server. The DPoP
/// proof header is sent with either.
#[derive(ValueEnum, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AuthScheme {
    /// `Authorization: Bearer <token>`, as the MCP specification requires.
    #[default]
    Bearer,
    /// `Authorization: DPoP <token>` (RFC 9449 §7.1), for servers that insist.
    Dpop,
}

/// mcp-airlock's configuration.
#[derive(Parser, Debug, Clone)]
#[command(author, version, about, long_about = None)]
pub struct Config {
    /// Remote MCP endpoint (the Streamable HTTP URL of the server)
    #[arg(
        long,
        env = "MCP_AIRLOCK_REMOTE_MCP_URL",
        help_heading = "Server Configuration"
    )]
    pub remote_mcp_url: String,

    /// Standalone SSE endpoint of legacy (2025-11-25 and earlier) servers [default: --remote-mcp-url]
    #[arg(
        long,
        env = "MCP_AIRLOCK_REMOTE_SSE_URL",
        help_heading = "Server Configuration"
    )]
    pub remote_sse_url: Option<String>,

    /// Fallback MCP-Protocol-Version, used only when a message doesn't determine its version
    #[arg(
        long,
        env = "MCP_AIRLOCK_MCP_PROTOCOL_VERSION",
        default_value = "2025-11-25",
        help_heading = "Server Configuration"
    )]
    pub mcp_protocol_version: String,

    /// Authorization header scheme; the DPoP proof header is sent either way
    #[arg(
        long,
        env = "MCP_AIRLOCK_AUTH_SCHEME",
        value_enum,
        default_value_t = AuthScheme::Bearer,
        help_heading = "Server Configuration"
    )]
    pub auth_scheme: AuthScheme,

    /// Authorization server metadata URL (skips discovery from the MCP server)
    #[arg(
        long,
        env = "MCP_AIRLOCK_OIDC_DISCOVERY_URL",
        help_heading = "OIDC Configuration"
    )]
    pub oidc_discovery_url: Option<String>,

    /// Authorization endpoint override
    #[arg(
        long,
        env = "MCP_AIRLOCK_OIDC_AUTH_URL",
        alias = "kc-auth-url",
        help_heading = "OIDC Configuration"
    )]
    pub oidc_auth_url: Option<String>,

    /// Token endpoint override
    #[arg(
        long,
        env = "MCP_AIRLOCK_OIDC_TOKEN_URL",
        alias = "kc-token-url",
        help_heading = "OIDC Configuration"
    )]
    pub oidc_token_url: Option<String>,

    /// Pushed Authorization Request (PAR) endpoint override
    #[arg(
        long,
        env = "MCP_AIRLOCK_OIDC_PAR_URL",
        alias = "kc-par-url",
        help_heading = "OIDC Configuration"
    )]
    pub oidc_par_url: Option<String>,

    /// Expected issuer of the authorization server the client ID is registered with
    #[arg(
        long,
        env = "MCP_AIRLOCK_OIDC_ISSUER",
        help_heading = "OIDC Configuration"
    )]
    pub oidc_issuer: Option<String>,

    /// Request the offline_access scope (long-lived refresh tokens) when the provider offers it
    #[arg(
        long,
        env = "MCP_AIRLOCK_OIDC_OFFLINE_ACCESS",
        help_heading = "OIDC Configuration"
    )]
    pub oidc_offline_access: bool,

    /// OIDC Client ID (a pre-registered ID, or an https URL of a Client ID Metadata Document)
    #[arg(
        long,
        env = "MCP_AIRLOCK_OIDC_CLIENT_ID",
        default_value = "mcp-airlock",
        help_heading = "OIDC Configuration"
    )]
    pub oidc_client_id: String,

    /// Loopback redirect URL for the login callback (must be registered with the provider)
    #[arg(
        long,
        env = "MCP_AIRLOCK_OIDC_REDIRECT_URL",
        default_value = "http://127.0.0.1:8082/callback",
        help_heading = "Local State"
    )]
    pub oidc_redirect_url: String,

    /// Name under which credentials are stored in the OS keychain
    #[arg(
        long,
        env = "MCP_AIRLOCK_USER_ID",
        default_value = "default_user",
        help_heading = "Local State"
    )]
    pub user_id: String,

    /// Seconds to wait for the browser login to complete before giving up
    #[arg(
        long,
        env = "MCP_AIRLOCK_AUTH_TIMEOUT_SECS",
        default_value_t = 300,
        value_parser = clap::value_parser!(u64).range(1..),
        help_heading = "Local State"
    )]
    pub auth_timeout_secs: u64,

    /// Directory containing success.html and failure.html for the auth callback
    #[arg(long, env = "MCP_AIRLOCK_TEMPLATE_DIR", help_heading = "Local State")]
    pub template_dir: Option<std::path::PathBuf>,

    /// Log level (error, warn, info, debug, trace)
    #[arg(
        long,
        env = "MCP_AIRLOCK_LOG_LEVEL",
        default_value = "info",
        help_heading = "Logging"
    )]
    pub log_level: String,

    /// Directory for logs [default: per-user state directory, e.g. ~/.local/state/mcp-airlock/logs]
    #[arg(long, env = "MCP_AIRLOCK_LOG_DIR", help_heading = "Logging")]
    pub log_dir: Option<std::path::PathBuf>,

    /// Allow plain-HTTP MCP and authorization server URLs on non-loopback hosts (insecure)
    #[arg(
        long,
        env = "MCP_AIRLOCK_ALLOW_INSECURE_HTTP",
        help_heading = "Server Configuration"
    )]
    pub allow_insecure_http: bool,
}

/// Environment variables of the endpoint overrides before they were renamed
/// (still read, with a deprecation warning), and their replacements.
pub const DEPRECATED_ENV_VARS: [(&str, &str); 3] = [
    ("MCP_AIRLOCK_KC_AUTH_URL", "MCP_AIRLOCK_OIDC_AUTH_URL"),
    ("MCP_AIRLOCK_KC_TOKEN_URL", "MCP_AIRLOCK_OIDC_TOKEN_URL"),
    ("MCP_AIRLOCK_KC_PAR_URL", "MCP_AIRLOCK_OIDC_PAR_URL"),
];

impl Config {
    /// Parses the process arguments and environment, exiting on errors.
    /// Deprecated environment variables are applied too (see
    /// [`Config::apply_deprecated_env`]).
    pub fn parse() -> Self {
        let mut config: Self = Parser::parse();
        config.apply_deprecated_env();
        config
    }

    /// Fills the endpoint overrides that are still unset from their deprecated
    /// `MCP_AIRLOCK_KC_*_URL` environment variables. [`Config::parse`] calls
    /// it; call it yourself after `try_parse_from`. Returns the deprecated
    /// variables that were used, so the caller can warn about them.
    pub fn apply_deprecated_env(&mut self) -> Vec<&'static str> {
        self.apply_deprecated_env_from(|name| std::env::var(name).ok())
    }

    fn apply_deprecated_env_from(
        &mut self,
        lookup: impl Fn(&str) -> Option<String>,
    ) -> Vec<&'static str> {
        let fields = [
            &mut self.oidc_auth_url,
            &mut self.oidc_token_url,
            &mut self.oidc_par_url,
        ];
        let mut used = Vec::new();
        for (field, (old, _)) in fields.into_iter().zip(DEPRECATED_ENV_VARS) {
            if field.is_none() {
                if let Some(value) = lookup(old) {
                    *field = Some(value);
                    used.push(old);
                }
            }
        }
        used
    }

    /// The log directory: `--log-dir`, or a private per-user directory.
    pub fn resolved_log_dir(&self) -> std::path::PathBuf {
        self.log_dir.clone().unwrap_or_else(default_log_dir)
    }
}

/// `$XDG_STATE_HOME/mcp-airlock/logs` on Linux, the local data directory on
/// macOS and Windows, and a per-user temp directory as a last resort.
pub fn default_log_dir() -> std::path::PathBuf {
    dirs::state_dir()
        .or_else(dirs::data_local_dir)
        .map(|d| d.join("mcp-airlock").join("logs"))
        .unwrap_or_else(|| std::env::temp_dir().join("mcp-airlock"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_parsing_minimal() {
        let args = vec![
            "mcp-airlock",
            "--remote-mcp-url",
            "http://mcp/rpc",
            "--remote-sse-url",
            "http://mcp/sse",
            "--oidc-discovery-url",
            "http://kc/discovery",
        ];
        let config = Config::try_parse_from(args).unwrap();
        assert_eq!(config.remote_mcp_url, "http://mcp/rpc");
        assert_eq!(
            config.oidc_discovery_url,
            Some("http://kc/discovery".to_string())
        );
        assert_eq!(config.oidc_client_id, "mcp-airlock");
        assert_eq!(config.user_id, "default_user");
        assert_eq!(config.mcp_protocol_version, "2025-11-25");
        assert_eq!(config.auth_timeout_secs, 300);
    }

    #[test]
    fn test_config_auth_timeout() {
        let base = [
            "mcp-airlock",
            "--remote-mcp-url",
            "http://mcp/rpc",
            "--remote-sse-url",
            "http://mcp/sse",
        ];
        let config =
            Config::try_parse_from(base.iter().chain(&["--auth-timeout-secs", "42"])).unwrap();
        assert_eq!(config.auth_timeout_secs, 42);

        let zero = Config::try_parse_from(base.iter().chain(&["--auth-timeout-secs", "0"]));
        assert!(zero.is_err());
    }

    #[test]
    fn test_config_parsing_full() {
        let args = vec![
            "mcp-airlock",
            "--remote-mcp-url",
            "http://mcp/rpc",
            "--remote-sse-url",
            "http://mcp/sse",
            "--oidc-auth-url",
            "http://kc/auth",
            "--oidc-token-url",
            "http://kc/token",
            "--oidc-par-url",
            "http://kc/par",
            "--oidc-client-id",
            "custom-client",
            "--user-id",
            "custom-user",
            "--oidc-redirect-url",
            "http://localhost:9999/cb",
        ];
        let config = Config::try_parse_from(args).unwrap();
        assert_eq!(config.oidc_client_id, "custom-client");
        assert_eq!(config.user_id, "custom-user");
        assert_eq!(config.oidc_redirect_url, "http://localhost:9999/cb");
        assert_eq!(config.oidc_auth_url, Some("http://kc/auth".to_string()));
        assert_eq!(config.oidc_token_url, Some("http://kc/token".to_string()));
        assert_eq!(config.oidc_par_url, Some("http://kc/par".to_string()));
    }

    #[test]
    fn test_config_deprecated_kc_flags_still_work() {
        let config = Config::try_parse_from([
            "mcp-airlock",
            "--remote-mcp-url",
            "http://mcp/rpc",
            "--kc-auth-url",
            "http://kc/auth",
            "--kc-token-url",
            "http://kc/token",
            "--kc-par-url",
            "http://kc/par",
        ])
        .unwrap();
        assert_eq!(config.oidc_auth_url, Some("http://kc/auth".to_string()));
        assert_eq!(config.oidc_token_url, Some("http://kc/token".to_string()));
        assert_eq!(config.oidc_par_url, Some("http://kc/par".to_string()));
    }

    #[test]
    fn test_config_deprecated_env_vars() {
        let mut config = Config::try_parse_from([
            "mcp-airlock",
            "--remote-mcp-url",
            "http://mcp/rpc",
            "--oidc-token-url",
            "http://new/token",
        ])
        .unwrap();
        let used = config.apply_deprecated_env_from(|name| match name {
            "MCP_AIRLOCK_KC_AUTH_URL" => Some("http://old/auth".into()),
            "MCP_AIRLOCK_KC_TOKEN_URL" => Some("http://old/token".into()),
            _ => None,
        });
        // An unset override takes the deprecated value; a set one keeps its own.
        assert_eq!(config.oidc_auth_url, Some("http://old/auth".to_string()));
        assert_eq!(config.oidc_token_url, Some("http://new/token".to_string()));
        assert_eq!(config.oidc_par_url, None);
        assert_eq!(used, vec!["MCP_AIRLOCK_KC_AUTH_URL"]);
    }

    #[test]
    fn test_config_missing_required() {
        let args = vec!["mcp-airlock"];
        let result = Config::try_parse_from(args);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().kind(),
            clap::error::ErrorKind::MissingRequiredArgument
        );
    }

    #[test]
    fn test_config_invalid_enum_value() {
        let args = vec![
            "mcp-airlock",
            "--remote-mcp-url",
            "http://mcp/rpc",
            "--remote-sse-url",
            "http://mcp/sse",
            "--auth-scheme",
            "invalid",
        ];
        let result = Config::try_parse_from(args);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().kind(),
            clap::error::ErrorKind::InvalidValue
        );
    }

    #[test]
    fn test_config_unknown_argument() {
        let args = vec![
            "mcp-airlock",
            "--remote-mcp-url",
            "http://mcp/rpc",
            "--remote-sse-url",
            "http://mcp/sse",
            "--unknown-arg",
            "value",
        ];
        let result = Config::try_parse_from(args);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().kind(),
            clap::error::ErrorKind::UnknownArgument
        );
    }

    #[test]
    fn test_config_missing_value() {
        let args = vec![
            "mcp-airlock",
            "--remote-mcp-url",
            "http://mcp/rpc",
            "--remote-sse-url",
            "http://mcp/sse",
            "--oidc-client-id", // Missing value
        ];
        let result = Config::try_parse_from(args);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().kind(),
            clap::error::ErrorKind::InvalidValue
        );
    }
}
