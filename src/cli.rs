use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "hidra-prox", about = "HTTP reverse proxy with cache and rate limiting")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    #[arg(long, default_value = "127.0.0.1")]
    pub listen_addr: String,

    #[arg(short = 'p', long, default_value = "8080")]
    pub listen_port: u16,

    #[arg(long)]
    pub upstream: Option<String>,

    #[arg(long, default_value = "60")]
    pub cache_ttl_secs: u64,

    #[arg(long, default_value = "100")]
    pub rate_limit_max: u64,

    #[arg(long, default_value = "60")]
    pub rate_limit_per_secs: u64,

    #[arg(long, default_value = "30")]
    pub request_timeout_secs: u64,
}

#[derive(Debug, clap::Subcommand)]
pub enum Commands {
    Start,
    Upstream,
    Test,
    Config,
    Exit,
}
