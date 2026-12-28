use serde::{Deserialize, Serialize};

/// The linear congruential generator used by Turbo Pascal.
#[derive(Clone, Serialize, Deserialize)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng(seed)
    }
    /// `Random(limit)` of the original: a number in `0..limit`. The original
    /// takes a 16-bit limit, so larger ones wrap around, and zero gives zero.
    pub fn next(&mut self, limit: i32) -> i32 {
        self.0 = self.0.wrapping_mul(134_775_813).wrapping_add(1);
        ((self.0 as u64 * (limit as u16) as u64) >> 32) as i32
    }
    /// The same without the cut, for the limits 1993 cannot take.
    pub fn next_large(&mut self, limit: i32) -> i32 {
        self.0 = self.0.wrapping_mul(134_775_813).wrapping_add(1);
        ((self.0 as u64 * limit.max(0) as u64) >> 32) as i32
    }
}
