use tracing_subscriber::{fmt, EnvFilter};

pub fn init(filter: &str) -> Result<(), Box<dyn std::error::Error>> {
    fmt()
        .with_env_filter(EnvFilter::new(filter))
        .with_target(false)
        .init();
    Ok(())
}
