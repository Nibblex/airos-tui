//! CPython's `random.Random` (AD-26, C5): its Mersenne Twister (MT19937), seeded as
//! `random.seed(n)` seeds it from an int, and the draws `airview_payload` and `--seed` make.

const N: usize = 624;
const M: usize = 397;

/// A `random.Random(seed)`, drawing what CPython's draws.
pub struct Random {
    state: [u32; N],
    index: usize,
    gauss_next: Option<f64>,
}

impl Random {
    /// `random.Random(seed)`: `init_by_array` of `|seed|` as 32-bit words, least significant
    /// first (one word, 0, for 0), so `Random::new(-5)` draws as `Random::new(5)`.
    pub fn new(seed: i64) -> Self {
        let mut rest = seed.unsigned_abs();
        let mut key = Vec::with_capacity(2);
        loop {
            key.push(rest as u32);
            rest >>= 32;
            if rest == 0 {
                break;
            }
        }
        let mut random = Random {
            state: [0; N],
            index: N,
            gauss_next: None,
        };
        random.init_by_array(&key);
        random
    }

    fn init_by_array(&mut self, key: &[u32]) {
        let mt = &mut self.state;
        mt[0] = 19_650_218;
        for i in 1..N {
            mt[i] = 1_812_433_253_u32
                .wrapping_mul(mt[i - 1] ^ (mt[i - 1] >> 30))
                .wrapping_add(i as u32);
        }
        let (mut i, mut j) = (1, 0);
        for _ in 0..N.max(key.len()) {
            let previous = mt[i - 1] ^ (mt[i - 1] >> 30);
            mt[i] = (mt[i] ^ previous.wrapping_mul(1_664_525))
                .wrapping_add(key[j])
                .wrapping_add(j as u32);
            (i, j) = (i + 1, (j + 1) % key.len());
            if i >= N {
                (mt[0], i) = (mt[N - 1], 1);
            }
        }
        for _ in 0..N - 1 {
            let previous = mt[i - 1] ^ (mt[i - 1] >> 30);
            mt[i] = (mt[i] ^ previous.wrapping_mul(1_566_083_941)).wrapping_sub(i as u32);
            i += 1;
            if i >= N {
                (mt[0], i) = (mt[N - 1], 1);
            }
        }
        mt[0] = 0x8000_0000;
    }

    /// `genrand_uint32`: the next 32 bits.
    fn next_u32(&mut self) -> u32 {
        if self.index >= N {
            let mt = &mut self.state;
            for k in 0..N {
                let y = (mt[k] & 0x8000_0000) | (mt[(k + 1) % N] & 0x7fff_ffff);
                mt[k] = mt[(k + M) % N] ^ (y >> 1) ^ if y & 1 == 1 { 0x9908_b0df } else { 0 };
            }
            self.index = 0;
        }
        let mut y = self.state[self.index];
        self.index += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^ (y >> 18)
    }

    /// `random()`: 53 bits from two draws, in [0, 1).
    pub fn random(&mut self) -> f64 {
        let (a, b) = (self.next_u32() >> 5, self.next_u32() >> 6);
        (f64::from(a) * 2_f64.powi(26) + f64::from(b)) * (1.0 / 2_f64.powi(53))
    }

    /// `getrandbits(k)`, as 32-bit words, least significant first: one draw per word, the last
    /// one shifted down to the bits left. No word for 0.
    pub fn getrandbits(&mut self, k: u32) -> Vec<u32> {
        let mut left = k;
        let mut words = Vec::with_capacity(k.div_ceil(32) as usize);
        while left > 0 {
            let word = self.next_u32();
            words.push(if left < 32 { word >> (32 - left) } else { word });
            left = left.saturating_sub(32);
        }
        words
    }

    /// `gauss(mu, sigma)`: Box-Muller from two `random()`s, keeping the second normal for the
    /// next call, as `Lib/random.py` does.
    pub fn gauss(&mut self, mu: f64, sigma: f64) -> f64 {
        let z = match self.gauss_next.take() {
            Some(z) => z,
            None => {
                let x2pi = self.random() * std::f64::consts::TAU;
                let g2rad = (-2.0 * (1.0 - self.random()).ln()).sqrt();
                self.gauss_next = Some(x2pi.sin() * g2rad);
                x2pi.cos() * g2rad
            }
        };
        mu + z * sigma
    }
}
