use crate::cache::Cache;
use crate::config::Config;
use crate::limiter::Limiter;

pub async fn run(config: &Config) {
    run_cache_test(config).await;
    run_rate_limit_test(config).await;
}

async fn run_cache_test(config: &Config) {
    let cache = Cache::new(config.cache_ttl_secs);
    cache.set("test-key", b"cached-value".to_vec()).await;
    let got = cache.get("test-key").await;
    match got {
        Some(v) => println!("Cache HIT test: {}", String::from_utf8_lossy(&v)),
        None => println!("Cache HIT test: MISS (unexpected)"),
    }
    let missing = cache.get("absent-key").await;
    if missing.is_none() {
        println!("Cache MISS test: MISS (correct)");
    } else {
        println!("Cache MISS test: HIT (unexpected)");
    }
}

async fn run_rate_limit_test(config: &Config) {
    let limiter = Limiter::new(config.rate_limit_max, config.rate_limit_per_secs);
    let mut allowed = 0u64;
    let mut denied = 0u64;
    for _ in 0..(config.rate_limit_max + 2) {
        if limiter.check("test-ip").await.is_ok() {
            allowed += 1;
        } else {
            denied += 1;
        }
    }
    println!(
        "Rate limit test: allowed={} denied={} (limit={})",
        allowed, denied, config.rate_limit_max
    );
}
