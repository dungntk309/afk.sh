//! afk_sh/field_art.py: large pixel silhouettes for the colour battle view.
use super::pixel::{self, Grid, Pixels};
use super::Row;
use crate::pp;
use std::cell::RefCell;
use std::collections::HashMap;

const INK: i64 = 232;

fn outline(grid: &Pixels) -> Pixels {
    let mut result = grid.clone();
    let rows = grid.len() as i64;
    for (y, row) in grid.iter().enumerate() {
        let w = row.len() as i64;
        for (x, value) in row.iter().enumerate() {
            let (x, y) = (x as i64, y as i64);
            if value.is_none()
                && [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                    .iter()
                    .any(|&(i, j)| 0 <= i && i < w && 0 <= j && j < rows && grid[j as usize][i as usize].is_some())
            {
                result[y as usize][x as usize] = Some(INK);
            }
        }
    }
    result
}

thread_local! {
    static BEARS: RefCell<HashMap<(i64, bool, bool), Pixels>> = RefCell::new(HashMap::new());
    static VALLEYS: RefCell<HashMap<i64, Vec<Row>>> = RefCell::new(HashMap::new());
}

/// field_art.bear: the ice bear facing the party (scale 1, no raised paw)
pub fn bear(phase: i64, strike: bool, rage: bool) -> Pixels {
    let key = (phase, strike, rage);
    if let Some(p) = BEARS.with(|c| c.borrow().get(&key).cloned()) {
        return p;
    }
    let mut g = Grid::new(46, 40, 0);
    g.scale = 1.;
    g.dx = 1.;
    let (fur, mid, lit, snow) = (60, 103, 153, 195);
    let ice = if rage { 210 } else { 81 };
    let d = [0, 0, -1, -1, -1, 0, 0, 1][phase as usize];
    let lean = if strike { -2 } else { 0 };
    for x in [20, 38] {
        g.fill(fur, &pp![(x - 3, 21), (x + 3, 21), (x + 2, 36), (x - 6, 36), (x - 5, 34), (x - 2, 33)]);
        g.line(mid, &pp![(x - 5, 35), (x - 1, 35)]);
    }
    g.dx = (lean + 1) as f64;
    g.dy = d as f64;
    g.fill(fur, &pp![(10, 14), (17, 9), (27, 11), (38, 14), (43, 20), (42, 28), (37, 27), (32, 29), (19, 28), (11, 26)]);
    for (x, y, r) in [(18, 11, 8), (24, 12, 6), (29, 13, 8), (34, 15, 6), (38, 17, 4)] {
        g.fill(ice, &pp![(x - 4, y + 2), (x + 1, y - r), (x + 2, y + 2)]);
        g.fill(snow, &pp![(x - 4, y + 1), (x + 1, y - r), (x - 1, y)]);
    }
    g.fill(mid, &pp![(15, 13), (22, 10), (36, 15), (42, 19), (41, 24), (33, 21), (29, 25), (20, 22)]);
    g.line(lit, &pp![(24, 12), (36, 16), (40, 19)]);
    g.dx = 1.;
    g.dy = 0.;
    for x in [36, 18] {
        let step = if strike && x == 18 { -4 } else { 0 };
        let y = 37 + step;
        let u = x + step;
        g.fill(fur, &pp![(x - 5 + lean, 19 + d), (x + 5 + lean, 20 + d), (x + 4, 29), (u + 2, y), (u - 7, y), (u - 6, y - 3), (u - 3, y - 5), (x - 5, 27)]);
        g.fill(mid, &pp![(x - 5 + lean, 20 + d), (x + 3 + lean, 21 + d), (x + 1, 27), (u, y - 4), (u - 3, y - 4), (x - 4, 26)]);
        g.fill(lit, &pp![(x - 4 + lean, 20 + d), (x + 1 + lean, 21 + d), (x - 3, 27)]);
        for k in [0, 3, 6] {
            g.line(snow, &pp![(u - 7 + k, y), (u - 6 + k, y - 2)]);
        }
    }
    g.dx = (lean + 1) as f64;
    g.dy = (d + i64::from(strike)) as f64;
    g.fill(lit, &pp![(8, 15), (15, 9), (21, 10), (27, 16), (24, 15), (27, 22), (23, 20), (22, 27), (19, 24), (16, 30), (12, 24), (10, 26), (8, 22)]);
    g.fill(mid, &pp![(10, 17), (20, 13), (23, 18), (20, 17), (20, 23), (17, 21), (15, 26), (12, 21)]);
    for x in [10., 19.] {
        g.disk(lit, x, 11., 3.);
        g.disk(fur, x, 11., 2.);
    }
    g.fill(snow, &pp![(7, 13), (12, 10), (17, 11), (20, 15), (17, 21), (9, 22), (5, 19)]);
    g.fill(lit, &pp![(15, 12), (19, 15), (16, 20), (11, 21), (11, 17)]);
    g.fill(INK, &pp![(6, 19), (14, 18), (11, 24), (6, 23)]);
    g.line(161, &pp![(8, 22), (11, 21)]);
    g.fill(snow, &pp![(5, 17), (10, 16), (13, 18), (8, 20), (5, 19)]);
    g.fill(INK, &pp![(4, 17), (8, 17), (7, 19), (5, 19)]);
    g.line(INK, &pp![(9, 16), (14, 14), (12, 16)]);
    g.line(if rage { 196 } else { 39 }, &pp![(10, 16), (12, 15)]);
    g.line(231, &pp![(8, 20), (8, 21), (9, 19)]);
    g.line(231, &pp![(12, 19), (12, 20)]);
    let out = outline(&g.data);
    BEARS.with(|c| c.borrow_mut().insert(key, out.clone()));
    out
}

/// field_art.hero: a battle-scale portrait (30 x 40)
pub fn hero(h: i64, n: i64, skin: Option<i64>, uniform: i64, phase: i64, cast: i64) -> Pixels {
    pixel::portrait(h, n, 30, 40, skin, uniform, [None; 4], phase, cast, false)
}

/// field_art.valley: the still skyline behind the ice encounter
pub fn valley(width: i64) -> Vec<Row> {
    if let Some(r) = VALLEYS.with(|c| c.borrow().get(&width).cloned()) {
        return r;
    }
    let mut g = Grid::new(width, 40, 0);
    g.scale = 1.;
    g.dx = 24. - (width - 1) as f64 / 2.;
    let mut x = -12;
    while x < width + 28 {
        let y = 16 + (x * 7).rem_euclid(11);
        g.fill(235, &pp![(x - 23, 38), (x, y), (x + 21, 38)]);
        g.fill(236, &pp![(x - 18, 36), (x, y), (x - 3, y + 8), (x, y + 6), (x - 6, 36)]);
        g.line(238, &pp![(x - 5, y + 5), (x, y), (x + 4, y + 4)]);
        x += 25;
    }
    let mut x = 0;
    while x < width {
        let y = 27 + (x * 13).rem_euclid(9);
        for (dy, r) in [(0, 1), (2, 2), (4, 3)] {
            g.fill(233, &pp![(x, y + dy - 2), (x - r, y + dy + 2), (x + r, y + dy + 2)]);
        }
        x += 6;
    }
    g.line(237, &pp![(0, 38), (width - 1, 38)]);
    g.line(235, &pp![(0, 39), (width - 1, 39)]);
    let rows = pixel::blocks(&g.data);
    VALLEYS.with(|c| c.borrow_mut().insert(width, rows.clone()));
    rows
}
