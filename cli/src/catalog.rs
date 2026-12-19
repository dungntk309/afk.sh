//! Inventory cursors refer to displayed rows. Always resolve a row to its
//! original bag index before sending a mutation to the shared writer.
use super::ui::State;
use crate::{
    owned,
    term::{
        game::{consts, strs},
        int,
        screens::Calc,
    },
};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
pub struct Catalog {
    pub filters: [i64; 4],
    pub order: Vec<usize>,
    pub better: HashSet<usize>,
}
impl Default for Catalog {
    fn default() -> Self {
        Self {
            filters: [-1; 4],
            order: vec![],
            better: HashSet::new(),
        }
    }
}
impl Catalog {
    fn options(n: usize) -> Vec<String> {
        match n {
            0 => strs(consts("engine", "HERO")),
            1 => strs(consts("engine", "RARITY")),
            2 => strs(consts("engine", "SLOT")),
            _ => vec!["Mạnh hơn".into(), "Ghép được".into()],
        }
    }
    pub fn cycle(&mut self, n: usize, step: i64) {
        let count = Self::options(n).len() as i64;
        self.filters[n] = (self.filters[n] + 1 + step).rem_euclid(count + 1) - 1
    }
    pub fn labels(&self) -> Vec<String> {
        ["Tướng", "Phẩm", "Ô", "Điều kiện"]
            .iter()
            .enumerate()
            .map(|(n, k)| {
                let choices = Self::options(n);
                let label = choices
                    .get(self.filters[n] as usize)
                    .map_or("Tất cả", String::as_str);
                format!("{k} · {label}")
            })
            .collect()
    }
    pub fn refresh(&mut self, calc: &Calc, g: &State) {
        let bag = g["bag"].as_array().unwrap();
        self.better = serde_json::from_value(calc.call(g, "better_set", &[])).unwrap_or_default();
        let key = |x: &Value| (int(&x[0]), int(&x[1]), int(&x[2]));
        let mut counts = HashMap::new();
        for x in bag {
            if int(&x[2]) < 5 && !afk_core::actions::protected(x) {
                *counts.entry(key(x)).or_insert(0) += 1;
            }
        }
        let heroes = owned(g);
        let slots = consts("engine", "ORDER").as_array().unwrap();
        let [hero, rarity, slot, criterion] = self.filters;
        self.order = (0..bag.len())
            .filter(|&n| {
                let x = &bag[n];
                let (h, s, r) = key(x);
                (hero < 0 || h == hero)
                    && (rarity < 0 || r == rarity)
                    && (slot < 0 || s == slot)
                    && match criterion {
                        0 => self.better.contains(&n),
                        1 => {
                            !afk_core::actions::protected(x)
                                && counts.get(&key(x)).copied().unwrap_or_default() >= 3
                        }
                        _ => true,
                    }
            })
            .collect();
        self.order.sort_by_key(|&n| {
            let x = &bag[n];
            let (h, s, r) = key(x);
            (
                !self.better.contains(&n),
                heroes.iter().position(|&v| v == h).unwrap_or(99),
                h,
                slots.iter().position(|v| v == s),
                -r,
                -int(&x[4]),
            )
        })
    }
}
