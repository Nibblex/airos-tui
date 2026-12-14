//! CPython's `random.Random` against the repository's `python3 -I` (E01-REQ-20.6): for each
//! seed, 1,000 draws of `random()`, of `getrandbits(k)` (k from 1 to 128) and of `gauss()`,
//! each from a fresh generator, bit for bit.

mod common;

use airos_tui_sim_data::port::pyrandom::Random;
use serde_json::Value;

const DRAWS: usize = 1000;

const SCRIPT: &str = r#"
import json, random, struct
def bits(x):
    return struct.unpack("<Q", struct.pack("<d", x))[0]
for line in sys.stdin:
    seed = int(line)
    r = random.Random(seed)
    floats = [bits(r.random()) for _ in range(1000)]
    r = random.Random(seed)
    words = [format(r.getrandbits(1 + i % 128), "x") for i in range(1000)]
    r = random.Random(seed)
    normals = [bits(r.gauss(i % 7 * 1.5, 0.5 + i % 3)) for i in range(1000)]
    print(json.dumps([floats, words, normals]))
"#;

/// `gauss`' arguments for the i-th draw, as the script passes them.
fn gauss_args(i: usize) -> (f64, f64) {
    ((i % 7) as f64 * 1.5, 0.5 + (i % 3) as f64)
}

#[test]
fn draws_match_cpython_bit_for_bit() {
    let seeds = [0, 7, 1 << 40, 5, -5, i64::MAX, i64::MIN];
    let input: String = seeds.iter().map(|s| format!("{s}\n")).collect();
    let output = common::python(SCRIPT, &input).unwrap();
    assert_eq!(output.lines().count(), seeds.len());
    for (&seed, line) in seeds.iter().zip(output.lines()) {
        let python: (Vec<u64>, Vec<String>, Vec<u64>) = serde_json::from_str(line).unwrap();
        let mut r = Random::new(seed);
        let floats: Vec<u64> = (0..DRAWS).map(|_| r.random().to_bits()).collect();
        assert_eq!(floats, python.0, "random(), seed {seed}");
        let mut r = Random::new(seed);
        let words: Vec<String> = (0..DRAWS)
            .map(|i| {
                let words = r.getrandbits(1 + (i % 128) as u32);
                let value = (words.iter().rev()).fold(0_u128, |n, &w| (n << 32) | u128::from(w));
                format!("{value:x}")
            })
            .collect();
        assert_eq!(words, python.1, "getrandbits(), seed {seed}");
        let mut r = Random::new(seed);
        let normals: Vec<u64> = (0..DRAWS)
            .map(|i| {
                let (mu, sigma) = gauss_args(i);
                r.gauss(mu, sigma).to_bits()
            })
            .collect();
        assert_eq!(normals, python.2, "gauss(), seed {seed}");
    }
}

#[test]
fn a_negative_seed_draws_as_its_absolute_value() {
    let (mut a, mut b) = (Random::new(-5), Random::new(5));
    for _ in 0..DRAWS {
        assert_eq!(a.random().to_bits(), b.random().to_bits());
    }
}

#[test]
fn getrandbits_gives_one_word_per_32_bits_and_none_for_zero() {
    let mut r = Random::new(1);
    assert!(r.getrandbits(0).is_empty());
    for (k, words, last_bits) in [(1, 1, 1), (32, 1, 32), (33, 2, 1), (64, 2, 32), (100, 4, 4)] {
        let drawn = r.getrandbits(k);
        assert_eq!(drawn.len(), words, "k {k}");
        assert!(u64::from(drawn[words - 1]) < 1 << last_bits, "k {k}");
    }
    // The same seed, the same words.
    let first: Value = serde_json::json!(Random::new(3).getrandbits(128));
    assert_eq!(first, serde_json::json!(Random::new(3).getrandbits(128)));
}
