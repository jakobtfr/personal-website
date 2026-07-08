use std::{env, net::SocketAddr};

use axum::http::HeaderValue;
use thiserror::Error;

const DEFAULT_BIND_ADDR: &str = "127.0.0.1:3001";

pub struct Config {
    pub bind_addr: SocketAddr,
    pub allowed_origin: Option<HeaderValue>,
    pub email_provider: EmailProviderConfig,
}

pub enum EmailProviderConfig {
    Stub,
    Resend {
        api_key: String,
        from_email: String,
        to_email: String,
    },
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("BIND_ADDR must be a socket address")]
    InvalidBindAddr(#[source] std::net::AddrParseError),
    #[error("ALLOWED_ORIGIN must be a valid HTTP header value")]
    InvalidAllowedOrigin(#[source] axum::http::header::InvalidHeaderValue),
    #[error("{0} is required")]
    MissingEnv(&'static str),
    #[error("EMAIL_PROVIDER must be either stub or resend")]
    UnsupportedEmailProvider,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let bind_addr = env::var("BIND_ADDR")
            .unwrap_or_else(|_| DEFAULT_BIND_ADDR.to_owned())
            .parse()
            .map_err(ConfigError::InvalidBindAddr)?;

        let allowed_origin = optional_env("ALLOWED_ORIGIN")
            .map(|origin| HeaderValue::from_str(&origin))
            .transpose()
            .map_err(ConfigError::InvalidAllowedOrigin)?;

        if allowed_origin.is_none() && is_production_env() {
            return Err(ConfigError::MissingEnv("ALLOWED_ORIGIN"));
        }

        let email_provider = match env::var("EMAIL_PROVIDER")
            .unwrap_or_else(|_| "stub".to_owned())
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "stub" => EmailProviderConfig::Stub,
            "resend" => EmailProviderConfig::Resend {
                api_key: required_env("RESEND_API_KEY")?,
                from_email: required_env("CONTACT_FROM_EMAIL")?,
                to_email: required_env("CONTACT_TO_EMAIL")?,
            },
            _ => return Err(ConfigError::UnsupportedEmailProvider),
        };

        Ok(Self {
            bind_addr,
            allowed_origin,
            email_provider,
        })
    }
}

fn optional_env(name: &str) -> Option<String> {
    env::var(name)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn required_env(name: &'static str) -> Result<String, ConfigError> {
    optional_env(name).ok_or(ConfigError::MissingEnv(name))
}

fn is_production_env() -> bool {
    ["APP_ENV", "RUST_ENV", "ENVIRONMENT", "NODE_ENV"]
        .iter()
        .filter_map(|name| env::var(name).ok())
        .any(|value| value.trim().eq_ignore_ascii_case("production"))
}
