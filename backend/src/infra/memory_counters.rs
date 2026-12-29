//! Counters held in this process, for when Redis is down.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
    time::{Duration, Instant},
};

const MAX_KEYS: usize = 10_000;

/// Counts per key. Each count ends with its window, and the oldest one goes when space runs out.
#[derive(Clone)]
pub struct MemoryCounters {
    counts: Arc<Mutex<HashMap<String, Count>>>,
    window: Duration,
}

/// A count and the end of its window.
#[derive(Clone, Copy)]
struct Count {
    value: u64,
    ends_at: Instant,
}

impl MemoryCounters {
    /// Creates empty counters with the given window.
    pub fn new(window: Duration) -> Self {
        Self {
            counts: Arc::default(),
            window,
        }
    }

    /// Adds `amount` to a key and returns the count and the seconds left in its window.
    ///
    /// Adding 0 reads the count without storing anything.
    pub fn add(&self, key: &str, amount: u64) -> (u64, u64) {
        let now = Instant::now();
        let mut counts = self.counts.lock().unwrap_or_else(PoisonError::into_inner);
        let mut count = counts
            .get(key)
            .copied()
            .filter(|count| count.ends_at > now)
            .unwrap_or(Count {
                value: 0,
                ends_at: now + self.window,
            });
        count.value += amount;
        if amount > 0 {
            if counts.len() >= MAX_KEYS && !counts.contains_key(key) {
                make_room(&mut counts, now);
            }
            counts.insert(key.to_owned(), count);
        }
        (count.value, (count.ends_at - now).as_secs().max(1))
    }

    /// Forgets a key.
    pub fn remove(&self, key: &str) {
        self.counts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(key);
    }
}

/// Drops ended counts, or the one that ends first when none has ended.
fn make_room(counts: &mut HashMap<String, Count>, now: Instant) {
    counts.retain(|_, count| count.ends_at > now);
    if counts.len() < MAX_KEYS {
        return;
    }
    let oldest = counts
        .iter()
        .min_by_key(|(_, count)| count.ends_at)
        .map(|(key, _)| key.clone());
    if let Some(key) = oldest {
        counts.remove(&key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_end_with_their_window() {
        let counters = MemoryCounters::new(Duration::from_millis(30));
        assert_eq!(counters.add("a", 1).0, 1);
        assert_eq!(counters.add("a", 1).0, 2);
        assert_eq!(counters.add("a", 0).0, 2);
        std::thread::sleep(Duration::from_millis(40));
        assert_eq!(counters.add("a", 0).0, 0);
    }

    #[test]
    fn memory_is_bounded() {
        let counters = MemoryCounters::new(Duration::from_secs(60));
        for number in 0..MAX_KEYS + 10 {
            counters.add(&number.to_string(), 1);
        }
        assert_eq!(counters.counts.lock().unwrap().len(), MAX_KEYS);
        assert_eq!(counters.add("0", 0).0, 0);
    }
}
