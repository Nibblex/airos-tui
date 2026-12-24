//! A generator of test inputs.

/// A seeded generator of test inputs (xorshift64).
pub struct Rng(pub u64);

impl Rng {
    #[expect(
        clippy::should_implement_trait,
        reason = "it never ends, and an iterator's `next` would give an `Option`"
    )]
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    pub fn below(&mut self, end: usize) -> usize {
        (self.next() >> 8) as usize % end
    }

    pub fn pick<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.below(of.len())]
    }
}
