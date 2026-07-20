//! Детерминированный генератор случайности (SplitMix64).
//!
//! Свой, без внешних крейтов — намеренно: обновление зависимости никогда
//! не должно перестроить сад. Вся стохастика растения выводится только
//! из seed его генома.

pub struct Rng(u64);

impl Rng {
    /// Из seed генома: первые 8 байт SHA-256 содержимого.
    pub fn from_seed(seed: &[u8; 32]) -> Rng {
        Rng::from_seed_lane(seed, 0)
    }

    /// Независимая «дорожка» того же seed (0–3): рост растения и его место
    /// на полянке берут случайность из разных восьмёрок байт, не мешая друг другу.
    pub fn from_seed_lane(seed: &[u8; 32], lane: usize) -> Rng {
        let start = (lane % 4) * 8;
        Rng(u64::from_le_bytes(seed[start..start + 8].try_into().unwrap()))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Равномерно в `[0, 1)`.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Равномерно в `[lo, hi)`.
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.unit() * (hi - lo)
    }

    /// Выбор варианта — например, правила грамматики.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[(self.next_u64() % items.len() as u64) as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn детерминирован() {
        let seed = crate::genome::seed("записка");
        let a: Vec<u64> = (0..5).map(|_| Rng::from_seed(&seed).next_u64()).collect();
        assert!(a.windows(2).all(|w| w[0] == w[1]));

        let mut r1 = Rng::from_seed(&seed);
        let mut r2 = Rng::from_seed(&crate::genome::seed("другая записка"));
        assert_ne!(r1.next_u64(), r2.next_u64());
    }

    #[test]
    fn unit_в_границах() {
        let mut r = Rng::from_seed(&crate::genome::seed("границы"));
        for _ in 0..1000 {
            let u = r.unit();
            assert!((0.0..1.0).contains(&u));
        }
    }
}
