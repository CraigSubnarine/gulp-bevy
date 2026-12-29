// The game itself: you, the other fish, who eats whom, growing, and the camera. From js/game.js and js/stage.js.
use bevy::{camera::ScalingMode, ecs::system::SystemParam, prelude::*};

use crate::{
    art::{thing, Pictures},
    bonus::Bonus,
    controls::Controls,
    fish::{self, Art, FishMaterial, Swimmer, BOX},
    rules::{Behavior, Data, Kind, Rng, Scene, Stats},
    sea::{self, Bubble, Circles},
};

#[derive(Resource)]
pub struct Rules(pub Data);

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Phase {
    /// The very first frame: on to choosing a starter, or straight in.
    #[default]
    Start,
    /// Choosing your starter.
    Pick,
    /// About to build a fresh sea; then building it (within one frame).
    Fresh,
    Building,
    Playing,
    Paused,
    /// The skill tree.
    Tree,
    /// Being swallowed.
    Dying,
    Over,
    /// The Moray is beaten and the portal is open: the reef is finished.
    Won,
}

/// How far you have ever got, which opens new starters.
#[derive(Resource, Default, Clone)]
pub struct Progress {
    pub best_level: u32,
    pub apex_beaten: bool,
    pub portals: u32,
}

/// Something that would have eaten, blown up or snatched you.
pub struct Hurt {
    pub name: String,
    /// The whole sentence, when "Eaten by a ..." is not it.
    pub how: Option<&'static str>,
    pub at: Vec2,
}

#[derive(Resource)]
pub struct Run {
    pub phase: Phase,
    pub class: String,
    pub owned: Vec<String>,
    pub stats: Stats,
    pub points: u32,
    pub size: i32,
    pub meter: f32,
    /// Food not yet in the meter.
    pub belly: f32,
    pub score: u32,
    pub combo: u32,
    pub combo_time: f32,
    pub eaten: u32,
    pub deep: bool,
    pub charge: f32,
    pub eaten_by: String,
    pub banner: (String, String, f32),
    /// Seconds in the current phase.
    pub clock: f32,
    pub time: f32,
    pub boost: f32,
    pub safe: f32,
    pub stun: f32,
    pub sting: f32,
    pub ghost: f32,
    pub pulse: f32,
    pub confused: f32,
    pub shields: u32,
    regrow: f32,
    pub gulps: u32,
    winds_used: u32,
    pub lives: u32,
    /// The power-up you hold and how long it has left.
    pub power: Option<(&'static str, f32)>,
    ink: f32,
    pub pearls: u32,
    pub shards: Vec<bool>,
    pub apex_done: bool,
    pub bonus: Option<Bonus>,
    pub bonus_next: Option<&'static str>,
    pub tree_wait: f32,
    pub hurts: Vec<Hurt>,
    spawn_wait: f32,
    pub length: f32,
    pub rng: Rng,
    pub seed: u32,
    pub wreck_x: f32,
    pub lair_x: f32,
    games: u32,
}

impl Run {
    pub fn new(data: &Data, class: &str) -> Self {
        Run {
            phase: Phase::Start, class: class.to_string(), owned: vec![], stats: data.stats(class, &[]), points: 0, size: 1,
            meter: 0.0, belly: 0.0, score: 0, combo: 0, combo_time: 0.0, eaten: 0, deep: false, charge: 1.0, eaten_by: String::new(),
            banner: (String::new(), String::new(), 0.0), clock: 0.0, time: 0.0, boost: 0.0, safe: 0.0, stun: 0.0, sting: 0.0,
            ghost: 0.0, pulse: 0.0, confused: 0.0, shields: 0, regrow: 0.0, gulps: 0, winds_used: 0, lives: 0, power: None,
            ink: 0.0, pearls: 0, shards: vec![false; data.shards_per_zone], apex_done: false, bonus: None, bonus_next: None,
            tree_wait: 0.0, hurts: vec![], spawn_wait: 0.0, length: data.length(1), rng: Rng::new(1), seed: 1,
            wreck_x: data.world_x * 0.5, lair_x: -data.world_x * 0.55, games: 0,
        }
    }
    pub fn say(&mut self, title: &str, sub: String, seconds: f32) {
        self.banner = (title.to_string(), sub, seconds);
    }
    pub fn go(&mut self, phase: Phase) {
        self.phase = phase;
        self.clock = 0.0;
    }
    pub fn shard_count(&self) -> usize {
        self.shards.iter().filter(|s| **s).count()
    }
    pub fn feast(&self) -> bool {
        self.bonus.as_ref().is_some_and(|b| b.kind == "feast")
    }
    pub fn second_wind(&self) -> bool {
        self.stats.second_wind > self.winds_used
    }
    /// The sea moves (and you can be hurt) only now.
    pub fn live(&self) -> bool {
        self.phase == Phase::Playing
    }
    /// Frozen: paused, or a screen is up over the sea.
    pub fn still(&self) -> bool {
        matches!(self.phase, Phase::Paused | Phase::Tree | Phase::Pick | Phase::Won)
    }
    /// A new skill, with what it adds right away.
    pub fn learn(&mut self, data: &Data, id: &str) -> bool {
        if !data.can_buy(&self.owned, id, self.points) {
            return false;
        }
        self.points -= data.row_cost[data.skill(id).map_or(0, |n| n.row)];
        let before = self.stats.clone();
        self.owned.push(id.to_string());
        self.stats = data.stats(&self.class, &self.owned);
        self.shields += self.stats.shields - before.shields;
        self.gulps += self.stats.gulps - before.gulps;
        true
    }
}

/// What the camera shows: centre and size, in world units.
#[derive(Resource)]
pub struct View {
    at: Vec2,
    size: Vec2,
}

impl Default for View {
    fn default() -> Self {
        View { at: Vec2::ZERO, size: Vec2::new(1800.0, 1247.0) }
    }
}

impl View {
    pub fn centre(&self) -> Vec2 {
        self.at
    }
    pub fn size(&self) -> Vec2 {
        self.size
    }
    /// Left, bottom, right, top.
    pub fn edges(&self) -> [f32; 4] {
        let (a, b) = (self.at - self.size / 2.0, self.at + self.size / 2.0);
        [a.x, a.y, b.x, b.y]
    }
}

#[derive(Component)]
pub struct Me;

/// Cleared away when a new game starts.
#[derive(Component, Default)]
pub struct Round;

/// A fish of the sea.
#[derive(Component)]
pub struct Prey {
    pub species: usize,
    kind: Option<Kind>,
    /// Its size on the ladder now (a puffer's grows when it puffs up).
    pub tier: i32,
    base_tier: i32,
    pub dir: f32,
    pub length: f32,
    pub chase: f32,
    pub rest: f32,
    puff: f32,
    puff_time: f32,
    stuck: f32,
    flipped: f32,
    climb: f32,
    wobble: f32,
    /// Knocked limp (Shock, Wake).
    pub stun: f32,
    /// Shrunk into food (Shrink).
    pub shrink: f32,
    /// Its drawn scale.
    scale: f32,
    /// Green and purple: eating one flips your controls.
    bad: bool,
    /// The Grow Fish.
    pub grow: bool,
}

#[cfg(test)]
impl Prey {
    pub fn tier(&self) -> i32 {
        self.tier
    }
}

#[derive(Component)]
pub struct Spikes(f32);
#[derive(Component)]
pub struct Warning;
/// A shield bubble or the glow of a power around you.
#[derive(Component)]
pub struct Aura(u8);

pub fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

// Pausing, finishing the run and starting again.
pub fn menu(time: Res<Time>, rules: Res<Rules>, progress: Res<Progress>, controls: Res<Controls>, mut run: ResMut<Run>) {
    let dt = time.delta_secs().min(0.05);
    if !run.still() {
        run.clock += dt;
        run.banner.2 -= dt;
    } else if run.phase != Phase::Paused {
        run.clock += dt;
    }
    let choose = rules.0.classes.iter().filter(|c| unlocked(c, &progress)).count() > 1;
    match run.phase {
        Phase::Start => run.go(if choose { Phase::Pick } else { Phase::Fresh }),
        Phase::Playing if controls.pause => run.go(Phase::Paused),
        Phase::Playing if controls.skills && run.points > 0 && run.bonus.is_none() => run.go(Phase::Tree),
        Phase::Paused if controls.pause || controls.tap => run.go(Phase::Playing),
        Phase::Dying if run.clock > 1.2 => run.go(Phase::Over),
        Phase::Over | Phase::Won if run.clock > 0.9 && (controls.tap || controls.boost) => run.go(if choose { Phase::Pick } else { Phase::Fresh }),
        Phase::Playing if run.tree_wait > 0.0 => {
            run.tree_wait -= dt;
            if run.tree_wait <= 0.0 {
                run.go(Phase::Tree);
            }
        }
        _ => {}
    }
}

pub fn unlocked(class: &crate::rules::Class, progress: &Progress) -> bool {
    match &class.unlock {
        None => true,
        Some(u) if u.level.is_some() => progress.best_level >= u.level.unwrap_or(0) as u32,
        Some(u) if u.apex.is_some() => progress.apex_beaten,
        Some(_) => progress.portals > 0,
    }
}

// How tall a slice of sea the camera shows for a fish this long.
fn view_height(rules: &Data, length: f32) -> f32 {
    rules.stage.view.base + rules.stage.view.per * length
}
fn view_size(window: &Window, height: f32) -> Vec2 {
    let aspect = (window.width() / window.height().max(1.0)).min(2.3);
    let real = window.width() / window.height().max(1.0);
    // A very wide window shows a little less height, not more sea than a phone held sideways.
    let height = height * (aspect / real);
    Vec2::new(height * real, height)
}

// The time of day in milliseconds, used only to seed each new sea.
#[cfg(target_arch = "wasm32")]
fn now() -> u64 {
    js_sys::Date::now() as u64
}
#[cfg(test)]
fn now() -> u64 {
    42 // the same sea every time the tests run
}
#[cfg(all(not(target_arch = "wasm32"), not(test)))]
fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

// A new game: forget the last one and decide where the wreck and the Moray's rock are.
pub fn begin(mut commands: Commands, rules: Res<Rules>, mut run: ResMut<Run>, old: Query<Entity, With<Round>>) {
    if run.phase != Phase::Fresh {
        return;
    }
    let data = &rules.0;
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let games = run.games + 1;
    let seed = (now() as u32).wrapping_add(games);
    let class = run.class.clone();
    *run = Run { phase: Phase::Building, games, seed, rng: Rng::new(seed), safe: data.player.safe, ..Run::new(data, &class) };
    let mut layout = Rng::new(seed ^ 0x57ec);
    let side = if layout.next() < 0.5 { -1.0 } else { 1.0 };
    run.wreck_x = side * (data.world_x - 1300.0).min(data.world_x * (data.shards.wreck_from + layout.next() as f32 * 0.5));
    run.lair_x = -side * (data.world_x - 1200.0).min(data.world_x * 0.55);
    if let Some(free) = data.class(&class).free.clone() {
        run.owned.push(free);
    }
    run.stats = data.stats(&class, &run.owned);
    (run.shields, run.gulps, run.charge) = (run.stats.shields, run.stats.gulps, run.stats.boost_charges);
    run.say("SUNNY REEF", "Eat smaller fish. Grow to go deeper".into(), 3.0);
}

// What it takes to add a fish to the sea.
#[derive(SystemParam)]
pub struct Sea<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub art: Res<'w, Art>,
    pub circles: Res<'w, Circles>,
    pub materials: ResMut<'w, Assets<FishMaterial>>,
}

impl Sea<'_, '_> {
    /// One fish of this species, facing `dir`.
    pub fn fish(&mut self, data: &Data, run: &mut Run, species: usize, at: Vec2, dir: f32, kind: Option<Kind>, tier: i32) -> Entity {
        let s = data.species(species);
        let length = data.length(tier) * if s.behavior == Behavior::Puff { 0.9 } else { 1.0 };
        let mut at = at;
        let mut velocity = Vec2::new(dir * s.speed, 0.0);
        push_out(&mut at, &mut velocity, length * data.shape_r[&s.shape], &self.circles.0); // never born inside a rock
        let z = 1.0 + s.rank as f32 * 0.2 + run.rng.range(0.0, 0.1);
        let prey = Prey {
            species, kind, tier, base_tier: tier, dir, length, chase: 0.0, rest: 0.0, puff: 0.0, puff_time: -2.0, stuck: 0.0,
            flipped: -9.0, climb: 0.0, wobble: run.rng.range(0.0, 6.0), stun: 0.0, shrink: 0.0, scale: 1.0, bad: false, grow: false,
        };
        let puffer = s.behavior == Behavior::Puff;
        let entity = fish::spawn(&mut self.commands, &self.art, &mut self.materials, &s.key, at.extend(z), length, dir)
            .insert((prey, Round))
            .entry::<Swimmer>()
            .and_modify(move |mut f| {
                f.velocity = velocity;
                f.tint = if kind == Some(Kind::Golden) { 1.0 } else { 0.0 };
            })
            .entity()
            .id();
        if puffer || kind == Some(Kind::Spiny) {
            let colour = if puffer { s.fin } else { 0xff7a2a };
            let [_, r, g, b] = colour.to_be_bytes();
            let scale = if puffer { 0.0 } else { 1.0 };
            self.commands.entity(entity).with_child((
                Sprite { image: self.art.spikes[&s.shape].clone(), custom_size: Some(Vec2::splat(BOX)), color: Color::srgb_u8(r, g, b), ..default() },
                Transform::from_xyz(0.0, 0.0, -0.001).with_scale(Vec3::splat(scale)),
                Spikes(scale),
            ));
        }
        entity
    }

    /// A new fish (or a school) arrives from just past the edge of the screen (`inside`: anywhere on it).
    pub fn arrive(&mut self, data: &Data, run: &mut Run, view: &View, player: Vec2, inside: bool) {
        let scene = Scene { view: view.edges(), player: (player.x, player.y), size: run.size, deep: run.deep, variants: run.stats.variants };
        let mut n = data.arrival(&mut run.rng, &scene, inside);
        if run.feast() {
            // The feast is all food: nothing that hunts, puffs up or stings, and nothing your size or bigger.
            let food: Vec<usize> = (0..data.fish.len())
                .filter(|&i| data.fish[i].rank < run.size && !matches!(data.fish[i].behavior, Behavior::Hunter | Behavior::Puff))
                .collect();
            n.species = food[((run.rng.next() * food.len() as f64) as usize).min(food.len() - 1)];
            n.variant = n.variant.filter(|v| *v != Kind::Spiny);
            n.count = n.count.max(2);
            n.hunting = false;
        }
        let s = &data.fish[n.species];
        let (rank, special) = (s.rank, s.behavior == Behavior::Puff);
        for _ in 0..n.count {
            let limit = data.stage.depth - 40.0;
            let y = (n.y + run.rng.range(-70.0, 70.0)).clamp(-limit, limit);
            let x = n.x - n.dir * run.rng.range(0.0, 160.0);
            let bad = n.variant.is_none() && rank < run.size && !special && run.rng.next() < data.extras.bad.share;
            let chase = if n.hunting { data.tuning.chase_time } else { 0.0 };
            let entity = self.fish(data, run, n.species, Vec2::new(x, y), n.dir, n.variant, rank);
            if bad || chase > 0.0 {
                self.commands.entity(entity).entry::<Prey>().and_modify(move |mut p| (p.bad, p.chase) = (bad, chase));
            }
            if bad {
                self.commands.entity(entity).entry::<Swimmer>().and_modify(|mut f| f.tint = 2.0);
            }
        }
    }
}

// You, and the first fish.
#[allow(clippy::too_many_arguments)]
pub fn populate(
    mut sea: Sea,
    rules: Res<Rules>,
    pictures: Res<Pictures>,
    window: Single<&Window>,
    mut run: ResMut<Run>,
    mut view: ResMut<View>,
    camera: Single<&mut Transform, With<Camera2d>>,
) {
    if run.phase != Phase::Building {
        return;
    }
    let data = &rules.0;
    let at = Vec2::new(0.0, data.stage.depth - data.stage.start);
    let key = format!("class-{}", run.class);
    let me = fish::spawn(&mut sea.commands, &sea.art, &mut sea.materials, &key, at.extend(5.0), run.length, 1.0)
        .insert((Me, Round))
        .entry::<Swimmer>()
        .and_modify(|mut f| (f.turn_rate, f.steered) = (11.0, true))
        .entity()
        .id();
    // The shield bubble (0) and the blue glow of Rush (1), sized in body lengths.
    for (i, name, scale) in [(0u8, "things/pickup-shield", 0.0105), (1, "things/pickup-rush", 0.012)] {
        let (mut sprite, transform) = thing(&rules, &pictures, name, Vec3::new(0.0, 0.0, -0.002), scale);
        sprite.color = Color::WHITE.with_alpha(0.45);
        sea.commands.entity(me).with_child((sprite, transform, Aura(i), Visibility::Hidden));
    }
    view.at = at;
    view.size = view_size(&window, view_height(data, run.length));
    camera.into_inner().translation = at.extend(0.0);
    for _ in 0..18 {
        sea.arrive(data, &mut run, &view, at, true);
    }
    run.go(Phase::Playing);
}

// Keeps something round out of the rocks, sliding along them. A few passes: in the notch between two rocks,
// leaving one can push you into the other.
fn push_out(at: &mut Vec2, velocity: &mut Vec2, radius: f32, circles: &[(Vec2, f32)]) -> bool {
    let mut hit = false;
    for _ in 0..12 {
        let mut moved = false;
        for &(c, r) in circles {
            let away = *at - c;
            let reach = radius + r;
            if away.x.abs() >= reach || away.y.abs() >= reach || away.length_squared() >= reach * reach {
                continue;
            }
            let out = away.try_normalize().unwrap_or(Vec2::Y);
            *at = c + out * reach;
            let into = velocity.dot(out);
            if into < 0.0 {
                *velocity -= out * into;
            }
            (hit, moved) = (true, true);
        }
        if !moved {
            break;
        }
    }
    hit
}

#[allow(clippy::too_many_arguments)]
pub fn swim_player(
    mut commands: Commands,
    time: Res<Time>,
    rules: Res<Rules>,
    controls: Res<Controls>,
    circles: Res<Circles>,
    bubble: Res<Bubble>,
    view: Res<View>,
    mut run: ResMut<Run>,
    player: Single<(&mut Swimmer, &mut Transform, &mut Visibility, &Children), With<Me>>,
    mut auras: Query<(&Aura, &mut Visibility), Without<Me>>,
) {
    if run.still() {
        return;
    }
    let data = &rules.0;
    let dt = time.delta_secs().min(0.05);
    let (mut fish, mut transform, mut seen, children) = player.into_inner();
    run.time += dt;
    run.combo_time -= dt;
    run.safe -= dt;
    run.sting -= dt;
    run.ghost -= dt;
    run.ink -= dt;
    run.confused -= dt;
    run.pulse = (run.pulse - dt * 5.0).max(0.0);
    run.length += (data.length(run.size) - run.length) * (dt * 4.0).min(1.0);
    fish.length = run.length * (1.0 + 0.15 * run.pulse);
    fish.rim = (0.036, LinearRgba::WHITE);
    let shield = run.shields > 0;
    let rush = matches!(run.power, Some(("rush", _)));
    for child in children.iter() {
        if let Ok((aura, mut v)) = auras.get_mut(child) {
            *v = if if aura.0 == 0 { shield } else { rush } { Visibility::Inherited } else { Visibility::Hidden };
        }
    }
    if matches!(run.phase, Phase::Dying | Phase::Over) {
        let left = (1.0 - run.clock * 3.0).max(0.0); // swallowed: shrinking away
        fish.length *= left;
        *seen = if run.phase == Phase::Dying { Visibility::Inherited } else { Visibility::Hidden };
        return;
    }
    // Blink while nothing can eat you.
    *seen = if run.safe > 0.0 && run.safe < 50.0 && (run.time * 8.0) % 2.0 >= 1.5 { Visibility::Hidden } else { Visibility::Inherited };

    let st = run.stats.clone();
    let mut at = transform.translation.truncate();
    let mut stick = controls.stick(at);
    if run.confused > 0.0 {
        stick = -stick;
    }
    let own = data.player.speed * st.speed;
    let (mut speed, mut turn) = (own, data.player.turn);
    if controls.boost && run.charge >= 1.0 {
        let way = if stick.length() < 0.2 { Vec2::new(fish.face, 0.0) } else { stick.normalize() };
        fish.velocity = way * own * data.boost.speed * st.boost_speed;
        run.boost = data.boost.time * st.boost_time;
        run.charge -= 1.0;
        if st.ghost_fin {
            run.ghost = run.boost + 2.0;
        }
        sea::burst(&mut commands, &bubble, at, 14, 160.0);
    }
    if run.boost > 0.0 {
        run.boost -= dt;
        speed *= data.boost.speed * st.boost_speed;
        turn *= 2.0;
        stick = if stick.length() < 0.2 { fish.velocity.normalize_or_zero() } else { stick.normalize() };
    } else {
        run.charge = (run.charge + dt / (data.boost.recharge * st.boost_recharge)).min(st.boost_charges);
    }
    if st.regrow > 0.0 && run.shields < st.shields {
        run.regrow += dt;
        if run.regrow >= st.regrow {
            run.shields += 1;
            run.regrow = 0.0;
            sea::popup(&mut commands, "SHIELD REGROWN".into(), at + Vec2::Y * run.length, view.size.y, Color::srgb(0.6, 1.0, 0.8));
        }
    } else {
        run.regrow = 0.0;
    }
    if run.stun > 0.0 {
        run.stun -= dt;
        speed *= 0.3;
    }
    if let Some((kind, left)) = run.power {
        run.power = (left > dt).then_some((kind, left - dt));
        if kind == "rush" {
            speed *= data.pickups.kinds["rush"].speed.unwrap_or(1.0);
        }
    }
    // Turn the moment you steer the other way, without waiting for the fish to slow down.
    if stick.x.abs() > 0.1 {
        fish.face = stick.x.signum();
    }
    let goal = stick * speed;
    let v = fish.velocity;
    let leap = &data.extras.leap;
    let top = data.stage.depth - run.length * 0.25;
    let edge = data.world_x - 40.0;
    let radius = run.length * data.shape_r[&data.class(&run.class).shape];
    if at.y > top + 1.0 {
        // Out of the water: gravity has you, the stick only nudges.
        fish.velocity.x = v.x + (goal.x - v.x) * (dt * 1.5).min(1.0);
        fish.velocity.y = v.y - leap.gravity * dt;
        at += fish.velocity * dt;
        at.x = at.x.clamp(-edge, edge);
        if fish.velocity.y < 0.0 && at.y <= top + 1.0 {
            at.y = top;
            fish.velocity.y *= 0.5;
            sea::burst(&mut commands, &bubble, Vec2::new(at.x, data.stage.depth), 26, 260.0);
        }
    } else {
        fish.velocity = v + (goal - v) * (dt * turn).min(1.0);
        at += fish.velocity * dt;
        at = at.clamp(Vec2::new(-edge, -data.stage.depth + run.length * 0.25), Vec2::new(edge, top));
        if run.bonus.is_none() && at.y >= top && fish.velocity.y > leap.from {
            // Hit the surface fast enough and you jump.
            fish.velocity.y = (fish.velocity.y * leap.boost).clamp(leap.min, leap.max);
            at.y = top + 2.0;
            run.boost = 0.0;
            sea::burst(&mut commands, &bubble, Vec2::new(at.x, data.stage.depth), 26, 260.0);
        }
        push_out(&mut at, &mut fish.velocity, radius, &circles.0);
    }
    transform.translation = at.extend(transform.translation.z);

    // Too deep for your size? The hunters hear about it.
    let limit = data.y_at(data.safe_depth(run.size));
    let was = run.deep;
    run.deep = run.live() && run.bonus.is_none() && at.y < limit - if was { 20.0 } else { data.stage.margin } && run.size < data.stage.sizes;
    if run.deep && !was {
        let safe_at = data.size_for(data.depth_at(at.y));
        run.say("TOO DEEP!", format!("Hunters are on to you. Swim up, or grow to size {safe_at}"), 2.4);
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn swim_prey(
    mut commands: Commands,
    time: Res<Time>,
    rules: Res<Rules>,
    circles: Res<Circles>,
    bubble: Res<Bubble>,
    view: Res<View>,
    mut run: ResMut<Run>,
    player: Single<(&Transform, &Swimmer), With<Me>>,
    mut prey: Query<(&mut Prey, &mut Swimmer, &mut Transform, Option<&Children>), Without<Me>>,
    mut spikes: Query<(&Spikes, &mut Transform), (Without<Prey>, Without<Me>)>,
    warnings: Query<Entity, With<Warning>>,
) {
    for w in &warnings {
        commands.entity(w).despawn();
    }
    if run.still() {
        return;
    }
    let data = &rules.0;
    let dt = time.delta_secs().min(0.05);
    let t = run.time;
    let me = player.0.translation.truncate();
    let my_speed = player.1.velocity.length();
    let st = run.stats.clone();
    let live = run.live() && run.bonus.is_none();
    let faster = data.speed_at(run.size);
    let tune = &data.tuning;
    let ghosted = (st.has("ghost") && run.boost > 0.0) || run.ghost > 0.0;
    let still = st.mimic && my_speed < 40.0;
    for (mut f, mut fish, mut transform, children) in &mut prey {
        let s = data.species(f.species);
        let mut at = transform.translation.truncate();
        let speedy = f.kind == Some(Kind::Speedy);
        let sp = s.speed * faster * if speedy { data.variants.speedy.speed.unwrap_or(1.0) } else { 1.0 };
        let (mut goal, mut rate) = (Vec2::new(f.dir * sp, (t * 0.8 + f.wobble).sin() * sp * 0.25), 2.5);
        let to = me - at;
        let d = to.length().max(1.0);
        f.shrink -= dt;
        f.stun -= dt;
        let stunned = f.stun > 0.0;
        let small = if f.shrink > 0.0 { 2 } else { 0 };
        if s.behavior == Behavior::Puff {
            // Swells up (and becomes dangerous) when you swim close, then slowly shrinks.
            f.puff_time -= dt;
            if live && f.puff_time <= -1.5 && d < 200.0 + run.length * 0.5 {
                f.puff_time = 2.6;
            }
            let want = if f.puff_time > 0.5 { 1.0 } else { 0.0 };
            f.puff += (want - f.puff) * (dt * if want > 0.5 { 9.0 } else { 3.0 }).min(1.0);
            f.tier = if f.puff > 0.5 && !st.iron_jaw { s.rank + s.puff_by } else { s.rank };
            goal *= 1.0 - f.puff * 0.8;
        } else {
            f.tier = f.base_tier - small; // shrunk: from one size bigger than you to one smaller
        }
        let flees = matches!(s.behavior, Behavior::Skittish | Behavior::School) || speedy;
        if live && flees && !stunned && run.size > f.tier && d < tune.flee_range * if speedy { 1.5 } else { 1.0 } {
            goal = -to / d * sp * 1.7; // swim away from you
            rate = 5.0;
            if goal.x != 0.0 {
                f.dir = goal.x.signum();
            }
        }
        if s.behavior == Behavior::Hunter && stunned {
            f.chase = 0.0;
        } else if s.behavior == Behavior::Hunter {
            f.rest -= dt;
            let hunts = f.tier > run.size;
            if f.chase > 0.0 && live && hunts && !ghosted {
                f.chase -= dt;
                let cs = (tune.chase_speed * faster * if run.deep { 1.12 } else { 1.0 }).min(0.95) * data.player.speed;
                goal = to / d * cs;
                rate = 4.0;
                if f.chase <= 0.0 {
                    f.rest = tune.chase_rest;
                    if fish.velocity.x != 0.0 {
                        f.dir = fish.velocity.x.signum();
                    }
                }
            } else if live && hunts && !ghosted && !still && f.rest <= 0.0 && d < tune.chase_range * st.notice * if run.deep { 2.2 } else { 1.0 } && run.safe <= 0.0 {
                if st.ink && run.ink <= 0.0 {
                    run.ink = 10.0;
                    f.rest = tune.chase_rest * 2.0;
                    sea::popup(&mut commands, "INK!".into(), me + Vec2::Y * run.length, view.size.y, Color::srgb(0.8, 0.7, 1.0));
                    sea::burst(&mut commands, &bubble, me, 16, 120.0);
                } else {
                    f.chase = tune.chase_time * st.chase;
                }
            } else {
                f.chase = 0.0;
            }
            if run.deep {
                f.rest = f.rest.min(1.0); // no letting up down here
            }
        }
        if f.chase <= 0.0 && rate < 5.0 && run.bonus.is_none() {
            // Drift back to their own depth.
            let home = data.y_at(s.rank as f32 / data.stage.top_rank as f32);
            goal.y += ((home - at.y) * 0.15).clamp(-sp, sp) * if s.rank > 1 { 0.6 } else { 0.3 };
        }
        if stunned {
            goal = Vec2::new(goal.x * 0.1, -30.0); // limp: drifting and sinking slowly
            rate = 3.0;
        }
        if rate < 5.0 {
            // Calm fish swim over or under a rock in their way.
            for &(c, r) in &circles.0 {
                let a = c - at;
                let reach = r + f.length * 0.5 + 160.0;
                if a.x.abs() < reach && a.y.abs() < reach && a.x * goal.x > 0.0 && a.length() < reach {
                    goal.y += if at.y >= c.y { 1.0 } else { -1.0 } * sp * 1.4;
                }
            }
        }
        if f.climb > 0.0 {
            f.climb -= dt;
            goal.y = sp * 1.6;
        }
        let v = fish.velocity;
        fish.velocity = v + (goal - v) * (dt * rate).min(1.0);
        at += fish.velocity * dt;
        let lim = data.stage.depth - f.length * 0.3;
        if at.y.abs() > lim {
            at.y = at.y.signum() * lim;
            fish.velocity.y = 0.0;
        }
        let radius = f.length * data.shape_r[&s.shape] * (1.0 + 0.7 * f.puff);
        if push_out(&mut at, &mut fish.velocity, radius, &circles.0) && rate < 5.0 {
            // A calm fish stuck on a rock turns back.
            f.stuck += dt;
            if f.stuck > 0.4 {
                f.dir = -f.dir;
                f.stuck = 0.0;
                if t - f.flipped < 2.0 {
                    f.climb = 1.2; // wedged between rocks: swim up and out
                }
                f.flipped = t;
            }
        } else {
            f.stuck = 0.0;
        }
        transform.translation = at.extend(transform.translation.z);
        f.scale += (if small > 0 { 0.55 } else { 1.0 } - f.scale) * (dt * 6.0).min(1.0);
        fish.length = f.length * (1.0 + 0.7 * f.puff) * f.scale;
        fish.limp = stunned;
        // Red round anything near that can eat you.
        let threat = run.live() && f.tier > run.size && d < 550.0 + f.length / 2.0;
        fish.rim = if threat {
            (0.035 + 0.015 * (t * 9.0).sin(), LinearRgba::rgb(1.0, 0.014, 0.014))
        } else if f.grow {
            (0.03 + 0.01 * (t * 6.0).sin(), LinearRgba::rgb(1.0, 0.75, 0.1))
        } else if speedy {
            (0.03, LinearRgba::rgb(0.02, 0.33, 1.0))
        } else if small > 0 {
            (0.03, LinearRgba::rgb(0.45, 0.15, 1.0))
        } else {
            (0.0, LinearRgba::WHITE)
        };
        for child in children.iter().flat_map(|c| c.iter()) {
            if let Ok((spike, mut st)) = spikes.get_mut(child) {
                st.scale = Vec3::splat(spike.0.max(f.puff));
            }
        }
        // A "!" for the first moment of a chase.
        if f.chase > tune.chase_time * st.chase - 1.2 {
            commands.spawn((
                Text2d::new("!"),
                TextFont { font_size: FontSize::Px(64.0), ..default() },
                TextColor(Color::srgb_u8(0xff, 0x3b, 0x3b)),
                TextShadow { offset: Vec2::new(4.0, 4.0), ..default() },
                Transform::from_xyz(at.x, at.y + f.length * 0.5 + 45.0, 9.0),
                Warning,
                Round,
            ));
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn collide(
    mut commands: Commands,
    rules: Res<Rules>,
    bubble: Res<Bubble>,
    view: Res<View>,
    mut run: ResMut<Run>,
    player: Single<(&mut Swimmer, &mut Transform), With<Me>>,
    mut prey: Query<(Entity, &mut Prey, &mut Swimmer, &mut Transform), Without<Me>>,
) {
    if !run.live() {
        return;
    }
    let data = &rules.0;
    let (mut me, mut mine) = player.into_inner();
    let mut at = mine.translation.truncate();
    let st = run.stats.clone();
    let my_r = run.length * data.shape_r[&data.class(&run.class).shape];
    let bite_r = run.length * data.shape_r["oval"] * st.reach;
    for (entity, mut f, mut fish, mut transform) in &mut prey {
        let s = data.species(f.species);
        let mut there = transform.translation.truncate();
        let to = there - at;
        let d = to.length().max(1.0);
        let fr = f.length * data.shape_r[&s.shape] * (1.0 + 0.7 * f.puff) * f.scale;
        // Torpedo eats your own size while boosting; Gulp swallows one size bigger.
        let torpedo = st.torpedo && run.boost > 0.0 && f.tier == run.size;
        let gulp = run.gulps > 0 && f.tier == run.size + 1 && s.behavior != Behavior::Puff;
        let eats = (run.size > f.tier || torpedo) && d < bite_r * 1.15 + fr * 0.8;
        let swallows = !eats && gulp && d < bite_r * 1.15 + fr * 0.6;
        if eats || swallows {
            if swallows {
                run.gulps -= 1;
                sea::popup(&mut commands, "GULP!".into(), at + Vec2::Y * run.length, view.size.y, Color::srgb(0.6, 1.0, 0.8));
            }
            commands.entity(entity).despawn();
            run.combo = if run.combo_time > 0.0 { run.combo + 1 } else { 1 };
            run.combo_time = st.combo_gap;
            run.eaten += 1;
            let v = &data.variants;
            let extra = match f.kind {
                Some(Kind::Golden) => v.golden.points.unwrap_or(1),
                Some(Kind::Speedy) => v.speedy.points.unwrap_or(1),
                _ => 1,
            };
            let rank = if f.grow { f.base_tier } else { s.rank };
            let points = data.points(rank, run.combo, st.combo_max) * extra;
            run.score += points;
            let mut grow = data.growth(run.size, f.tier) * st.growth;
            let shout = |commands: &mut Commands, words: &str, length: f32| sea::popup(commands, words.into(), at + Vec2::Y * length, view.size.y, Color::srgb(1.0, 0.55, 0.45));
            if f.kind == Some(Kind::Spiny) {
                // It stings, but it is very filling.
                let shark = st.has("sharkSkin");
                grow *= if shark { 3.0 } else { v.spiny.growth.unwrap_or(1.0) };
                if !shark && !st.iron_jaw {
                    run.stun = v.spiny.stun.unwrap_or(0.0) * st.stun;
                    shout(&mut commands, "OUCH!", run.length);
                }
            }
            if f.kind == Some(Kind::Golden) && st.has("hoarder") {
                run.shields = (run.shields + 1).min(st.shields);
            }
            if run.boost > 0.0 && st.refund > 0.0 {
                run.charge = (run.charge + st.refund).min(st.boost_charges);
            }
            if st.has("frenzyFuel") && run.combo % 5 == 0 {
                run.charge = st.boost_charges;
                shout(&mut commands, "FRENZY!", run.length);
            }
            if f.grow {
                // Straight up a size (already full size: nothing left to grow).
                grow = data.need(run.size) - run.meter;
            }
            if f.bad {
                run.confused = data.extras.bad.time;
                shout(&mut commands, "DIZZY!", run.length);
            }
            let times = run.combo.min(st.combo_max) * extra;
            let words = if times > 1 { format!("+{points} x{times}") } else { format!("+{points}") };
            let colour = if f.kind == Some(Kind::Golden) { Color::srgb(1.0, 0.85, 0.3) } else { Color::WHITE };
            sea::popup(&mut commands, words, there + Vec2::Y * f.length * 0.4, view.size.y, colour);
            sea::burst(&mut commands, &bubble, there, 6 + f.tier.clamp(0, 3) as u32 * 4, 140.0);
            run.pulse = 1.0;
            match &mut run.bonus {
                Some(b) => b.eaten += 1,
                None => run.belly += grow,
            }
        } else if f.tier > run.size && run.safe <= 0.0 && f.stun <= 0.0 && d < (my_r + fr) * 0.72 {
            let kind = match f.kind {
                Some(Kind::Golden) => "golden ",
                Some(Kind::Spiny) => "spiny ",
                Some(Kind::Speedy) => "speedy ",
                None => "",
            };
            run.hurts.push(Hurt { name: format!("{kind}{}", s.name), how: None, at: there });
            fish.velocity = (at - there) * 3.0; // the predator lunges through you
            f.chase = 0.0;
            f.rest = data.tuning.chase_rest;
            break;
        } else if run.size >= f.tier && !(run.size > f.tier) && d < (my_r + fr) * 0.9 {
            // The same size: push apart.
            let n = to / d;
            let push = ((my_r + fr) * 0.9 - d) / 2.0;
            at -= n * push;
            there += n * push;
            me.velocity -= n * 120.0;
            fish.velocity += n * 120.0;
            transform.translation = there.extend(transform.translation.z);
        }
    }
    mine.translation = at.extend(mine.translation.z);
}

// Whatever tried to do you in this frame: a shield, a second wind or an extra life may save you.
pub fn resolve_hurts(
    mut commands: Commands,
    rules: Res<Rules>,
    bubble: Res<Bubble>,
    view: Res<View>,
    mut run: ResMut<Run>,
    player: Single<(&mut Swimmer, &Transform), With<Me>>,
) {
    let mut hurts = std::mem::take(&mut run.hurts);
    let (mut me, transform) = player.into_inner();
    let at = transform.translation.truncate();
    for hurt in hurts.drain(..) {
        if !run.live() || run.safe > 0.0 {
            continue;
        }
        let save = if run.bonus.is_some() {
            ""
        } else if run.shields > 0 {
            run.shields -= 1;
            "SPAT OUT!"
        } else if run.second_wind() {
            run.winds_used += 1;
            "SECOND WIND!"
        } else if run.lives > 0 {
            run.lives -= 1;
            (run.stun, run.confused) = (0.0, 0.0);
            "EXTRA LIFE!"
        } else {
            run.eaten_by = hurt.how.map_or_else(|| format!("Eaten by a {}", hurt.name), str::to_string);
            sea::burst(&mut commands, &bubble, at, 30, 220.0);
            run.go(Phase::Dying);
            continue;
        };
        run.safe = if save == "EXTRA LIFE!" { 3.0 } else { 2.0 };
        me.velocity = (at - hurt.at).normalize_or(Vec2::X) * 700.0;
        if !save.is_empty() {
            sea::popup(&mut commands, save.into(), at + Vec2::Y * run.length, view.size.y, Color::srgb(0.6, 1.0, 0.8));
            sea::burst(&mut commands, &bubble, at, 20, 200.0);
        }
    }
    let _ = &rules;
}

// Fill the meter to grow a size. Every other size is a skill point; two of them lead to a bonus round.
pub fn digest(mut commands: Commands, rules: Res<Rules>, bubble: Res<Bubble>, mut run: ResMut<Run>, mut progress: ResMut<Progress>, player: Single<&Transform, With<Me>>) {
    let data = &rules.0;
    let food = std::mem::take(&mut run.belly);
    if !run.live() || run.size >= data.stage.sizes || food <= 0.0 {
        return;
    }
    run.meter += food;
    if run.meter < data.need(run.size) - 0.001 {
        return;
    }
    run.meter = 0.0;
    run.size += 1;
    sea::burst(&mut commands, &bubble, player.translation.truncate(), 24, 260.0);
    if data.level(run.size) > progress.best_level {
        progress.best_level = data.level(run.size);
    }
    if run.size == 5 {
        run.bonus_next = Some("feast");
    }
    if run.size == 9 {
        run.bonus_next = Some("race");
    }
    if run.size >= data.stage.sizes {
        run.deep = false;
        run.points += 1;
        run.say(&data.apex.name.to_uppercase(), "Something huge lives in the rock with the holes. Follow the arrow".into(), 4.5);
        run.tree_wait = 3.0;
        return;
    }
    let point = run.size % 2 == 1;
    if point {
        run.points += 1;
        run.tree_wait = 1.4;
    }
    let new: Vec<&str> = data.fish.iter().filter(|f| f.rank == run.size - 1).map(|f| f.name.as_str()).collect();
    let food = if new.is_empty() { String::new() } else { format!("Now you can eat: {}\n", new.join(", ")) };
    let title = format!("SIZE {}!", run.size);
    run.say(&title, format!("{food}You can go deeper{}", if point { " - +1 skill point" } else { "" }), 1.8);
}

// Fish leave when they are far off screen; new ones arrive while the sea is below its population.
pub fn tend(
    mut sea: Sea,
    time: Res<Time>,
    rules: Res<Rules>,
    view: Res<View>,
    mut run: ResMut<Run>,
    player: Single<&Transform, With<Me>>,
    prey: Query<(Entity, &Transform), With<Prey>>,
) {
    if !matches!(run.phase, Phase::Playing | Phase::Dying) {
        return;
    }
    let [x0, y0, x1, y1] = view.edges();
    let mut here = 0;
    for (entity, t) in &prey {
        let p = t.translation;
        if p.x < x0 - 900.0 || p.x > x1 + 900.0 || p.y < y0 - 900.0 || p.y > y1 + 900.0 {
            sea.commands.entity(entity).despawn();
        } else {
            here += 1;
        }
    }
    run.spawn_wait -= time.delta_secs().min(0.05);
    let feast = run.feast();
    let want = match &run.bonus {
        Some(_) if feast => rules.0.extras.feast.population,
        Some(_) => 0,
        None => rules.0.stage.population,
    };
    if run.spawn_wait <= 0.0 && here < want {
        sea.arrive(&rules.0, &mut run, &view, player.translation.truncate(), false);
        run.spawn_wait = if feast { 0.08 } else { rules.0.tuning.spawn_every };
    }
}

// The camera follows you, looking a little ahead, and pulls back as you grow.
#[allow(clippy::type_complexity)]
pub fn follow(
    time: Res<Time>,
    rules: Res<Rules>,
    run: Res<Run>,
    boss: Res<crate::moray::Boss>,
    window: Single<&Window>,
    mut view: ResMut<View>,
    player: Single<(&Swimmer, &Transform), With<Me>>,
    camera: Single<(&mut Transform, &mut Projection), (With<Camera2d>, Without<Me>)>,
) {
    let data = &rules.0;
    let dt = if run.still() { 0.0 } else { time.delta_secs().min(0.05) };
    let (swimmer, at) = player.into_inner();
    let (mut eye, mut projection) = camera.into_inner();
    let wider = if boss.fighting() { 1.2 } else { 1.0 };
    let want = view_size(&window, view_height(data, run.length) * wider);
    let size = view.size;
    view.size = Vec2::new(want.x / want.y, 1.0) * (size.y + (want.y - size.y) * (dt * 2.0).min(1.0));
    if let Projection::Orthographic(o) = &mut *projection {
        o.scaling_mode = ScalingMode::FixedVertical { viewport_height: view.size.y };
    }
    let half = view.size / 2.0;
    let depth = data.stage.depth;
    let pos = at.translation.truncate();
    // Room above the surface for the score, and more when you're near enough to jump.
    let sky = if pos.y > depth - 450.0 { (view.size.y * 0.2).max(620.0) } else { view.size.y * 0.2 };
    let low = Vec2::new(-data.world_x - 100.0 + half.x, -depth - 160.0 + half.y);
    let high = Vec2::new(data.world_x + 100.0 - half.x, depth + sky - half.y).max(low);
    let goal = (pos + swimmer.velocity * 0.25).clamp(low, high);
    view.at = view.at.lerp(goal, (dt * 4.0).min(1.0));
    eye.translation = view.at.extend(eye.translation.z);
}
