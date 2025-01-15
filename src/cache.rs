//! In-memory pool state cache with TTL.
//!
//! The router doesn't need every pool's reserves on every quote — pools
//! refresh on a slower cadence than route requests. We cache decoded pool
//! state and re-fetch when the entry is older than the TTL.

use std::collections::HashMap;
use std::sync::RwLock;
use std::time::{Duration, Instant};

use solana_sdk::pubkey::Pubkey;

pub struct Cache<V: Clone> {
    ttl: Duration,
    inner: RwLock<HashMap<Pubkey, Entry<V>>>,
}

struct Entry<V> {
    value: V,
    inserted: Instant,
}

impl<V: Clone> Cache<V> {
    pub fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            inner: RwLock::new(HashMap::new()),
        }
    }

    pub fn get(&self, key: &Pubkey) -> Option<V> {
        let map = self.inner.read().ok()?;
        let entry = map.get(key)?;
        if entry.inserted.elapsed() > self.ttl {
            None
        } else {
            Some(entry.value.clone())
        }
    }

    pub fn put(&self, key: Pubkey, value: V) {
        if let Ok(mut map) = self.inner.write() {
            map.insert(
                key,
                Entry {
                    value,
                    inserted: Instant::now(),
                },
            );
        }
    }

    pub fn invalidate(&self, key: &Pubkey) {
        if let Ok(mut map) = self.inner.write() {
            map.remove(key);
        }
    }

    pub fn len(&self) -> usize {
        self.inner.read().map(|m| m.len()).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread::sleep;

    #[test]
    fn put_get_roundtrip() {
        let c: Cache<u64> = Cache::new(Duration::from_secs(60));
        let k = Pubkey::new_unique();
        c.put(k, 42);
        assert_eq!(c.get(&k), Some(42));
    }

    #[test]
    fn ttl_expires_entry() {
        let c: Cache<u64> = Cache::new(Duration::from_millis(20));
        let k = Pubkey::new_unique();
        c.put(k, 1);
        sleep(Duration::from_millis(40));
        assert_eq!(c.get(&k), None);
    }
}
