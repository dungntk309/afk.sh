//! Support for the statically compiled drawing functions in generated.rs.
//! Only the immutable sprite tables, global bindings and sprite caches live
//! across frames. Functions capture a scope index, never a reference cycle.
use super::Surface;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
mod web;
use serde_json::Value;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use unicode_normalization::UnicodeNormalization;
#[rustfmt::skip]
mod generated;
type List = Vec<V>;
type Fields = Vec<(String, V)>;
type Bitmap = Rc<RefCell<Surface>>;
type Draw = fn(&Art, usize, V, List) -> V;
#[derive(Clone)]
enum V {
    U,
    Null,
    N(f64),
    B(bool),
    Str(Rc<str>),
    A(Rc<RefCell<List>>),
    O(&'static str, Rc<RefCell<Fields>>),
    Image(Bitmap),
    F(usize, Draw),
    Class(&'static str),
}
use V::*;
fn st(x: &str) -> V {
    Str(x.into())
}
fn arr(x: List) -> V {
    A(Rc::new(RefCell::new(x)))
}
fn object() -> V {
    O("", Default::default())
}
fn arg(x: &[V], i: usize) -> V {
    x.get(i).cloned().unwrap_or(U)
}
fn size(i: usize) -> V {
    N(i as f64)
}
struct Scope {
    parent: usize,
    vars: Vec<(&'static str, V)>,
}
pub struct Art {
    scopes: RefCell<Vec<Scope>>,
    root: V,
    #[cfg(not(target_arch = "wasm32"))]
    start: Instant,
    clock: Cell<Option<f64>>,
}
impl Art {
    pub fn new() -> Self {
        let a = Self {
            scopes: Default::default(),
            root: object(),
            #[cfg(not(target_arch = "wasm32"))]
            start: Instant::now(),
            clock: Cell::new(None),
        };
        a.scope(0);
        a.def(0, "globalThis", a.root.clone());
        for k in [
            "Math",
            "Object",
            "JSON",
            "Array",
            "Number",
            "String",
            "parseInt",
            "parseColor",
            "elapsedMs",
            "Surface",
            "Map",
            "Set",
            "BattleWorld",
        ] {
            a.def(0, k, Class(k));
        }
        for (k, data) in [
            (
                "heroesData",
                include_str!("../../../afk_sh/data/heroes.json"),
            ),
            (
                "fireFox",
                include_str!("../../../afk_sh/data/fire-fox.json"),
            ),
            ("BramData", include_str!("../../../afk_sh/bram-data.js")),
            ("ElinData", include_str!("../../../afk_sh/elin-data.js")),
            ("SoraData", include_str!("../../../afk_sh/sora-data.js")),
            ("IrisData", include_str!("../../../afk_sh/iris-data.js")),
        ] {
            let json = &data[data.find(['[', '{']).unwrap()..];
            a.root.put(
                k.into(),
                V::from_json(serde_json::from_str(json.trim().trim_end_matches(';')).unwrap()),
            );
        }
        generated::init(&a);
        a
    }
    pub fn frame(&self, state: Value, fixed: bool) -> Bitmap {
        self.clock
            .set(fixed.then(|| state["clock"].as_f64().unwrap_or_default()));
        if state["wardrobeLeft"].as_f64().unwrap_or_default() != 0.
            && self.root.get("bramHD").empty()
        {
            let atlas = Class("Canvas").call(self, U, vec![]);
            for k in ["width", "height"] {
                atlas.put(k.into(), N(1254.));
            }
            atlas
                .method(self, "getContext", vec![])
                .get("surface")
                .bitmap()
                .borrow_mut()
                .atlas();
            self.var(0, "initBram").call(self, U, vec![atlas]);
        }
        let mark = self.scopes.borrow().len();
        let picture = self
            .var(0, "frame")
            .call(self, U, vec![V::from_json(state)])
            .bitmap();
        self.scopes.borrow_mut().truncate(mark);
        picture
    }
    fn scope(&self, parent: usize) -> usize {
        let mut scopes = self.scopes.borrow_mut();
        let s = scopes.len();
        scopes.push(Scope {
            parent,
            vars: vec![],
        });
        s
    }
    fn def(&self, s: usize, k: &'static str, v: V) {
        self.scopes.borrow_mut()[s].vars.push((k, v))
    }
    fn set(&self, mut s: usize, k: &'static str, v: V) {
        let mut scopes = self.scopes.borrow_mut();
        loop {
            let row = &mut scopes[s];
            if let Some(t) = row.vars.iter_mut().rev().find(|x| x.0 == k) {
                t.1 = v;
                return;
            }
            if s == 0 {
                self.root.put(k.into(), v);
                return;
            }
            s = row.parent
        }
    }
    fn var(&self, mut s: usize, k: &str) -> V {
        let scopes = self.scopes.borrow();
        loop {
            let row = &scopes[s];
            if let Some(t) = row.vars.iter().rev().find(|x| x.0 == k) {
                return t.1.clone();
            }
            if s == 0 {
                return self.root.get(k);
            }
            s = row.parent
        }
    }
}
impl V {
    fn bitmap(&self) -> Bitmap {
        if let Image(p) = self {
            p.clone()
        } else {
            panic!("expected surface, got {}", self.text())
        }
    }
    fn from_json(x: Value) -> V {
        match x {
            Value::Null => Null,
            Value::Bool(v) => B(v),
            Value::Number(n) => N(n.as_f64().unwrap()),
            Value::String(v) => st(&v),
            Value::Array(v) => arr(v.into_iter().map(Self::from_json).collect()),
            Value::Object(v) => O(
                "",
                Rc::new(RefCell::new(
                    v.into_iter()
                        .map(|(k, x)| (k, Self::from_json(x)))
                        .collect(),
                )),
            ),
        }
    }
    fn json(&self) -> Value {
        match self {
            B(b) => Value::from(*b),
            N(n) if n.fract() == 0. && n.abs() < 9e15 => Value::from(*n as i64),
            N(n) => Value::from(*n),
            Str(x) => Value::from(&**x),
            A(v) => Value::Array(v.borrow().iter().map(V::json).collect()),
            O(_, v) => Value::Object(
                v.borrow()
                    .iter()
                    .filter(|(_, x)| !matches!(x, U | F(..)))
                    .map(|(k, v)| (k.clone(), v.json()))
                    .collect(),
            ),
            _ => Value::Null,
        }
    }
    fn empty(&self) -> bool {
        matches!(self, U | Null)
    }
    fn otherwise(self, default: impl FnOnce() -> V) -> V {
        if matches!(self, U) {
            default()
        } else {
            self
        }
    }
    fn yes(&self) -> bool {
        match self {
            U | Null => false,
            N(n) => *n != 0. && !n.is_nan(),
            B(b) => *b,
            Str(x) => !x.is_empty(),
            _ => true,
        }
    }
    fn text(&self) -> String {
        match self {
            U => "undefined".into(),
            Null => "null".into(),
            N(n) => n.to_string(),
            B(b) => b.to_string(),
            Str(x) => x.to_string(),
            A(_) => self.join(","),
            _ => "[object Object]".into(),
        }
    }
    fn join(&self, sep: &str) -> String {
        self.items()
            .iter()
            .map(|x| if x.empty() { String::new() } else { x.text() })
            .collect::<Vec<_>>()
            .join(sep)
    }
    fn num(&self) -> f64 {
        match self {
            N(n) => *n,
            B(b) => u8::from(*b) as f64,
            Null => 0.,
            Str(s) if s.is_empty() => 0.,
            Str(s) => s.parse().unwrap_or(f64::NAN),
            _ => f64::NAN,
        }
    }
    fn eq(&self, r: &V) -> bool {
        match (self, r) {
            (U, U) | (Null, Null) => true,
            (N(x), N(y)) => x == y,
            (B(x), B(y)) => x == y,
            (Str(x), Str(y)) => x == y,
            (A(x), A(y)) => Rc::ptr_eq(x, y),
            (O(_, x), O(_, y)) => Rc::ptr_eq(x, y),
            _ => false,
        }
    }
    fn unary(&self, op: &str) -> V {
        match op {
            "!" => B(!self.yes()),
            "+" => N(self.num()),
            "-" => N(-self.num()),
            "typeof" => st(if matches!(self, U) {
                "undefined"
            } else {
                "function"
            }),
            _ => unreachable!(),
        }
    }
    fn op(&self, op: &str, r: V) -> V {
        let (x, y) = (self.num(), r.num());
        match op {
            "+" if matches!(self, Str(_) | A(_)) || matches!(r, Str(_) | A(_)) => {
                st(&(self.text() + &r.text()))
            }
            "+" => N(x + y),
            "-" => N(x - y),
            "*" => N(x * y),
            "/" => N(x / y),
            "%" => N(x % y),
            "**" => N(x.powf(y)),
            ">>" => N(((x as i32) >> (y as u32 & 31)) as f64),
            ">" => B(x > y),
            "<" => B(x < y),
            ">=" => B(x >= y),
            "<=" => B(x <= y),
            "===" => B(self.eq(&r)),
            "!==" => B(!self.eq(&r)),
            "==" | "!=" => B((self.eq(&r) || (self.empty() && r.empty())) == (op == "==")),
            _ => unreachable!(),
        }
    }
    fn items(&self) -> List {
        match self {
            A(x) => x.borrow().clone(),
            Str(x) => x.chars().map(|c| st(&c.to_string())).collect(),
            _ => vec![],
        }
    }
    fn at(&self, i: usize) -> V {
        match self {
            A(x) => arg(&x.borrow(), i),
            Str(x) => x.chars().nth(i).map_or(U, |c| st(&c.to_string())),
            _ => U,
        }
    }
    fn get(&self, k: &str) -> V {
        match self {
            O("Map", v) if k == "size" => size(v.borrow().len()),
            O(_, v) => v
                .borrow()
                .iter()
                .find(|x| x.0 == k)
                .map_or(U, |x| x.1.clone()),
            A(v) if k == "length" => size(v.borrow().len()),
            Str(v) if k == "length" => size(v.chars().count()),
            A(_) | Str(_) => k.parse().map_or(U, |i| self.at(i)),
            Class("Math") => match k {
                "PI" => N(std::f64::consts::PI),
                "abs" => Class("abs"),
                "sin" => Class("sin"),
                "cos" => Class("cos"),
                "round" => Class("round"),
                "ceil" => Class("ceil"),
                "floor" => Class("floor"),
                "max" => Class("max"),
                "min" => Class("min"),
                "sqrt" => Class("sqrt"),
                "atan2" => Class("atan2"),
                _ => U,
            },
            _ => U,
        }
    }
    fn put(&self, k: String, val: V) {
        match self {
            O(_, x) => {
                let mut row = x.borrow_mut();
                if let Some(t) = row.iter_mut().find(|x| x.0 == k) {
                    t.1 = val
                } else {
                    row.push((k, val))
                }
            }
            A(x) => {
                if let Ok(i) = k.parse::<usize>() {
                    let mut v = x.borrow_mut();
                    if i < 65536 {
                        if i >= v.len() {
                            v.resize(i + 1, U)
                        }
                        v[i] = val
                    }
                }
            }
            _ => panic!("cannot assign {} on {}", k, self.text()),
        }
    }
    fn copy(&self, src: &V) {
        if let O(_, x) = src {
            for (k, v) in x.borrow().iter() {
                self.put(k.clone(), v.clone())
            }
        }
    }
}
impl V {
    fn call(&self, a: &Art, this: V, args: List) -> V {
        let x = arg(&args, 0);
        let y = arg(&args, 1);
        match self {
            F(s, f) => f(a, *s, this, args),
            Class(k) => match *k {
                "Canvas" | "Pen" => {
                    let v = O(k, Default::default());
                    if *k == "Pen" {
                        v.method(a, "constructor", args);
                    }
                    v
                }
                "Surface" => Image(Rc::new(RefCell::new(Surface::new(
                    x.num() as u32,
                    y.num() as u32,
                )))),
                "Map" | "Set" => O("Map", Default::default()),
                "Array" => arr(vec![U; x.num() as usize]),
                "String" => st(&x.text()),
                "Number" => N(x.num()),
                #[cfg(target_arch = "wasm32")]
                "elapsedMs" => N(a.clock.get().unwrap_or_default()),
                #[cfg(not(target_arch = "wasm32"))]
                "elapsedMs" => N(a.clock.get().unwrap_or_else(|| a.start.elapsed().as_secs_f64() * 1000.)),
                "parseColor" => N(crate::canvas::rgba(x.text())),
                "parseInt" => {
                    let radix = if y.empty() { 10 } else { y.num() as u32 };
                    N(
                        i64::from_str_radix(x.text().trim_end_matches(['%', ')']), radix)
                            .map_or(f64::NAN, |v| v as f64),
                    )
                }
                "sin" => N(x.num().sin()),
                "cos" => N(x.num().cos()),
                "atan2" => N(x.num().atan2(y.num())),
                "round" => N((x.num() + 0.5).floor()),
                "ceil" => N(x.num().ceil()),
                "floor" => N(x.num().floor()),
                "abs" => N(x.num().abs()),
                "sqrt" => N(x.num().sqrt()),
                "min" | "max" => {
                    if args.iter().any(|v| v.num().is_nan()) {
                        N(f64::NAN)
                    } else if *k == "min" {
                        N(args.iter().map(V::num).fold(f64::INFINITY, f64::min))
                    } else {
                        N(args.iter().map(V::num).fold(f64::NEG_INFINITY, f64::max))
                    }
                }
                _ => panic!("unknown drawing function {k}"),
            },
            _ => panic!("missing drawing function {}", self.text()),
        }
    }
    fn method(&self, a: &Art, k: &str, args: List) -> V {
        let x = arg(&args, 0);
        let y = arg(&args, 1);
        match self {
            Image(p) => return surface(&mut p.borrow_mut(), k, &args),
            Class("BattleWorld") => {
                crate::world::draw(
                    &mut x.get("surface").bitmap().borrow_mut(),
                    &arr(args[1..].to_vec()).json(),
                );
                return U;
            }
            Class("JSON") => return st(&x.json().to_string()),
            Class("Object") => match k {
                "assign" => {
                    x.copy(&y);
                    return x;
                }
                "entries" => {
                    if let O(_, v) = x {
                        return arr(v
                            .borrow()
                            .iter()
                            .map(|(key, val)| arr(vec![st(key), val.clone()]))
                            .collect());
                    }
                }
                _ => unreachable!(),
            },
            Class("Array") => {
                return arr((0..x.get("length").num() as usize)
                    .map(|i| y.call(a, U, vec![x.at(i), size(i)]))
                    .collect())
            }
            O("Map", row) => {
                return match k {
                    "set" | "add" => {
                        self.put(x.text(), if k == "set" { y } else { B(true) });
                        self.clone()
                    }
                    "has" => B(row.borrow().iter().any(|r| r.0 == x.text())),
                    "get" => self.get(&x.text()),
                    "delete" => {
                        row.borrow_mut().retain(|r| r.0 != x.text());
                        U
                    }
                    "clear" => {
                        row.borrow_mut().clear();
                        U
                    }
                    "keys" => {
                        let o = O("Keys", Default::default());
                        if let Some((key, _)) = row.borrow().first() {
                            o.put("value".into(), st(key));
                        }
                        o
                    }
                    _ => panic!("map {k}"),
                }
            }
            O("Keys", _) => return self.clone(),
            O(name, _) if !name.is_empty() => {
                return a.var(0, &format!("{name}.{k}")).call(a, self.clone(), args)
            }
            A(v) => {
                return match k {
                    "push" => {
                        v.borrow_mut().extend(args);
                        size(v.borrow().len())
                    }
                    "unshift" => {
                        v.borrow_mut().splice(..0, args);
                        size(v.borrow().len())
                    }
                    "pop" => v.borrow_mut().pop().unwrap_or(U),
                    "reverse" => {
                        v.borrow_mut().reverse();
                        self.clone()
                    }
                    "fill" => {
                        v.borrow_mut().fill(x);
                        self.clone()
                    }
                    "sort" => {
                        v.borrow_mut().sort_by(|l, r| {
                            x.call(a, U, vec![l.clone(), r.clone()])
                                .num()
                                .total_cmp(&0.)
                        });
                        self.clone()
                    }
                    "join" => st(&self.join(&if x.empty() { ",".into() } else { x.text() })),
                    "flat" => arr(v
                        .borrow()
                        .iter()
                        .flat_map(|item| {
                            if matches!(item, A(_)) {
                                item.items()
                            } else {
                                vec![item.clone()]
                            }
                        })
                        .collect()),
                    "slice" => {
                        let row = v.borrow();
                        let (l, r) = bounds(row.len(), x, y);
                        arr(row[l..r].to_vec())
                    }
                    "includes" => B(v.borrow().iter().any(|t| t.eq(&x))),
                    "indexOf" => N(v
                        .borrow()
                        .iter()
                        .position(|t| t.eq(&x))
                        .map_or(-1., |i| i as f64)),
                    "reduce" => self
                        .items()
                        .into_iter()
                        .fold(y, |acc, t| x.call(a, U, vec![acc, t])),
                    "map" | "some" | "every" | "filter" | "find" | "forEach" => {
                        let mut results = vec![];
                        for (i, val) in self.items().into_iter().enumerate() {
                            let r = x.call(a, U, vec![val.clone(), size(i), self.clone()]);
                            match k {
                                "map" => results.push(r),
                                "filter" if r.yes() => results.push(val),
                                "find" if r.yes() => return val,
                                "every" if !r.yes() => return B(false),
                                "some" if r.yes() => return B(true),
                                _ => (),
                            }
                        }
                        match k {
                            "every" => B(true),
                            "some" => B(false),
                            "find" | "forEach" => U,
                            _ => arr(results),
                        }
                    }
                    _ => panic!("array {k}"),
                }
            }
            Str(t) => {
                return match k {
                    "split" => arr(t.split(&x.text()).map(st).collect()),
                    "toUpperCase" => st(&t.to_uppercase()),
                    "normalize" => st(&t.nfc().collect::<String>()),
                    "repeat" => st(&t.repeat(x.num() as usize)),
                    "replaceAll" => st(&t.replace(&x.text(), &y.text())),
                    "replace" => {
                        let mut result = String::new();
                        let mut count = 0;
                        for c in t.chars() {
                            if c.is_ascii_digit() {
                                count = count * 10 + c.to_digit(10).unwrap()
                            } else {
                                result.extend(std::iter::repeat_n(c, count.max(1) as usize));
                                count = 0
                            }
                        }
                        st(&result)
                    }
                    "charCodeAt" => N(t
                        .chars()
                        .nth(x.num() as usize)
                        .map_or(f64::NAN, |c| c as u32 as f64)),
                    "includes" => B(t.contains(&x.text())),
                    "startsWith" => B(t.starts_with(&x.text())),
                    "padStart" => {
                        st(&(y.text().repeat((x.num() as usize).saturating_sub(t.len())) + t))
                    }
                    "slice" => {
                        let (l, r) = bounds(t.chars().count(), x, y);
                        st(&t.chars().skip(l).take(r - l).collect::<String>())
                    }
                    _ => panic!("string {k}"),
                }
            }
            N(n) if k == "toString" => return st(&format!("{:x}", *n as i64)),
            _ => (),
        }
        let f = self.get(k);
        assert!(!f.empty(), "missing method {k} on {}", self.text());
        f.call(a, self.clone(), args)
    }
}
fn bounds(len: usize, x: V, y: V) -> (usize, usize) {
    let idx = |v: V| {
        let i = v.num() as isize;
        if i < 0 {
            len.saturating_add_signed(i)
        } else {
            len.min(i as usize)
        }
    };
    let l = idx(x);
    (l, if y.empty() { len } else { idx(y).max(l) })
}
fn surface(p: &mut Surface, k: &str, args: &[V]) -> V {
    let x = |i: usize| arg(args, i);
    let n = |i| x(i).num();
    let f = |i| n(i) as f32;
    let b = |i| x(i).yes();
    let list = |i| x(i).items().iter().map(V::num).collect::<Vec<_>>();
    match k {
        "effect" => p.effect(x(0).text(), n(1), n(2), f(3), b(4), list(5)),
        "floating" => p.floating(x(0).text(), list(1), n(2), f(3)),
        "hud" => crate::hud::Hud(p, 1.).draw(&serde_json::from_str(&x(0).text()).unwrap()),
        "save" => p.save(),
        "restore" => p.restore(),
        "begin" => p.begin(),
        "close" => p.close(),
        "matrix" => p.matrix(n(0), n(1), n(2), n(3), n(4), n(5)),
        "xx" => return N(p.xx()),
        "translate" => p.translate(n(0), n(1)),
        "scale" => p.scale(n(0), n(1)),
        "rotate" => p.rotate(n(0)),
        "point" => p.point(f(0), f(1)),
        "outline" => p.outline(n(0), n(1), n(2), n(3)),
        "ellipse" => p.ellipse(n(0), n(1), n(2), n(3), n(4), n(5)),
        "finish" => p.finish(f(0), n(1), f(2), b(3)),
        "portrait" => p.portrait(&x(0).bitmap().borrow()),
        "rect" => p.rect(f(0), f(1), f(2), f(3), n(4), f(5), b(6)),
        "image" => p.image(
            &x(0).bitmap().borrow(),
            list(1).iter().map(|v| *v as f32).collect(),
            f(2),
            f(3),
            b(4),
        ),
        "atlas" => p.atlas(),
        "cutoff" => p.cutoff(n(0) as u8, b(1)),
        "backdrop" => p.backdrop(n(0), n(1)),
        _ => panic!("surface {k}"),
    };
    U
}
