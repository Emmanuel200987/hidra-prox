use crate::config::Config;
use crate::error::AppError;
use crate::limiter::Limiter;
use crate::proxy;
use crate::test_runner;
use crate::upstream;
use std::io::Write;
use std::path::Path;

const CONFIG_FILE: &str = "hidra-prox.toml";

pub async fn run() -> Result<(), AppError> {
    let mut config = Config::load(Path::new(CONFIG_FILE))?;

    loop {
        print_menu();
        print!("Select option: ");
        let _ = std::io::stdout().flush();
        let choice = read_line_async().await;
        match choice.trim() {
            "1" => {
                println!("Starting proxy on {}:{} ...", config.listen_addr, config.listen_port);
                println!("Press Ctrl+C to stop and return to menu.");
                let result = proxy::run_server(config.clone()).await;
                if let Err(e) = result {
                    println!("Proxy stopped: {e}");
                }
            }
            "2" => {
                println!("Starting upstream on 127.0.0.1:9001 ...");
                println!("Press Ctrl+C to stop and return to menu.");
                upstream::run().await;
            }
            "3" => {
                test_runner::run(&config).await;
            }
            "4" => {
                run_rate_limit_check(&config).await;
            }
            "5" => {
                config = configure_interactive(config)?;
                config.save(Path::new(CONFIG_FILE))?;
                println!("Configuration saved to {CONFIG_FILE}");
            }
            "6" => {
                std::process::exit(0);
            }
            _ => {
                println!("Invalid option");
            }
        }
        println!();
    }
}

pub fn configure_interactive(mut config: Config) -> Result<Config, AppError> {
    print!("Listen address [{}]: ", config.listen_addr);
    let _ = std::io::stdout().flush();
    let val = read_line_sync();
    if !val.is_empty() {
        config.listen_addr = val;
    }

    print!("Listen port [{}]: ", config.listen_port);
    let _ = std::io::stdout().flush();
    let val = read_line_sync();
    if !val.is_empty() {
        config.listen_port = val.parse()?;
    }

    print!("Upstream URL [{}]: ", config.upstream);
    let _ = std::io::stdout().flush();
    let val = read_line_sync();
    if !val.is_empty() {
        config.upstream = val;
    }

    print!("Cache TTL seconds [{}]: ", config.cache_ttl_secs);
    let _ = std::io::stdout().flush();
    let val = read_line_sync();
    if !val.is_empty() {
        config.cache_ttl_secs = val.parse()?;
    }

    print!("Rate limit max [{}]: ", config.rate_limit_max);
    let _ = std::io::stdout().flush();
    let val = read_line_sync();
    if !val.is_empty() {
        config.rate_limit_max = val.parse()?;
    }

    print!("Rate limit per seconds [{}]: ", config.rate_limit_per_secs);
    let _ = std::io::stdout().flush();
    let val = read_line_sync();
    if !val.is_empty() {
        config.rate_limit_per_secs = val.parse()?;
    }

    print!("Request timeout seconds [{}]: ", config.request_timeout_secs);
    let _ = std::io::stdout().flush();
    let val = read_line_sync();
    if !val.is_empty() {
        config.request_timeout_secs = val.parse()?;
    }

    Ok(config)
}

fn print_menu() {
    println!("========================================");
    println!("       HIDRA-PROX CONTROL MENU");
    println!("========================================");
    println!("1. Start proxy");
    println!("2. Start upstream");
    println!("3. Run cache MISS/HIT test");
    println!("4. Check rate limiting");
    println!("5. Configure settings");
    println!("6. Exit");
    println!("----------------------------------------");
}

async fn read_line_async() -> String {
    tokio::task::spawn_blocking(|| {
        let mut s = String::new();
        std::io::stdin().read_line(&mut s).unwrap();
        s
    })
    .await
    .unwrap()
}

fn read_line_sync() -> String {
    let mut s = String::new();
    std::io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

async fn run_rate_limit_check(config: &Config) {
    let limiter = Limiter::new(config.rate_limit_max, config.rate_limit_per_secs);
    let mut allowed = 0u64;
    let mut denied = 0u64;
    for _ in 0..(config.rate_limit_max + 2) {
        if limiter.check("check-ip").await.is_ok() {
            allowed += 1;
        } else {
            denied += 1;
        }
    }
    println!("Rate limit check: allowed={} denied={}", allowed, denied);
}
