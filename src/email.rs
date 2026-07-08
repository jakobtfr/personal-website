use std::sync::Arc;

use async_trait::async_trait;
use serde::Serialize;
use thiserror::Error;
use tracing::info;

use crate::{
    config::{Config, ConfigError, EmailProviderConfig},
    contact::ContactMessage,
};

#[async_trait]
pub trait EmailProvider: Send + Sync + 'static {
    async fn send_contact(&self, message: ContactMessage) -> Result<(), EmailError>;
}

#[derive(Debug, Error)]
pub enum EmailError {
    #[error("email provider request failed")]
    Request(#[source] reqwest::Error),
    #[error("email provider rejected the request with status {0}")]
    ProviderRejected(u16),
}

#[derive(Debug, Default)]
pub struct StubEmailProvider;

#[async_trait]
impl EmailProvider for StubEmailProvider {
    async fn send_contact(&self, message: ContactMessage) -> Result<(), EmailError> {
        info!(
            name_chars = message.name.chars().count(),
            email_domain = email_domain(&message.email),
            message_chars = message.message.chars().count(),
            "stub email provider accepted contact message"
        );

        Ok(())
    }
}

#[derive(Clone)]
pub struct ResendEmailProvider {
    client: reqwest::Client,
    api_key: String,
    from_email: String,
    to_email: String,
}

impl ResendEmailProvider {
    pub fn new(api_key: String, from_email: String, to_email: String) -> Self {
        Self {
            client: reqwest::Client::new(),
            api_key,
            from_email,
            to_email,
        }
    }
}

#[async_trait]
impl EmailProvider for ResendEmailProvider {
    async fn send_contact(&self, message: ContactMessage) -> Result<(), EmailError> {
        let payload = ResendEmailRequest {
            from: &self.from_email,
            to: [&self.to_email],
            subject: "New contact message from personal website",
            text: format!(
                "Name: {}\nEmail: {}\n\n{}",
                message.name, message.email, message.message
            ),
            reply_to: &message.email,
        };

        let response = self
            .client
            .post("https://api.resend.com/emails")
            .bearer_auth(&self.api_key)
            .json(&payload)
            .send()
            .await
            .map_err(EmailError::Request)?;

        if !response.status().is_success() {
            return Err(EmailError::ProviderRejected(response.status().as_u16()));
        }

        Ok(())
    }
}

#[derive(Debug, Serialize)]
struct ResendEmailRequest<'a> {
    from: &'a str,
    to: [&'a str; 1],
    subject: &'a str,
    text: String,
    #[serde(rename = "replyTo")]
    reply_to: &'a str,
}

pub fn provider_from_config(config: &Config) -> Result<Arc<dyn EmailProvider>, ConfigError> {
    match &config.email_provider {
        EmailProviderConfig::Stub => Ok(Arc::new(StubEmailProvider)),
        EmailProviderConfig::Resend {
            api_key,
            from_email,
            to_email,
        } => Ok(Arc::new(ResendEmailProvider::new(
            api_key.clone(),
            from_email.clone(),
            to_email.clone(),
        ))),
    }
}

fn email_domain(email: &str) -> &str {
    email
        .rsplit_once('@')
        .map_or("unknown", |(_, domain)| domain)
}
