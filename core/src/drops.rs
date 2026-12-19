//! A won wave uses the current kill total and the PRE-increment wave count
//! for coins, keys and stones. Seal and chest use the NEXT wave count.
use crate::random::Random;

#[repr(C)]
pub struct Drops {
    pub(crate) coins: i64,
    pub(crate) key: i64,
    pub(crate) stones: [i64; 4],
    pub(crate) seal: i64,
    pub(crate) chest: i64,
}

#[no_mangle]
pub extern "C" fn afk_wave(
    seed: u64,
    kills: u64,
    count: u64,
    cycles: u64,
    stage: i64,
    killed: i64,
    can_drop_key: bool,
    coin_chance: f64,
    key_chance: f64,
    chest_chance: f64,
) -> Drops {
    let mut coins = Random::text(&format!("{seed}/coin/{kills}/{count}/{cycles}"));
    let coins = (0..killed)
        .filter(|_| coins.uniform(0., 1.) < coin_chance)
        .count() as i64;
    let key = can_drop_key && {
        let mut rng = Random::text(&format!("{seed}/key/{kills}/{count}/{cycles}"));
        (0..killed).any(|_| rng.uniform(0., 1.) < key_chance)
    };
    let mut rng = Random::text(&format!("{seed}/stone/{kills}/{count}/{cycles}/False"));
    let stones = std::array::from_fn(|i| {
        let rate = [0.004, 0.0015, 0.0004, 0.][i];
        let odds = if stage >= [1, 30, 50, 999][i] {
            rate * (0.5 + stage as f64 / 100.)
        } else {
            0.
        };
        i64::from(rng.uniform(0., 1.) < odds)
    });
    let next = count + 1;
    let mut seal = Random::text(&format!("{seed}/seal/{next}"));
    let seal = seal.uniform(0., 1.) < 0.002 * (1. + ((stage.max(1) - 1) % 30) as f64 / 10.);
    let mut rng = Random::new(seed + next);
    let chest = if rng.uniform(0., 1.) < chest_chance || next.is_multiple_of(150) {
        let draw = rng.uniform(0., 1000.);
        [740., 950., 993., 999.].partition_point(|&w| w <= draw) as i64
    } else {
        -1
    };
    Drops {
        coins,
        key: key.into(),
        stones,
        seal: seal.into(),
        chest,
    }
}

/// Match datetime.fromtimestamp's microsecond carry before converting wall time.
#[no_mangle]
pub extern "C" fn afk_weekend(timestamp: f64) -> i32 {
    if !(0.0..=253_402_214_400.).contains(&timestamp) {
        return -1;
    }
    let seconds = timestamp.trunc() + f64::from(u8::from((timestamp.fract() * 1e6).round_ties_even() == 1e6));
    match crate::advance::local_day(seconds) {
        Some((_, _, _, wd)) => i32::from(wd >= 5),
        None => -1,
    }
}
