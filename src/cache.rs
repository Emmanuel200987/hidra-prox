use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
struct CacheEntry {
    value: Vec<u8>,
    expires_at: Instant,
}

#[derive(Debug, Clone)]
pub struct Cache {
    store: Arc<RwLock<HashMap<String, CacheEntry>>>,
    ttl: Duration,
}

#[allow(dead_code)]
impl Cache {
    pub fn new(ttl_secs: u64) -> Self {
        Self {
            store: Arc::new(RwLock::new(HashMap::new())),
            ttl: Duration::from_secs(ttl_secs),
        }
    }

    pub async fn get(&self, key: &str) -> Option<Vec<u8>> {
        let store = self.store.read().await;
        let entry = store.get(key)?;
        if entry.expires_at < Instant::now() {
            return None;
        }
        Some(entry.value.clone())
    }

    pub async fn set(&self, key: &str, value: Vec<u8>) {
        let mut store = self.store.write().await;
        store.insert(
            key.to_string(),
            CacheEntry {
                value,
                expires_at: Instant::now() + self.ttl,
            },
        );
    }

    pub async fn clear(&self) {
        self.store.write().await.clear();
    }

    pub async fn len(&self) -> usize {
        self.store.read().await.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn set_and_get_returns_value() {
        let cache = Cache::new(60);
        cache.set("key", b"value".to_vec()).await;
        assert_eq!(cache.get("key").await, Some(b"value".to_vec()));
    }

    #[tokio::test]
    async fn missing_key_returns_none() {
        let cache = Cache::new(60);
        assert_eq!(cache.get("absent").await, None);
    }

    #[tokio::test]
    async fn expired_entry_returns_none() {
        let cache = Cache::new(0);
        cache.set("key", b"value".to_vec()).await;
        tokio::time::sleep(Duration::from_nanos(1)).await;
        assert_eq!(cache.get("key").await, None);
    }
}
