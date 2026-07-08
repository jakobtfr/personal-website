mod config;
mod contact;
mod email;
mod error;
mod routes;

use config::Config;
use tracing::info;
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();

    let config = Config::from_env()?;
    let bind_addr = config.bind_addr;
    let email_provider = email::provider_from_config(&config)?;
    let app = routes::router(email_provider, config.allowed_origin);

    let listener = tokio::net::TcpListener::bind(bind_addr).await?;
    info!(%bind_addr, "personal website api listening");

    axum::serve(listener, app).await?;

    Ok(())
}

fn init_tracing() {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("personal_website_api=info,tower_http=info"));

    fmt().with_env_filter(env_filter).init();
}
