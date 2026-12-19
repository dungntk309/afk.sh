//! Evaluate a stage without serializing six full combat timelines to the UI.
use crate::{arena::Battle, progress::Bonuses};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Forecast {
    pub battle: Battle,
    pub bonuses: Bonuses,
    pub compensated: bool,
}

// Python 3.12+ uses a compensated sum for floats. This can decide close ties.
fn duration_sum(times: [f64; 6], compensated: bool) -> f64 {
    let mut total: f64 = 0.;
    let mut error = 0.;
    // max(2, duration) returns an int for short fights. CPython first
    // accumulates integers and promotes the total on the first float.
    let mut promoted = false;
    for t in times {
        let next = total + t;
        if compensated && promoted {
            error += if total.abs() >= t.abs() {
                (total - next) + t
            } else {
                (t - next) + total
            };
        }
        promoted |= t != 2.;
        total = next;
    }
    total + error
}
impl Forecast {
    pub fn rates(&mut self, stage: i64) -> Option<[f64; 3]> {
        let mut times = [0.; 6];
        let mut weight = 0.;
        for (variant, t) in times.iter_mut().enumerate() {
            let trial = self
                .battle
                .trial(stage + 100 * self.bonuses.tier, variant as i64)?;
            if !trial.0 {
                return Some([0.; 3]);
            }
            *t = trial.1;
            weight += if trial.2 >= 0 { 2. } else { 1. };
        }
        let bonus = weight / 6.;
        let duration = duration_sum(times, self.compensated);
        let reward = self.bonuses.reward(stage);
        Some(
            [
                reward.gold as f64,
                reward.xp as f64,
                reward.chance * 0.95 + 0.05,
            ]
            .map(|v| v * 360. * bonus / duration),
        )
    }
}
