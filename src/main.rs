use clap::Parser;

use hidra_prox::{cli::Cli, config::Config, error::Error, proxy::run_server, telemetry};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let cli = Cli::parse();
    let config = Config::from_cli(
        cli.listen_addr,
        cli.listen_port,
        cli.upstream,
        cli.cache_ttl_secs,
        cli.rate_limit_max,
        cli.rate_limit_per_secs,
        cli.request_timeout_secs,
    )?;
    telemetry::init("info")?;
    run_server(config).await
}
