//! xorshift64* — small, fast, plenty for art.

pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new(seed: u64) -> Self {
        // zero is a fixed point — remap it so seed 0 gets its own
        // face instead of silently aliasing another seed's
        Rng(if seed == 0 { u64::MAX } else { seed })
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }

    pub(crate) fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub(crate) fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.f() * (hi - lo)
    }

    pub(crate) fn u(&mut self, n: u64) -> u64 {
        // high bits only — xorshift's low bits have tiny periods
        (self.next() >> 33) % n
    }
}
