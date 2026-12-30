use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
struct Bucket {
    tokens: f64,
    last_refill: Instant,
}

#[derive(Debug, Clone)]
pub struct Limiter {
    buckets: Arc<RwLock<HashMap<String, Bucket>>>,
    capacity: f64,
    fill_rate: f64,
}

impl Limiter {
    pub fn new(max: u64, per_secs: u64) -> Self {
        Self {
            buckets: Arc::new(RwLock::new(HashMap::new())),
            capacity: max as f64,
            fill_rate: per_secs as f64,
        }
    }

    pub async fn check(&self, key: &str) -> Result<(), crate::error::Error> {
        let mut buckets = self.buckets.write().await;
        let now = Instant::now();
        let bucket = buckets
            .entry(key.to_string())
            .or_insert(Bucket {
                tokens: self.capacity,
                last_refill: now,
            });
        let elapsed = now.duration_since(bucket.last_refill).as_secs_f64();
        bucket.last_refill = now;
        bucket.tokens = (bucket.tokens + elapsed * self.fill_rate).min(self.capacity);
        if bucket.tokens < 1.0 {
            return Err(crate::error::Error::Limiter(
                "rate limit exceeded".to_string(),
            ));
        }
        bucket.tokens -= 1.0;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn allows_up_to_capacity() {
        let limiter = Limiter::new(3, 100);
        for _ in 0..3 {
            assert!(limiter.check("k").await.is_ok());
        }
        assert!(limiter.check("k").await.is_err());
    }

    #[tokio::test]
    async fn different_keys_are_independent() {
        let limiter = Limiter::new(1, 100);
        assert!(limiter.check("a").await.is_ok());
        assert!(limiter.check("b").await.is_ok());
        assert!(limiter.check("a").await.is_err());
    }

    #[tokio::test]
    async fn refills_over_time() {
        let limiter = Limiter::new(1, 1000);
        assert!(limiter.check("k").await.is_ok());
        assert!(limiter.check("k").await.is_err());
        tokio::time::sleep(Duration::from_millis(5)).await;
        assert!(limiter.check("k").await.is_ok());
    }
}
