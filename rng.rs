//! Маленький генератор случайных чисел (xorshift64*), чтобы не зависеть от внешних библиотек.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// Фиксированное зерно: удобно для тестов, партии повторяются.
    pub fn new(seed: u64) -> Rng {
        let mut r = Rng { state: (seed ^ 0x9E37_79B9_7F4A_7C15) | 1 };
        for _ in 0..4 {
            r.next_u64();
        }
        r
    }

    /// Зерно из текущего времени и адреса в памяти: каждая партия получается другой.
    pub fn from_entropy() -> Rng {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x1234_5678);
        let marker = 0u8;
        let addr = &marker as *const u8 as u64;
        let count = COUNTER.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
        Rng::new(nanos ^ addr.rotate_left(32) ^ count ^ ((std::process::id() as u64) << 17))
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Случайное число от 0 до n-1 (n > 0).
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }
}
