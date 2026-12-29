//! The rules, with no graphics: the numbers from today's game, who eats whom, growth, depth and the spawner.
//! A port of js/rules.js and js/stage.js.

use serde::Deserialize;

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
    pub shape_r: std::collections::HashMap<String, f32>,
    pub world_x: f32,
    pub reach: f32,
    pub combo_gap: f32,
    pub combo_max: u32,
    pub variant_chance: f64,
    pub variants: Variants,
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
}

impl Data {
    pub fn load() -> Data {
        serde_json::from_str(include_str!("../data/reef.json")).expect("data/reef.json is broken")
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
    pub fn points(&self, rank: i32, combo: u32) -> u32 {
        (10.0 * 1.6_f64.powi(rank)).round() as u32 * combo.clamp(1, self.combo_max)
    }
    /// Later parts of the climb are a little faster.
    pub fn speed_at(&self, size: i32) -> f32 {
        let band = (1 + (size - 1) * 5 / self.stage.sizes).min(5);
        1.0 + self.tuning.harder * (band - 1) as f32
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
        if f.behavior != Behavior::Puff && rng.next() < self.variant_chance {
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
        Scene { view: [-600.0, -500.0, 600.0, 500.0], player: (0.0, 0.0), size, deep }
    }

    #[test]
    fn numbers_match_the_javascript_game() {
        let d = Data::load();
        assert_eq!(d.fish.len(), 25);
        assert_eq!(d.need(1), 14.0);
        assert_eq!(d.need(11), 34.0);
        assert_eq!(d.points(0, 1), 10);
        assert_eq!(d.points(3, 2), 82);
        assert_eq!(d.points(0, 50), 80); // the combo stops at 8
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
}
