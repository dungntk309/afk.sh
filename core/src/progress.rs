//! Personal EXP stays in tenths, including reserve shares and bank overflow.
//! The Python host owns the save and applies the returned changes exactly once.
// Leave room for ten banked levels in the high-level mobile profile.
pub(crate) const MAX_LEVEL: i64 = 1_000_000;
#[repr(C)]
pub struct Experience {
    pub level: i64,
    pub personal: i64,
    pub held: i64,
    pub overflow: i64,
}

#[no_mangle]
pub extern "C" fn afk_xp_limit(level: i64) -> i64 {
    let n = level as f64;
    let ramp = 1. + (level.min(100) - 4).max(0) as f64 / 28.;
    let scaled = 15. * n.powf(1.4) * ramp * (n / 100.).max(1.).powf(1.6);
    10 * (scaled.round_ties_even() as i64).max(15)
}

#[no_mangle]
pub extern "C" fn afk_climb(
    mut level: i64,
    mut personal: i64,
    mut held: i64,
    breaks: i64,
) -> Experience {
    let stop = 10 * (breaks + 1);
    while level < stop {
        let need = afk_xp_limit(level);
        if personal < need {
            break;
        }
        personal -= need;
        level += 1;
    }
    let mut overflow = 0;
    if level >= stop && personal != 0 {
        let cap = (level..level + 10).map(afk_limit).sum::<i64>();
        let keep = personal.min((cap - held).max(0));
        held += keep;
        overflow = personal - keep;
        personal = 0;
    }
    Experience {
        level,
        personal,
        held,
        overflow,
    }
}
fn afk_limit(n: i64) -> i64 {
    afk_xp_limit(n)
}

#[repr(C)]
pub struct Reward {
    pub gold: i64,
    pub xp: i64,
    pub chance: f64,
}
#[repr(C)]
#[derive(serde::Deserialize, serde::Serialize)]
pub struct Bonuses {
    pub tier: i64,
    pub runes: [i64; 3],
    pub souls: i64,
    pub books: i64,
    pub codex: i64,
    pub pets: [i64; 3],
    pub companion: i64,
}
impl Bonuses {
    fn pet(&self, i: usize) -> f64 {
        let n = self.pets[i];
        let base = (n * [4, 4, 3][i]) as f64;
        let active = if self.companion == 6 + i as i64 {
            1.5
        } else {
            1.
        };
        let evolved = if n >= 10 { 1.5 } else { 1. };
        (base * active * evolved).round_ties_even() / 100.
    }
    pub fn reward(&self, s: i64) -> Reward {
        let [a, b, c] = self.runes.map(|v| v as f64);
        let scale = if self.tier == 0 {
            1.
        } else {
            (self.tier as f64 + s as f64 / 100.).powf(1.7)
        };
        let exponent = if self.tier == 0 { (s - 1) as f64 } else { 99. };
        let gold = 4.
            * (1.045_f64.powf(exponent) * scale)
            * (1. + 0.12 * a + 0.05 * self.souls as f64 + 0.02 * (self.books / 3) as f64)
            * (1. + self.pet(0));
        let xp = 4.
            * 1.075_f64.powf(exponent)
            * scale
            * (1. + 0.12 * b + 0.01 * self.codex as f64)
            * (1. + self.pet(1));
        let chance = (0.012 + 0.0004 * s as f64) * (1. + 0.10 * c) * (1. + self.pet(2));
        Reward {
            gold: gold.round_ties_even() as i64,
            xp: xp.round_ties_even() as i64,
            chance: chance.min(0.1),
        }
    }
}
#[no_mangle]
pub extern "C" fn afk_reward(bonuses: Bonuses, stage: i64) -> Reward {
    bonuses.reward(stage)
}

#[test]
fn exp_at_gate() {
    let result = afk_climb(9, afk_xp_limit(9) + 45, 0, 0);
    assert_eq!(
        (result.level, result.personal, result.held, result.overflow),
        (10, 0, 45, 0)
    );
    let result = afk_climb(10, 9, 100_000_000, 0);
    assert_eq!((result.held, result.overflow), (100_000_000, 9));
}

/// Major milestones grant extra points and a second 5% stat increment.
pub fn major_count(breaks: i64) -> i64 {
    // In 201..=500, twice the 10-level offset can only reach 100 out
    // of 50, 100 and 150. Above 500 the rule uses every multiple of 50.
    [5, 10, 15, 25, 35, 45]
        .into_iter()
        .filter(|&n| n <= breaks)
        .count() as i64
        + (breaks - 50).max(0) / 5
}

#[derive(serde::Deserialize)]
pub struct Training {
    mastery: i64,
    albums: [(i64, i64); 5],
    breaks: i64,
    reborn: i64,
}

impl Training {
    pub fn apply(&self, stats: &mut crate::skills::Stats) -> f64 {
        let mut add = |k: &str, v: f64| *stats.entry(k.to_owned()).or_default() += v;
        let level = (self.mastery as f64 / 40.).sqrt().trunc().min(30.);
        add("force", level);
        for (need, k, v) in [(10., "crit", 5.), (20., "pierce", 10.), (30., "boss", 15.)] {
            if level >= need {
                add(k, v);
            }
        }
        for ((have, total), (key, base)) in self.albums.into_iter().zip([
            ("force", 2.),
            ("life", 2.),
            ("boss", 3.),
            ("crit", 1.),
            ("speed", 1.),
        ]) {
            let share = if total > 0 {
                have as f64 / total as f64
            } else {
                0.
            };
            let steps = if share >= 1. {
                4.
            } else if share >= 0.5 {
                2.
            } else if share >= 0.25 {
                1.
            } else {
                0.
            };
            add(key, base * steps);
        }
        1. + 0.05 * self.breaks as f64
            + 0.05 * major_count(self.breaks) as f64
            + 0.2 * self.reborn as f64
    }
}

#[derive(serde::Serialize)]
pub struct Milestone {
    pub level: i64,
    pub star: i64,
    pub kind: &'static str,
    pub shards: i64,
    pub mark: i64,
    pub gems: i64,
    pub gold: i64,
    pub seal: (i64, i64, i64),
    pub stage: (i64, i64),
}

/// Columns are gold, seal tier and seal count, indexed by the normal level band.
const PRICES: [(i64, i64, i64); 19] = [
    (1000, 0, 2),
    (3000, 0, 3),
    (6000, 0, 4),
    (10000, 0, 5),
    (50000, 0, 8),
    (60000, 0, 6),
    (85000, 1, 3),
    (115000, 1, 4),
    (150000, 1, 5),
    (300000, 1, 6),
    (1600000, 1, 7),
    (2000000, 1, 8),
    (2500000, 2, 3),
    (3000000, 2, 4),
    (3700000, 2, 6),
    (4400000, 2, 7),
    (5000000, 2, 8),
    (5600000, 2, 9),
    (6000000, 3, 5),
];
const REBIRTHS: [(i64, i64, i64, i64, i64); 4] = [
    (15000000, 10, 20, 12, 50),
    (50000000, 20, 40, 16, 80),
    (150000000, 40, 80, 20, 120),
    (500000000, 80, 160, 24, 200),
];

pub fn milestone(breaks: i64, reborn: i64) -> Option<Milestone> {
    let level = 10 * (breaks + 1);
    let (star, offset) = if level <= 200 {
        (1, level)
    } else {
        (((level - 1) / 100).min(5), (level - 1) % 100 + 1)
    };
    if reborn < 4 && level >= 200 + 100 * reborn {
        let &(gold, plat, gems, mark, shards) = REBIRTHS.get(reborn as usize)?;
        return Some(Milestone {
            level,
            star,
            kind: "rebirth",
            shards,
            mark,
            gems,
            gold,
            seal: (3, star, plat),
            stage: (reborn, 100),
        });
    }
    let row = if star == 1 {
        level
    } else {
        (2 * offset).min(190)
    };
    let &(price, tier, count) = PRICES.get((row / 10 - 1) as usize)?;
    let stage = match star {
        1 => (0, level / 2),
        5 => (4, level - 500),
        _ => (star - 1, offset),
    };
    let (mark, shards) = match row {
        50 => (3, 10),
        100 => (5, 15),
        150 => (8, 20),
        _ if star == 5 && level % 50 == 0 => (8, 30),
        _ => (0, 0),
    };
    Some(Milestone {
        level,
        star,
        kind: "break",
        shards,
        mark,
        gems: 0,
        gold: price * 4_i64.pow((star - 1) as u32),
        seal: (tier, star, count),
        stage,
    })
}

#[test]
fn milestones() {
    assert_eq!(milestone(19, 0).unwrap().gold, 15_000_000);
    assert_eq!(milestone(24, 1).unwrap().stage, (1, 50));
    assert_eq!(milestone(54, 4).unwrap().shards, 15);
    assert_eq!(milestone(59, 4).unwrap().shards, 30);
    assert_eq!(milestone(69, 4).unwrap().stage, (4, 200));
}

#[test]
fn high_level_bank_stays_in_range() {
    let result = afk_climb(MAX_LEVEL, 30, 0, 0);
    assert_eq!((result.level, result.held, result.overflow), (MAX_LEVEL, 30, 0));
}
