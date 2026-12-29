// The game itself: you, the other fish, who eats whom, growing, and the camera. From js/game.js and js/stage.js.
use bevy::{camera::ScalingMode, prelude::*};

use crate::{
    controls::Controls,
    fish::{self, Art, FishMaterial, Swimmer, BOX},
    rules::{Behavior, Data, Kind, Rng, Scene},
    sea::{self, Bubble, Circles},
};

#[derive(Resource)]
pub struct Rules(pub Data);

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Phase {
    /// About to build a fresh sea.
    #[default]
    Fresh,
    Playing,
    Paused,
    /// Being swallowed.
    Dying,
    Over,
}

#[derive(Resource)]
pub struct Run {
    pub phase: Phase,
    pub size: i32,
    pub meter: f32,
    pub score: u32,
    pub combo: u32,
    pub combo_time: f32,
    pub deep: bool,
    pub charge: f32,
    pub eaten_by: String,
    pub banner: (String, String, f32),
    /// Seconds in the current phase.
    pub clock: f32,
    time: f32,
    boost: f32,
    safe: f32,
    stun: f32,
    pulse: f32,
    spawn_wait: f32,
    pub length: f32,
    rng: Rng,
    games: u32,
}

impl Default for Run {
    fn default() -> Self {
        Run {
            phase: Phase::Fresh, size: 1, meter: 0.0, score: 0, combo: 0, combo_time: 0.0, deep: false, charge: 1.0,
            eaten_by: String::new(), banner: (String::new(), String::new(), 0.0), clock: 0.0, time: 0.0, boost: 0.0,
            safe: 0.0, stun: 0.0, pulse: 0.0, spawn_wait: 0.0, length: 0.0, rng: Rng::new(1), games: 0,
        }
    }
}

impl Run {
    pub fn say(&mut self, title: &str, sub: String, seconds: f32) {
        self.banner = (title.to_string(), sub, seconds);
    }
    pub fn go(&mut self, phase: Phase) {
        self.phase = phase;
        self.clock = 0.0;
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
    fn edges(&self) -> [f32; 4] {
        let (a, b) = (self.at - self.size / 2.0, self.at + self.size / 2.0);
        [a.x, a.y, b.x, b.y]
    }
}

#[derive(Component)]
pub struct Me;

/// A fish of the sea.
#[derive(Component)]
pub struct Prey {
    species: usize,
    kind: Option<Kind>,
    /// Its size on the ladder now (a puffer's grows when it puffs up).
    tier: i32,
    dir: f32,
    length: f32,
    chase: f32,
    rest: f32,
    puff: f32,
    puff_time: f32,
    stuck: f32,
    flipped: f32,
    climb: f32,
    wobble: f32,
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

pub fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

// Pausing, and starting again after being eaten.
pub fn menu(time: Res<Time>, controls: Res<Controls>, mut run: ResMut<Run>) {
    let dt = time.delta_secs().min(0.05);
    if run.phase != Phase::Paused {
        run.clock += dt;
        run.banner.2 -= dt;
    }
    match run.phase {
        Phase::Playing if controls.pause => run.go(Phase::Paused),
        Phase::Paused if controls.pause || controls.tap => run.go(Phase::Playing),
        Phase::Dying if run.clock > 1.2 => run.go(Phase::Over),
        Phase::Over if run.clock > 0.7 && (controls.tap || controls.boost) => run.go(Phase::Fresh),
        _ => {}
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

#[allow(clippy::too_many_arguments)]
pub fn restart(
    mut commands: Commands,
    rules: Res<Rules>,
    art: Res<Art>,
    circles: Res<Circles>,
    window: Single<&Window>,
    mut run: ResMut<Run>,
    mut view: ResMut<View>,
    mut materials: ResMut<Assets<FishMaterial>>,
    old: Query<Entity, Or<(With<Prey>, With<Me>, With<Warning>)>>,
    camera: Single<&mut Transform, With<Camera2d>>,
) {
    if run.phase != Phase::Fresh {
        return;
    }
    let data = &rules.0;
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let games = run.games + 1;
    let seed = (now() as u32).wrapping_add(games);
    *run = Run { phase: Phase::Playing, games, rng: Rng::new(seed), safe: data.player.safe, length: data.length(1), ..default() };
    run.say("SUNNY REEF", "Eat smaller fish. Grow to go deeper".into(), 3.0);
    let at = Vec2::new(0.0, data.stage.depth - data.stage.start);
    fish::spawn(&mut commands, &art, &mut materials, "class-shark", at.extend(5.0), run.length, 1.0)
        .insert(Me)
        .entry::<Swimmer>()
        .and_modify(|mut f| (f.turn_rate, f.steered) = (11.0, true));
    view.at = at;
    view.size = view_size(&window, view_height(data, run.length));
    camera.into_inner().translation = at.extend(0.0);
    for _ in 0..18 {
        arrive(&mut commands, data, &art, &circles, &mut materials, &mut run, &view, at, true);
    }
}

// The time of day in milliseconds, used only to seed each new sea.
#[cfg(target_arch = "wasm32")]
fn now() -> u64 {
    js_sys::Date::now() as u64
}
#[cfg(not(target_arch = "wasm32"))]
fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

// A new fish (or a school) arrives.
#[allow(clippy::too_many_arguments)]
fn arrive(
    commands: &mut Commands,
    data: &Data,
    art: &Art,
    circles: &Circles,
    materials: &mut Assets<FishMaterial>,
    run: &mut Run,
    view: &View,
    player: Vec2,
    inside: bool,
) -> usize {
    let scene = Scene { view: view.edges(), player: (player.x, player.y), size: run.size, deep: run.deep };
    let n = data.arrival(&mut run.rng, &scene, inside);
    let species = &data.fish[n.species];
    for _ in 0..n.count {
        let limit = data.stage.depth - 40.0;
        let y = (n.y + run.rng.range(-70.0, 70.0)).clamp(-limit, limit);
        let length = data.length(species.rank) * if species.behavior == Behavior::Puff { 0.9 } else { 1.0 };
        let mut at = Vec2::new(n.x - n.dir * run.rng.range(0.0, 160.0), y);
        let mut velocity = Vec2::new(n.dir * species.speed, 0.0);
        push_out(&mut at, &mut velocity, length * data.shape_r[&species.shape], &circles.0); // never born inside a rock
        let z = 1.0 + species.rank as f32 * 0.2 + run.rng.range(0.0, 0.1);
        let prey = Prey {
            species: n.species, kind: n.variant, tier: species.rank, dir: n.dir, length,
            chase: if n.hunting { data.tuning.chase_time } else { 0.0 }, rest: 0.0, puff: 0.0, puff_time: -2.0, stuck: 0.0, flipped: -9.0, climb: 0.0,
            wobble: run.rng.range(0.0, 6.0),
        };
        let kind = prey.kind;
        let shape = species.shape.clone();
        let puffer = species.behavior == Behavior::Puff;
        let entity = fish::spawn(commands, art, materials, &species.key, at.extend(z), length, n.dir)
            .insert(prey)
            .entry::<Swimmer>()
            .and_modify(move |mut f| {
                f.velocity = velocity;
                f.tint = if kind == Some(Kind::Golden) { 1.0 } else { 0.0 };
            })
            .entity()
            .id();
        if puffer || kind == Some(Kind::Spiny) {
            let colour = if puffer { species.fin } else { 0xff7a2a };
            let [_, r, g, b] = colour.to_be_bytes();
            let scale = if puffer { 0.0 } else { 1.0 };
            commands.entity(entity).with_child((
                Sprite { image: art.spikes[&shape].clone(), custom_size: Some(Vec2::splat(BOX)), color: Color::srgb_u8(r, g, b), ..default() },
                Transform::from_xyz(0.0, 0.0, -0.001).with_scale(Vec3::splat(scale)),
                Spikes(scale),
            ));
        }
    }
    n.count as usize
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
    mut run: ResMut<Run>,
    player: Single<(&mut Swimmer, &mut Transform, &mut Visibility), With<Me>>,
) {
    if run.phase == Phase::Paused {
        return;
    }
    let data = &rules.0;
    let dt = time.delta_secs().min(0.05);
    let (mut fish, mut transform, mut seen) = player.into_inner();
    run.time += dt;
    run.combo_time -= dt;
    run.safe -= dt;
    run.pulse = (run.pulse - dt * 5.0).max(0.0);
    run.length += (data.length(run.size) - run.length) * (dt * 4.0).min(1.0);
    fish.length = run.length * (1.0 + 0.15 * run.pulse);
    fish.rim = (0.036, LinearRgba::WHITE);
    if run.phase == Phase::Dying || run.phase == Phase::Over {
        let left = (1.0 - run.clock * 3.0).max(0.0); // swallowed: shrinking away
        fish.length *= left;
        *seen = if run.phase == Phase::Dying { Visibility::Inherited } else { Visibility::Hidden };
        return;
    }
    // Blink while nothing can eat you.
    *seen = if run.safe > 0.0 && (run.time * 8.0) % 2.0 >= 1.5 { Visibility::Hidden } else { Visibility::Inherited };

    let mut at = transform.translation.truncate();
    let mut stick = controls.stick(at);
    let (mut speed, mut turn) = (data.player.speed, data.player.turn);
    if controls.boost && run.charge >= 1.0 {
        let way = if stick.length() < 0.2 { Vec2::new(fish.face, 0.0) } else { stick.normalize() };
        fish.velocity = way * data.player.speed * data.boost.speed;
        run.boost = data.boost.time;
        run.charge = 0.0;
        sea::burst(&mut commands, &bubble, at, 14, 160.0);
    }
    if run.boost > 0.0 {
        run.boost -= dt;
        speed *= data.boost.speed;
        turn *= 2.0;
        stick = if stick.length() < 0.2 { fish.velocity.normalize_or_zero() } else { stick.normalize() };
    } else {
        run.charge = (run.charge + dt / data.boost.recharge).min(1.0);
    }
    if run.stun > 0.0 {
        run.stun -= dt;
        speed *= 0.3;
    }
    // Turn the moment you steer the other way, without waiting for the fish to slow down.
    if stick.x.abs() > 0.1 {
        fish.face = stick.x.signum();
    }
    let goal = stick * speed;
    let v = fish.velocity;
    fish.velocity = v + (goal - v) * (dt * turn).min(1.0);
    at += fish.velocity * dt;
    let edge = Vec2::new(data.world_x - 40.0, data.stage.depth - run.length * 0.25);
    at = at.clamp(-edge, edge);
    push_out(&mut at, &mut fish.velocity, run.length * data.shape_r["torpedo"], &circles.0);
    transform.translation = at.extend(transform.translation.z);

    // Too deep for your size? The hunters hear about it.
    let limit = data.y_at(data.safe_depth(run.size));
    let was = run.deep;
    run.deep = at.y < limit - if was { 20.0 } else { data.stage.margin } && run.size < data.stage.sizes;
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
    run: Res<Run>,
    circles: Res<Circles>,
    player: Single<&Transform, With<Me>>,
    mut prey: Query<(Entity, &mut Prey, &mut Swimmer, &mut Transform, Option<&Children>), Without<Me>>,
    mut spikes: Query<(&Spikes, &mut Transform), (Without<Prey>, Without<Me>)>,
    warnings: Query<Entity, With<Warning>>,
) {
    for w in &warnings {
        commands.entity(w).despawn();
    }
    if run.phase == Phase::Paused {
        return;
    }
    let data = &rules.0;
    let dt = time.delta_secs().min(0.05);
    let t = run.time;
    let me = player.translation.truncate();
    let live = run.phase == Phase::Playing;
    let faster = data.speed_at(run.size);
    let tune = &data.tuning;
    for (_, mut f, mut fish, mut transform, children) in &mut prey {
        let s = &data.fish[f.species];
        let mut at = transform.translation.truncate();
        let speedy = f.kind == Some(Kind::Speedy);
        let sp = s.speed * faster * if speedy { data.variants.speedy.speed.unwrap_or(1.0) } else { 1.0 };
        let (mut goal, mut rate) = (Vec2::new(f.dir * sp, (t * 0.8 + f.wobble).sin() * sp * 0.25), 2.5);
        let to = me - at;
        let d = to.length().max(1.0);
        if s.behavior == Behavior::Puff {
            // Swells up (and becomes dangerous) when you swim close, then slowly shrinks.
            f.puff_time -= dt;
            if live && f.puff_time <= -1.5 && d < 200.0 + run.length * 0.5 {
                f.puff_time = 2.6;
            }
            let want = if f.puff_time > 0.5 { 1.0 } else { 0.0 };
            f.puff += (want - f.puff) * (dt * if want > 0.5 { 9.0 } else { 3.0 }).min(1.0);
            f.tier = if f.puff > 0.5 { s.rank + s.puff_by } else { s.rank };
            goal *= 1.0 - f.puff * 0.8;
        }
        let flees = matches!(s.behavior, Behavior::Skittish | Behavior::School) || speedy;
        if live && flees && run.size > f.tier && d < tune.flee_range * if speedy { 1.5 } else { 1.0 } {
            goal = -to / d * sp * 1.7; // swim away from you
            rate = 5.0;
            if goal.x != 0.0 {
                f.dir = goal.x.signum();
            }
        }
        if s.behavior == Behavior::Hunter {
            f.rest -= dt;
            let hunts = f.tier > run.size;
            if f.chase > 0.0 && live && hunts {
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
            } else if live && hunts && f.rest <= 0.0 && d < tune.chase_range * if run.deep { 2.2 } else { 1.0 } && run.safe <= 0.0 {
                f.chase = tune.chase_time;
            } else {
                f.chase = 0.0;
            }
            if run.deep {
                f.rest = f.rest.min(1.0); // no letting up down here
            }
        }
        if f.chase <= 0.0 && rate < 5.0 {
            // Drift back to their own depth.
            let home = data.y_at(s.rank as f32 / data.stage.top_rank as f32);
            goal.y += ((home - at.y) * 0.15).clamp(-sp, sp) * if s.rank > 1 { 0.6 } else { 0.3 };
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
        fish.length = f.length * (1.0 + 0.7 * f.puff);
        // Red round anything near that can eat you.
        let threat = live && f.tier > run.size && d < 550.0 + f.length / 2.0;
        fish.rim = if threat {
            (0.035 + 0.015 * (t * 9.0).sin(), LinearRgba::rgb(1.0, 0.014, 0.014))
        } else if speedy {
            (0.03, LinearRgba::rgb(0.02, 0.33, 1.0))
        } else {
            (0.0, LinearRgba::WHITE)
        };
        for child in children.iter().flat_map(|c| c.iter()) {
            if let Ok((spike, mut st)) = spikes.get_mut(child) {
                st.scale = Vec3::splat(spike.0.max(f.puff));
            }
        }
        // A "!" for the first moment of a chase.
        if f.chase > tune.chase_time - 1.2 {
            commands.spawn((
                Text2d::new("!"),
                TextFont { font_size: FontSize::Px(64.0), ..default() },
                TextColor(Color::srgb_u8(0xff, 0x3b, 0x3b)),
                TextShadow { offset: Vec2::new(4.0, 4.0), ..default() },
                Transform::from_xyz(at.x, at.y + f.length * 0.5 + 45.0, 9.0),
                Warning,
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
    if run.phase != Phase::Playing {
        return;
    }
    let data = &rules.0;
    let (mut me, mut mine) = player.into_inner();
    let mut at = mine.translation.truncate();
    let my_r = run.length * data.shape_r["torpedo"];
    let bite_r = run.length * data.shape_r["oval"] * data.reach;
    for (entity, f, mut fish, mut transform) in &mut prey {
        let s = &data.fish[f.species];
        let mut there = transform.translation.truncate();
        let to = there - at;
        let d = to.length().max(1.0);
        let fr = f.length * data.shape_r[&s.shape] * (1.0 + 0.7 * f.puff);
        if run.size > f.tier && d < bite_r * 1.15 + fr * 0.8 {
            // Gulp.
            commands.entity(entity).despawn();
            run.combo = if run.combo_time > 0.0 { run.combo + 1 } else { 1 };
            run.combo_time = data.combo_gap;
            let v = &data.variants;
            let extra = match f.kind {
                Some(Kind::Golden) => v.golden.points.unwrap_or(1),
                Some(Kind::Speedy) => v.speedy.points.unwrap_or(1),
                _ => 1,
            };
            let points = data.points(s.rank, run.combo) * extra;
            run.score += points;
            let mut grow = data.growth(run.size, f.tier);
            if f.kind == Some(Kind::Spiny) {
                // It stings, but it is very filling.
                grow *= v.spiny.growth.unwrap_or(1.0);
                run.stun = v.spiny.stun.unwrap_or(0.0);
                sea::popup(&mut commands, "OUCH!".into(), at + Vec2::Y * run.length, view.size.y, Color::srgb(1.0, 0.55, 0.45));
            }
            let times = run.combo.min(data.combo_max) * extra;
            let words = if times > 1 { format!("+{points} x{times}") } else { format!("+{points}") };
            let colour = if f.kind == Some(Kind::Golden) { Color::srgb(1.0, 0.85, 0.3) } else { Color::WHITE };
            sea::popup(&mut commands, words, there + Vec2::Y * f.length * 0.4, view.size.y, colour);
            sea::burst(&mut commands, &bubble, there, 6 + f.tier.clamp(0, 3) as u32 * 4, 140.0);
            run.pulse = 1.0;
            size_up(&mut commands, data, &bubble, &mut run, at, grow);
        } else if f.tier > run.size && run.safe <= 0.0 && d < (my_r + fr) * 0.72 {
            let kind = match f.kind {
                Some(Kind::Golden) => "golden ",
                Some(Kind::Spiny) => "spiny ",
                Some(Kind::Speedy) => "speedy ",
                None => "",
            };
            run.eaten_by = format!("{kind}{}", s.name);
            fish.velocity = (at - there) * 3.0; // the predator lunges through you
            sea::burst(&mut commands, &bubble, at, 30, 220.0);
            run.go(Phase::Dying);
            break;
        } else if run.size == f.tier && d < (my_r + fr) * 0.9 {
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

// Fill the meter to grow a size.
fn size_up(commands: &mut Commands, data: &Data, bubble: &Bubble, run: &mut Run, at: Vec2, grow: f32) {
    if run.size >= data.stage.sizes {
        return;
    }
    run.meter += grow;
    if run.meter < data.need(run.size) {
        return;
    }
    run.meter = 0.0;
    run.size += 1;
    sea::burst(commands, bubble, at, 24, 260.0);
    if run.size >= data.stage.sizes {
        run.deep = false;
        run.say("FULL SIZE!", "Size 12: nothing on the reef is too deep for you now.\nThe Giant Moray comes in the next step of the rebuild".into(), 6.0);
        return;
    }
    let new: Vec<&str> = data.fish.iter().filter(|f| f.rank == run.size - 1).map(|f| f.name.as_str()).collect();
    let food = if new.is_empty() { String::new() } else { format!("Now you can eat: {}\n", new.join(", ")) };
    let title = format!("SIZE {}!", run.size);
    run.say(&title, format!("{food}You can go deeper"), 1.8);
}

// Fish leave when they are far off screen; new ones arrive while the sea is below its population.
#[allow(clippy::too_many_arguments)]
pub fn tend(
    mut commands: Commands,
    time: Res<Time>,
    rules: Res<Rules>,
    art: Res<Art>,
    circles: Res<Circles>,
    view: Res<View>,
    mut run: ResMut<Run>,
    mut materials: ResMut<Assets<FishMaterial>>,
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
            commands.entity(entity).despawn();
        } else {
            here += 1;
        }
    }
    run.spawn_wait -= time.delta_secs().min(0.05);
    if run.spawn_wait <= 0.0 && here < rules.0.stage.population {
        arrive(&mut commands, &rules.0, &art, &circles, &mut materials, &mut run, &view, player.translation.truncate(), false);
        run.spawn_wait = rules.0.tuning.spawn_every;
    }
}

// The camera follows you, looking a little ahead, and pulls back as you grow.
#[allow(clippy::type_complexity)]
pub fn follow(
    time: Res<Time>,
    rules: Res<Rules>,
    run: Res<Run>,
    window: Single<&Window>,
    mut view: ResMut<View>,
    player: Single<(&Swimmer, &Transform), With<Me>>,
    camera: Single<(&mut Transform, &mut Projection), (With<Camera2d>, Without<Me>)>,
) {
    if run.phase == Phase::Paused {
        return;
    }
    let data = &rules.0;
    let dt = time.delta_secs().min(0.05);
    let (swimmer, at) = player.into_inner();
    let (mut eye, mut projection) = camera.into_inner();
    let want = view_size(&window, view_height(data, run.length));
    let size = view.size;
    view.size = Vec2::new(want.x / want.y, 1.0) * (size.y + (want.y - size.y) * (dt * 2.0).min(1.0));
    if let Projection::Orthographic(o) = &mut *projection {
        o.scaling_mode = ScalingMode::FixedVertical { viewport_height: view.size.y };
    }
    let half = view.size / 2.0;
    let depth = data.stage.depth;
    let sky = view.size.y * 0.2; // room above the surface for the score
    let low = Vec2::new(-data.world_x - 100.0 + half.x, -depth - 160.0 + half.y);
    let high = Vec2::new(data.world_x + 100.0 - half.x, depth + sky - half.y).max(low);
    let goal = (at.translation.truncate() + swimmer.velocity * 0.25).clamp(low, high);
    view.at = view.at.lerp(goal, (dt * 4.0).min(1.0));
    eye.translation = view.at.extend(eye.translation.z);
}
