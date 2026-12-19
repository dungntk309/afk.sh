//! Python Random with integer or string seed. randrange consumes a variable number of
//! words, even for a one-element population. Never replace it with modulo.
/// init_genrand(19650218), the start of every init_by_array.
const GENRAND: [u32; 624] = {
    let mut s = [0u32; 624];
    s[0] = 19650218;
    let mut i = 1;
    while i < 624 {
        let x = s[i - 1];
        s[i] = (x ^ (x >> 30)).wrapping_mul(1812433253).wrapping_add(i as u32);
        i += 1;
    }
    s
};

pub struct Random {
    state: [u32; 624],
    cursor: usize,
    twisted: usize,
}
impl Random {
    pub fn new(seed: u64) -> Self {
        let words = [seed as u32, (seed >> 32) as u32];
        let len = if words[1] == 0 { 1 } else { 2 };
        Self::from_words(&words[..len])
    }
    pub fn text(seed: &str) -> Self {
        use sha2::{Digest, Sha512};
        // Random.seed(version=2) uses int.from_bytes(utf8 + sha512(utf8)).
        let bytes = seed.as_bytes();
        let mut data = bytes.to_vec();
        data.extend(Sha512::digest(bytes));
        let mut words: Vec<u32> = data
            .rchunks(4)
            .map(|chunk| chunk.iter().fold(0, |v, &b| v << 8 | b as u32))
            .collect();
        while words.len() > 1 && words.last() == Some(&0) {
            words.pop();
        }
        Self::from_words(&words)
    }
    fn from_words(words: &[u32]) -> Self {
        let len = words.len();
        let mut s = GENRAND;
        let mix = |x: u32, k: u32| (x ^ (x >> 30)).wrapping_mul(k);
        let mut i = 1;
        let mut k = 0;
        for _ in 0..624.max(len) {
            s[i] = (s[i] ^ mix(s[i - 1], 1664525))
                .wrapping_add(words[k])
                .wrapping_add(k as u32);
            k += 1;
            if k == len {
                k = 0;
            }
            i += 1;
            if i == 624 {
                s[0] = s[623];
                i = 1;
            }
        }
        for _ in 0..623 {
            s[i] = (s[i] ^ mix(s[i - 1], 1566083941)).wrapping_sub(i as u32);
            i += 1;
            if i == 624 {
                s[0] = s[623];
                i = 1;
            }
        }
        s[0] = 1 << 31;
        Self {
            state: s,
            cursor: 624,
            twisted: 624,
        }
    }
    fn word(&mut self) -> u32 {
        if self.cursor == 624 {
            self.cursor = 0;
            self.twisted = 0;
        }
        // The in-place twist is sequential, so twisting only the words read so
        // far gives the same stream. Most seeded draws use a handful of words.
        while self.twisted <= self.cursor {
            let (s, i) = (&mut self.state, self.twisted);
            let y = (s[i] & 0x80000000) | (s[(i + 1) % 624] & 0x7fffffff);
            s[i] = s[(i + 397) % 624] ^ (y >> 1) ^ if y & 1 == 1 { 0x9908b0df } else { 0 };
            self.twisted += 1;
        }
        let mut x = self.state[self.cursor];
        self.cursor += 1;
        x ^= x >> 11;
        x ^= (x << 7) & 0x9d2c5680;
        x ^= (x << 15) & 0xefc60000;
        x ^ (x >> 18)
    }
    pub fn range(&mut self, n: usize) -> usize {
        debug_assert!(n > 0 && n <= u32::MAX as usize);
        loop {
            let x = (self.word() >> (n as u32).leading_zeros()) as usize;
            if x < n {
                return x;
            }
        }
    }
    /// random.setstate((3, words + (pos,), None)): words are already twisted.
    pub fn from_python(words: &[u32], pos: usize) -> Option<Self> {
        let state: [u32; 624] = words.try_into().ok()?;
        (pos <= 624).then_some(Self { state, cursor: pos, twisted: 624 })
    }
    /// random.getstate() words and position, finishing a lazy twist first.
    pub fn python_state(&mut self) -> (Vec<u32>, usize) {
        while self.twisted < 624 {
            let (s, i) = (&mut self.state, self.twisted);
            let y = (s[i] & 0x80000000) | (s[(i + 1) % 624] & 0x7fffffff);
            s[i] = s[(i + 397) % 624] ^ (y >> 1) ^ if y & 1 == 1 { 0x9908b0df } else { 0 };
            self.twisted += 1;
        }
        (self.state.to_vec(), self.cursor)
    }
    /// random.getrandbits(k) for k <= 64
    pub fn getrandbits(&mut self, k: u32) -> u64 {
        if k == 0 {
            return 0;
        }
        if k <= 32 {
            return u64::from(self.word() >> (32 - k));
        }
        let low = u64::from(self.word());
        let high = u64::from(self.word() >> (64 - k));
        low | high << 32
    }
    /// random._randbelow(n) for any n up to 2**63
    pub fn below(&mut self, n: u64) -> u64 {
        let k = 64 - n.leading_zeros();
        loop {
            let r = self.getrandbits(k);
            if r < n {
                return r;
            }
        }
    }
    /// random.sample(range(n), k): indices in the order Python picks them
    pub fn sample(&mut self, n: usize, k: usize) -> Option<Vec<usize>> {
        if k > n {
            return None;
        }
        let mut setsize = 21usize;
        if k > 5 {
            // 4 ** ceil(log(k * 3, 4))
            let mut p = 1usize;
            while p < k * 3 {
                p *= 4;
            }
            setsize += p;
        }
        let mut out = Vec::with_capacity(k);
        if n <= setsize {
            let mut pool: Vec<usize> = (0..n).collect();
            for i in 0..k {
                let j = self.below((n - i) as u64) as usize;
                out.push(pool[j]);
                pool[j] = pool[n - i - 1];
            }
        } else {
            let mut seen = std::collections::HashSet::new();
            for _ in 0..k {
                let mut j = self.below(n as u64) as usize;
                while seen.contains(&j) {
                    j = self.below(n as u64) as usize;
                }
                seen.insert(j);
                out.push(j);
            }
        }
        Some(out)
    }
    /// random.random()
    pub fn random(&mut self) -> f64 {
        self.uniform(0., 1.)
    }
    /// random.randint(a, b)
    pub fn randint(&mut self, a: i64, b: i64) -> i64 {
        a + self.range((b - a + 1) as usize) as i64
    }
    /// random.choice(seq) as an index
    pub fn choice(&mut self, len: usize) -> usize {
        self.range(len)
    }
    /// random.choices(range(n), weights)[0]
    pub fn choices(&mut self, weights: &[i64]) -> usize {
        let mut cum = Vec::with_capacity(weights.len());
        let mut t = 0i64;
        for w in weights {
            t += w;
            cum.push(t);
        }
        let x = self.random() * t as f64;
        let hi = weights.len() - 1;
        cum[..hi].partition_point(|&c| (c as f64) <= x)
    }
    pub fn roll(&mut self, p: f64) -> bool {
        (self.range(100) as f64) < p
    }
    pub fn uniform(&mut self, a: f64, b: f64) -> f64 {
        let bits = ((self.word() as u64 >> 5) << 26) + (self.word() as u64 >> 6);
        a + (b - a) * (bits as f64 / 9007199254740992.)
    }
}
#[test]
fn python_seeds() {
    for (seed, expected) in [
        (0, [49, 97, 53, 5, 33, 65, 62, 51]),
        (12345, [53, 93, 1, 38, 47, 24, 34, 72]),
        ((1 << 40) + 1, [22, 2, 90, 68, 94, 6, 29, 77]),
    ] {
        let mut r = Random::new(seed);
        assert_eq!(expected, std::array::from_fn(|_| r.range(100)));
    }
}

#[test]
fn python_string_seeds() {
    assert_eq!(
        Random::text("123/key/456/789/0").uniform(0., 1.),
        0.1262537085717219
    );
    assert_eq!(Random::text("đội").uniform(0., 1.), 0.7809542994531203);
}

#[test]
fn python_state_roundtrip() {
    let mut a = Random::new(42);
    for _ in 0..700 {
        a.range(1000);
    }
    let (w, pos) = a.python_state();
    let mut b = Random::from_python(&w, pos).unwrap();
    for _ in 0..2000 {
        assert_eq!(a.range(97), b.range(97));
    }
}

#[test]
fn python_draws() {
    let mut r = Random::new(42);
    for _ in 0..700 {
        r.range(1000);
    }
    let ints: Vec<i64> = (0..5).map(|_| r.randint(3, 9)).collect();
    assert_eq!(ints, [5, 8, 9, 5, 6]);
    assert_eq!(r.choices(&[15, 42, 31, 10, 2, 0]), 2);
    assert_eq!(r.random(), 0.5114230596694781);
}

#[test]
fn python_sample_and_bits() {
    // CPython 3.14: random.Random("week/2026/51").sample(range(18), 3)
    let mut r = Random::text("week/2026/51");
    assert_eq!(r.sample(18, 3).unwrap(), PY_SAMPLE.to_vec());
    // random.Random(5).randrange(2**32), then random.Random(5).getrandbits(40)
    assert_eq!(Random::new(5).below(1 << 32), PY_BELOW);
    assert_eq!(Random::new(5).getrandbits(40), PY_BITS40);
}
#[cfg(test)]
const PY_SAMPLE: [usize; 3] = [7, 2, 14];
#[cfg(test)]
const PY_BELOW: u64 = 2675342405;
#[cfg(test)]
const PY_BITS40: u64 = 281848216645;
