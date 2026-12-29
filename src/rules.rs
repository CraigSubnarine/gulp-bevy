//! The rules, with no graphics: the numbers from today's game, who eats whom, growth, depth and the spawner.
//! A port of js/rules.js and js/stage.js.

use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Behavior {
    Cruise,
    School,
    Skittish,
    Hunter,
    Puff,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Species {
    pub key: String,
    pub name: String,
    pub rank: i32,
    pub shape: String,
    pub behavior: Behavior,
    pub speed: f32,
    pub weight: f64,
    pub fin: u32,
    pub group: Option<[u32; 2]>,
    pub puff_by: i32,
}

#[derive(Deserialize, Debug)]
pub struct Ramp {
    pub base: f32,
    pub per: f32,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Stage {
    pub depth: f32,
    pub start: f32,
    pub len: f32,
    pub grow: f32,
    pub sizes: i32,
    pub top_rank: i32,
    pub safe: Ramp,
    pub margin: f32,
    pub need: Ramp,
    pub food: [f32; 4],
    pub food_share: f64,
    pub deep_hunters: f64,
    pub population: usize,
    pub floating: u32,
    pub view: Ramp,
}

#[derive(Deserialize, Debug)]
pub struct Player {
    pub speed: f32,
    pub turn: f32,
    pub safe: f32,
}

#[derive(Deserialize, Debug)]
pub struct Boost {
    pub speed: f32,
    pub time: f32,
    pub recharge: f32,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Tuning {
    pub spawn_every: f32,
    pub flee_range: f32,
    pub chase_range: f32,
    pub chase_time: f32,
    pub chase_rest: f32,
    pub chase_speed: f32,
    pub harder: f32,
}

#[derive(Deserialize, Debug)]
pub struct Variant {
    pub points: Option<u32>,
    pub growth: Option<f32>,
    pub stun: Option<f32>,
    pub speed: Option<f32>,
}

#[derive(Deserialize, Debug)]
pub struct Variants {
    pub golden: Variant,
    pub spiny: Variant,
    pub speedy: Variant,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Data {
    pub fish: Vec<Species>,
    pub stage: Stage,
    pub player: Player,
    pub boost: Boost,
    pub tuning: Tuning,
    pub shape_r: HashMap<String, f32>,
    pub world_x: f32,
    pub reach: f32,
    pub combo_gap: f32,
    pub combo_max: u32,
    pub variant_chance: f64,
    pub variants: Variants,
    /// For each exported picture: width, height, and where its middle is, in world units.
    pub sizes: HashMap<String, [f32; 4]>,
    pub skills: Vec<Branch>,
    pub row_cost: Vec<u32>,
    pub combos: Vec<Combo>,
    pub classes: Vec<Class>,
    pub apex: Apex,
    pub oyster: Oyster,
    pub pickups: Pickups,
    pub extras: Extras,
    pub grow_fish: Species,
    pub shards: Shards,
    pub pearls_per_point: u32,
    pub shards_per_zone: usize,
}

/// A skill's or starter's effects, as the JavaScript data writes them: numbers and switches by name.
pub type Mods = HashMap<String, serde_json::Value>;

#[derive(Deserialize, Debug)]
pub struct Branch {
    pub key: String,
    pub name: String,
    pub color: String,
    pub emblem: String,
    pub blurb: String,
    pub nodes: Vec<Skill>,
}

#[derive(Deserialize, Debug)]
pub struct Skill {
    pub id: String,
    pub name: String,
    pub row: usize,
    pub col: i32,
    pub needs: Vec<String>,
    pub icon: String,
    pub desc: String,
    pub mods: Mods,
}

#[derive(Deserialize, Debug)]
pub struct Combo {
    pub key: String,
    pub name: String,
    pub needs: Vec<String>,
    pub desc: String,
}

#[derive(Deserialize, Debug)]
pub struct Unlock {
    pub level: Option<i32>,
    pub apex: Option<bool>,
    pub portal: Option<bool>,
    pub text: String,
}

#[derive(Deserialize, Debug)]
pub struct Class {
    pub key: String,
    pub name: String,
    pub desc: String,
    pub mods: Mods,
    pub free: Option<String>,
    pub unlock: Option<Unlock>,
    pub shape: String,
}

/// What the skills and the starter add up to.
#[derive(Debug, Clone)]
pub struct Stats {
    pub speed: f32,
    pub reach: f32,
    pub growth: f32,
    pub boost_recharge: f32,
    pub boost_time: f32,
    pub boost_speed: f32,
    pub variants: f32,
    pub notice: f32,
    pub chase: f32,
    pub stun: f32,
    pub oyster_open: f32,
    pub pearl_mul: u32,
    pub shields: u32,
    pub gulps: u32,
    pub second_wind: u32,
    pub refund: f32,
    pub combo_gap: f32,
    pub combo_max: u32,
    pub boost_charges: f32,
    pub apex_damage: u32,
    pub regrow: f32,
    pub torpedo: bool,
    pub wake: bool,
    pub ghost_fin: bool,
    pub magnet: bool,
    pub iron_jaw: bool,
    pub shard_sense: bool,
    pub ink: bool,
    pub mimic: bool,
    pub oyster_proof: bool,
    /// Keys of the bonuses earned by owning a pair of skills.
    pub combos: Vec<String>,
}

impl Stats {
    pub fn has(&self, combo: &str) -> bool {
        self.combos.iter().any(|c| c == combo)
    }
    fn apply(&mut self, mods: &Mods) {
        for (key, value) in mods {
            let v = value.as_f64().unwrap_or(1.0) as f32;
            let on = value.as_bool().unwrap_or(false);
            match key.as_str() {
                "speed" => self.speed *= v,
                "reach" => self.reach *= v,
                "growth" => self.growth *= v,
                "boostRecharge" => self.boost_recharge *= v,
                "boostTime" => self.boost_time *= v,
                "boostSpeed" => self.boost_speed *= v,
                "variants" => self.variants *= v,
                "notice" => self.notice *= v,
                "chase" => self.chase *= v,
                "stun" => self.stun *= v,
                "oysterOpen" => self.oyster_open *= v,
                "pearlMul" => self.pearl_mul *= v as u32,
                "shields" => self.shields += v as u32,
                "gulps" => self.gulps += v as u32,
                "secondWind" => self.second_wind += v as u32,
                "refund" => self.refund += v,
                "comboGap" => self.combo_gap += v,
                "comboMax" => self.combo_max += v as u32,
                "apexDamage" => self.apex_damage += v as u32,
                "boostCharges" => self.boost_charges += v,
                "regrow" => self.regrow += v,
                "torpedo" => self.torpedo = on,
                "wake" => self.wake = on,
                "ghostFin" => self.ghost_fin = on,
                "magnet" => self.magnet = on,
                "ironJaw" => self.iron_jaw = on,
                "shardSense" => self.shard_sense = on,
                "ink" => self.ink = on,
                "mimic" => self.mimic = on,
                "oysterProof" => self.oyster_proof = on,
                other => panic!("data/reef.json has a skill effect the game doesn't know: {other}"),
            }
        }
    }
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Apex {
    pub head_share: f32,
    pub inv: f32,
    pub bite_points: u32,
    pub boost_damage: u32,
    pub bonus: u32,
    pub view: f32,
    pub name: String,
    pub short: String,
    pub size: f32,
    pub hp: u32,
    pub lunge: f32,
    pub tell: f32,
    pub touch: f32,
    pub phases: Vec<Vec<String>>,
    pub intro: String,
    pub rage: String,
    pub defeat: String,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bite {
    Head,
    Tail,
}

/// Where something round at `p` touches a long body centred on `a`, heading `h`: its jaws, its tail, or nowhere.
pub fn apex_contact(a: (f32, f32), h: (f32, f32), len: f32, r: f32, p: (f32, f32), pr: f32, head_share: f32) -> Option<Bite> {
    let (tx, ty) = (a.0 - h.0 * len / 2.0, a.1 - h.1 * len / 2.0);
    let s = (((p.0 - tx) * h.0 + (p.1 - ty) * h.1) / len).clamp(0.0, 1.0);
    if (p.0 - (tx + h.0 * len * s)).hypot(p.1 - (ty + h.1 * len * s)) > r + pr {
        return None;
    }
    Some(if s > head_share { Bite::Head } else { Bite::Tail })
}

pub fn apex_phase(hp: u32, max: u32, phases: usize) -> usize {
    (((1.0 - hp as f32 / max as f32) * phases as f32 + 1e-6).floor() as usize).min(phases - 1)
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Oyster {
    pub per_level: u32,
    pub closed: f32,
    pub open: f32,
    pub tell: f32,
    pub snap: f32,
    pub regrow: f32,
    pub white: u32,
    pub black: u32,
    pub black_chance: f64,
    pub black_pearls: u32,
    pub catch_tier: i32,
    pub pinch: f32,
    pub size: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shell {
    Closed,
    Open,
    /// The shiver before it snaps.
    Tell,
    Snap,
}

impl Oyster {
    pub fn phase(&self, t: f32, open_mul: f32) -> Shell {
        let open = self.open * open_mul;
        let t = t.rem_euclid(self.closed + open + self.tell + self.snap);
        if t < self.closed {
            Shell::Closed
        } else if t < self.closed + open {
            Shell::Open
        } else if t < self.closed + open + self.tell {
            Shell::Tell
        } else {
            Shell::Snap
        }
    }
}

#[derive(Deserialize, Debug)]
pub struct PickupKind {
    pub name: String,
    pub w: f64,
    pub time: Option<f32>,
    pub range: Option<f32>,
    pub speed: Option<f32>,
    pub max: Option<u32>,
}

/// The order they are rolled in, as in today's game.
pub const PICKUPS: [&str; 5] = ["shock", "shrink", "rush", "shield", "life"];

#[derive(Deserialize, Debug)]
pub struct Pickups {
    pub every: f32,
    pub life: f32,
    pub fall: f32,
    pub kinds: HashMap<String, PickupKind>,
}

impl Pickups {
    pub fn roll(&self, rng: &mut Rng) -> &'static str {
        let mut r = rng.next() * PICKUPS.iter().map(|k| self.kinds[*k].w).sum::<f64>();
        for k in PICKUPS {
            r -= self.kinds[k].w;
            if r < 0.0 {
                return k;
            }
        }
        PICKUPS[PICKUPS.len() - 1]
    }
}

#[derive(Deserialize, Debug)]
pub struct Mine {
    pub count: u32,
    pub r: f32,
    pub blast: f32,
}
#[derive(Deserialize, Debug)]
pub struct Current {
    pub count: u32,
    pub speed: f32,
}
#[derive(Deserialize, Debug)]
pub struct Falling {
    pub every: [f32; 2],
    pub warn: f32,
    pub speed: f32,
    pub stun: f32,
    pub lose: f32,
}
#[derive(Deserialize, Debug)]
pub struct Dark {
    pub base: f32,
    pub max: f32,
    pub gain: f32,
    pub fade: f32,
    pub plankton: usize,
}
#[derive(Deserialize, Debug)]
pub struct Leap {
    pub from: f32,
    pub boost: f32,
    pub min: f32,
    pub max: f32,
    pub gravity: f32,
}
#[derive(Deserialize, Debug)]
pub struct Bugs {
    pub count: usize,
    pub points: u32,
}
#[derive(Deserialize, Debug)]
pub struct Bird {
    pub warn: f32,
    pub speed: f32,
    pub every: [f32; 2],
}
#[derive(Deserialize, Debug)]
pub struct Suck {
    pub time: f32,
    pub recharge: f32,
    pub range: f32,
    pub pull: f32,
}
#[derive(Deserialize, Debug)]
pub struct Bad {
    pub share: f64,
    pub time: f32,
}
#[derive(Deserialize, Debug)]
pub struct Grow {
    pub first: f32,
    pub every: f32,
}
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Feast {
    pub time: f32,
    pub population: usize,
    pub per_fish: u32,
}
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Race {
    pub time: f32,
    pub add: f32,
    pub gates: usize,
    pub spacing: f32,
    pub r: f32,
    pub points: u32,
    pub per_second: f32,
}

#[derive(Deserialize, Debug)]
pub struct Extras {
    pub mine: Mine,
    pub current: Current,
    pub rock: Falling,
    pub dark: Dark,
    pub leap: Leap,
    pub bugs: Bugs,
    pub bird: Bird,
    pub suck: Suck,
    pub bad: Bad,
    pub grow: Grow,
    pub feast: Feast,
    pub race: Race,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Shards {
    pub wreck_from: f32,
    pub points: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Golden,
    Spiny,
    Speedy,
}

/// The seeded random generator of the JavaScript game (mulberry32): the same seed gives the same numbers.
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng(seed)
    }
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let a = self.0;
        let mut t = (a ^ (a >> 15)).wrapping_mul(a | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + self.next() as f32 * (b - a)
    }
}

/// The next fish (or school): what it is and where it arrives.
pub struct Arrival {
    pub species: usize,
    pub x: f32,
    pub y: f32,
    pub dir: f32,
    pub count: u32,
    pub variant: Option<Kind>,
    pub hunting: bool,
}

/// What the spawner needs to know about the player and the screen.
pub struct Scene {
    /// Left, bottom, right, top of what the camera shows.
    pub view: [f32; 4],
    pub player: (f32, f32),
    pub size: i32,
    pub deep: bool,
    /// How much likelier than usual rare fish are.
    pub variants: f32,
}

impl Data {
    pub fn load() -> Data {
        serde_json::from_str(include_str!("../data/reef.json")).expect("data/reef.json is broken")
    }
    /// Species number `i`; one past the reef's own fish is the Grow Fish.
    pub fn species(&self, i: usize) -> &Species {
        self.fish.get(i).unwrap_or(&self.grow_fish)
    }
    pub fn skill(&self, id: &str) -> Option<&Skill> {
        self.skills.iter().flat_map(|b| &b.nodes).find(|n| n.id == id)
    }
    pub fn class(&self, key: &str) -> &Class {
        self.classes.iter().find(|c| c.key == key).unwrap_or(&self.classes[0])
    }
    /// A skill opens once you own any one of the skills it grows from.
    pub fn can_buy(&self, owned: &[String], id: &str, points: u32) -> bool {
        self.skill(id).is_some_and(|n| {
            !owned.iter().any(|o| o == id)
                && (n.needs.is_empty() || n.needs.iter().any(|need| owned.contains(need)))
                && points >= self.row_cost[n.row]
        })
    }
    pub fn stats(&self, class: &str, owned: &[String]) -> Stats {
        let mut s = Stats {
            speed: 1.0, reach: 1.0, growth: 1.0, boost_recharge: 1.0, boost_time: 1.0, boost_speed: 1.0, variants: 1.0,
            notice: 1.0, chase: 1.0, stun: 1.0, oyster_open: 1.0, pearl_mul: 1, shields: 0, gulps: 0, second_wind: 0, refund: 0.0,
            combo_gap: self.combo_gap, combo_max: self.combo_max, boost_charges: 1.0, apex_damage: 0, regrow: 0.0, torpedo: false,
            wake: false, ghost_fin: false, magnet: false, iron_jaw: false, shard_sense: false, ink: false, mimic: false,
            oyster_proof: false, combos: vec![],
        };
        s.apply(&self.class(class).mods);
        for id in owned {
            if let Some(n) = self.skill(id) {
                s.apply(&n.mods);
            }
        }
        s.combos = self.combos.iter().filter(|c| c.needs.iter().all(|n| owned.contains(n))).map(|c| c.key.clone()).collect();
        s
    }
    pub fn length(&self, size: i32) -> f32 {
        self.stage.len * self.stage.grow.powi(size)
    }
    /// Depth: 0 at the surface, 1 at the sea floor.
    pub fn depth_at(&self, y: f32) -> f32 {
        ((self.stage.depth - y) / (2.0 * self.stage.depth)).clamp(0.0, 1.0)
    }
    pub fn y_at(&self, depth: f32) -> f32 {
        self.stage.depth - depth * 2.0 * self.stage.depth
    }
    /// How deep a fish of this size may go before the hunters come.
    pub fn safe_depth(&self, size: i32) -> f32 {
        (self.stage.safe.base + self.stage.safe.per * (size - 1) as f32).min(1.0)
    }
    /// The size a depth is safe at.
    pub fn size_for(&self, depth: f32) -> i32 {
        let s = &self.stage;
        (((depth - s.safe.base - 0.001) / s.safe.per).ceil() as i32 + 1).clamp(1, s.sizes)
    }
    /// What the meter needs to grow from this size.
    pub fn need(&self, size: i32) -> f32 {
        self.stage.need.base + self.stage.need.per * (size - 1) as f32
    }
    /// What a fish adds to the meter: fish about your size fill you most.
    pub fn growth(&self, size: i32, rank: i32) -> f32 {
        self.stage.food[(size - rank).clamp(0, 3) as usize]
    }
    /// Points for one fish come from its rank, times the combo.
    pub fn points(&self, rank: i32, combo: u32, combo_max: u32) -> u32 {
        (10.0 * 1.6_f64.powi(rank)).round() as u32 * combo.clamp(1, combo_max)
    }
    /// The climb in five parts: points are multiplied by this, and later parts are a little faster.
    pub fn level(&self, size: i32) -> u32 {
        (1 + (size - 1) * 5 / self.stage.sizes).min(5) as u32
    }
    /// Later parts of the climb are a little faster.
    pub fn speed_at(&self, size: i32) -> f32 {
        1.0 + self.tuning.harder * (self.level(size) - 1) as f32
    }

    // A species from around this rank.
    fn pick(&self, rng: &mut Rng, rank: f64) -> usize {
        let w = |f: &Species| f.weight * (-(f64::from(f.rank) - rank).powi(2) / 1.3).exp();
        let mut r = rng.next() * self.fish.iter().map(w).sum::<f64>();
        for (i, f) in self.fish.iter().enumerate() {
            r -= w(f);
            if r < 0.0 {
                return i;
            }
        }
        self.fish.len() - 1
    }

    /// The next fish, by how deep its spot is. `inside`: anywhere on screen (filling the sea at the start).
    pub fn arrival(&self, rng: &mut Rng, scene: &Scene, inside: bool) -> Arrival {
        let [x0, y0, x1, y1] = scene.view;
        let from_left = rng.next() < 0.5;
        let dir = if from_left { 1.0 } else { -1.0 };
        let edge = self.stage.depth - 80.0;
        let mut y = ((y0 + y1) / 2.0 + (rng.next() as f32 * 2.0 - 1.0) * (y1 - y0) * 0.6).clamp(-edge, edge);
        let top = f64::from(self.stage.top_rank);
        let around = (f64::from(self.depth_at(y)) * top + rng.next() * 2.0 - 1.2).clamp(0.0, top);
        let mut species = self.pick(rng, around);
        let mut hunting = false;
        let roll = rng.next();
        let size = scene.size;
        if scene.deep && roll < self.stage.deep_hunters {
            // Where you shouldn't be: something bigger comes looking, up from below.
            let big: Vec<usize> = (0..self.fish.len())
                .filter(|&i| {
                    let f = &self.fish[i];
                    f.behavior == Behavior::Hunter && f.rank > size && f.rank <= size + 4
                })
                .collect();
            if !big.is_empty() {
                species = big[((rng.next() * big.len() as f64) as usize).min(big.len() - 1)];
                hunting = true;
                y = (scene.player.1 - 150.0 - rng.next() as f32 * 350.0).clamp(-edge, edge);
            }
        } else if !scene.deep && roll < self.stage.food_share {
            // At a safe depth there is always something your size can grow on.
            let want = (f64::from(size) - 1.0 - rng.next()).max(0.0);
            species = self.pick(rng, want);
            if self.fish[species].rank >= size {
                species = self.pick(rng, 0.0);
            }
        } else if !scene.deep && self.fish[species].rank > size && rng.next() < 0.5 {
            species = self.pick(rng, f64::from((size - 2).max(0))); // and not too many mouths
        }
        let f = &self.fish[species];
        let margin = 80.0 + self.length(f.rank);
        let mut x = if inside {
            x0 + rng.next() as f32 * (x1 - x0)
        } else if from_left {
            x0 - margin
        } else {
            x1 + margin
        };
        if inside && (x - scene.player.0).abs() < 320.0 {
            x = scene.player.0 + if x < scene.player.0 { -320.0 } else { 320.0 };
        }
        let mut count = match f.group {
            Some([a, b]) => a + (rng.next() * f64::from(b - a + 1)) as u32,
            None => 1,
        };
        let mut variant = None;
        if f.behavior != Behavior::Puff && rng.next() < self.variant_chance * f64::from(scene.variants) {
            variant = Some([Kind::Golden, Kind::Spiny, Kind::Speedy][((rng.next() * 3.0) as usize).min(2)]);
            count = 1;
        }
        let limit = self.world_x + 600.0;
        Arrival { species, x: x.clamp(-limit, limit), y, dir, count, variant, hunting }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(size: i32, deep: bool) -> Scene {
        Scene { view: [-600.0, -500.0, 600.0, 500.0], player: (0.0, 0.0), size, deep, variants: 1.0 }
    }

    #[test]
    fn numbers_match_the_javascript_game() {
        let d = Data::load();
        assert_eq!(d.fish.len(), 25);
        assert_eq!(d.need(1), 14.0);
        assert_eq!(d.need(11), 34.0);
        assert_eq!(d.points(0, 1, 8), 10);
        assert_eq!(d.points(3, 2, 8), 82);
        assert_eq!(d.points(0, 50, 8), 80); // the combo stops at 8
        assert!((d.length(1) - 53.82).abs() < 0.01);
    }

    #[test]
    fn every_size_has_food_and_a_way_to_grow() {
        let d = Data::load();
        for size in 1..d.stage.sizes {
            assert!(d.fish.iter().any(|f| f.rank < size), "nothing to eat at size {size}");
            assert!(d.fish.iter().any(|f| f.rank == size - 1 && d.growth(size, f.rank) > 0.0));
            assert_eq!(d.growth(size, size), 0.0);
        }
    }

    #[test]
    fn depth_and_size_agree() {
        let d = Data::load();
        assert!((d.depth_at(d.y_at(0.3)) - 0.3).abs() < 1e-4);
        for size in 1..=d.stage.sizes {
            assert_eq!(d.size_for(d.safe_depth(size)), size);
            assert!(d.depth_at(d.stage.depth - d.stage.start) < d.safe_depth(size));
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_sea() {
        let d = Data::load();
        let run = |seed| {
            let mut rng = Rng::new(seed);
            (0..50).map(|_| d.arrival(&mut rng, &scene(3, false), false)).map(|a| (a.species, a.x as i32, a.y as i32)).collect::<Vec<_>>()
        };
        assert_eq!(run(7), run(7));
        assert_ne!(run(7), run(8));
        // The first numbers of mulberry32 for seed 1, as the JavaScript game gives them.
        let mut rng = Rng::new(1);
        assert!((rng.next() - 0.627_073_940_588_161_3).abs() < 1e-12);
    }

    #[test]
    fn the_sea_feeds_a_small_fish_and_hunts_a_deep_one() {
        let d = Data::load();
        let mut rng = Rng::new(3);
        let food = (0..1000).filter(|_| d.fish[d.arrival(&mut rng, &scene(1, false), false).species].rank < 1).count();
        assert!(food > 350, "only {food} in 1000 are food at size 1");
        let hunters: Vec<_> = (0..1000).map(|_| d.arrival(&mut rng, &scene(2, true), false)).filter(|a| a.hunting).collect();
        assert!(hunters.len() > 300);
        for a in hunters {
            let f = &d.fish[a.species];
            assert!(f.behavior == Behavior::Hunter && f.rank > 2 && f.rank <= 6 && a.y < 0.0);
        }
    }

    #[test]
    fn skills_and_starters_add_up() {
        let d = Data::load();
        assert_eq!(d.skills.iter().map(|b| b.nodes.len()).sum::<usize>(), 30);
        for b in &d.skills {
            for n in &b.nodes {
                d.stats("shark", std::slice::from_ref(&n.id)); // every effect is one the game knows
                assert!(n.needs.iter().all(|x| d.skill(x).is_some()));
            }
        }
        assert!((d.stats("shark", &[]).reach - 1.12).abs() < 1e-6);
        assert_eq!(d.stats("orca", &["shellUp".into()]).shields, 2);
        assert!(d.stats("shark", &["quickCharge".into(), "frenzy".into()]).has("frenzyFuel"));
        assert!(d.can_buy(&[], "bigMouth", 1) && !d.can_buy(&[], "glutton", 9) && !d.can_buy(&[], "bigMouth", 0));
    }

    #[test]
    fn oysters_and_the_moray_follow_their_rules() {
        let d = Data::load();
        assert_eq!(d.oyster.phase(0.0, 1.0), Shell::Closed);
        assert_eq!(d.oyster.phase(3.1, 1.0), Shell::Open);
        assert_eq!(d.oyster.phase(5.6, 1.0), Shell::Tell);
        assert_eq!(d.oyster.phase(6.2, 1.0), Shell::Snap);
        let hit = |x| apex_contact((0.0, 0.0), (1.0, 0.0), 100.0, 8.0, (x, 0.0), 4.0, d.apex.head_share);
        assert_eq!(hit(40.0), Some(Bite::Head));
        assert_eq!(hit(-40.0), Some(Bite::Tail));
        assert_eq!(hit(90.0), None);
        assert_eq!([6, 3, 1].map(|hp| apex_phase(hp, 6, 2)), [0, 1, 1]);
    }
}
