// Sea mines, currents and falling rocks; insects and the diving gull above the water; the Grow Fish, sucking
// your dinner in, dizzy stars; and the dark at the bottom with its glowing plankton. A port of js/extras.js.
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::f32::consts::TAU;

use crate::{
    art::{middle, thing, Pictures},
    controls::Controls,
    game::{Hurt, Me, Phase, Prey, Round, Rules, Run, Sea, View},
    reef,
    rules::Rng,
    sea::{self, floor_y, Bubble, Circles},
};

#[derive(Resource)]
pub struct Hazards {
    rng: Rng,
    fall_wait: f32,
    bird_wait: f32,
    grow_wait: f32,
    pub suck_charge: f32,
    sucking: f32,
    glow: f32,
}

/// A soft round light, and the dark with a clear middle.
#[derive(Resource)]
pub struct Lights {
    soft: Handle<Image>,
    hole: Handle<Image>,
}

#[derive(Component)]
pub struct Mine {
    home: Vec2,
    phase: f32,
}
#[derive(Component)]
pub struct Streak {
    centre: Vec2,
    size: Vec2,
    dir: f32,
    index: u32,
}
#[derive(Component)]
pub struct Falling {
    warn: f32,
    fall: f32,
    r: f32,
    hit: bool,
}
#[derive(Component)]
pub struct Bug {
    home_y: f32,
    speed: f32,
    phase: f32,
}
#[derive(Component)]
pub struct Gull {
    velocity: Vec2,
    wait: f32,
    low: f32,
    mode: u8, // 0 warning, 1 diving, 2 climbing away
}
#[derive(Component)]
pub struct Plankton(f32);
#[derive(Component)]
pub struct Star(u32);
#[derive(Component)]
pub struct Dark(u8);
#[derive(Component)]
pub struct Swirl(u32);

fn round_picture(images: &mut Assets<Image>, alpha: impl Fn(f32) -> f32, rgb: [u8; 3]) -> Handle<Image> {
    const N: u32 = 128;
    let mut data = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let d = Vec2::new(x as f32 + 0.5 - N as f32 / 2.0, y as f32 + 0.5 - N as f32 / 2.0).length() / (N as f32 / 2.0);
            data.extend([rgb[0], rgb[1], rgb[2], (alpha(d.min(1.0)).clamp(0.0, 1.0) * 255.0) as u8]);
        }
    }
    let mut image = Image::new(Extent3d { width: N, height: N, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
    image.sampler = ImageSampler::linear();
    images.add(image)
}

pub fn lights(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let soft = round_picture(&mut images, |d| if d < 0.3 { 1.0 - d / 0.3 * 0.55 } else { 0.45 * (1.0 - (d - 0.3) / 0.7) }, [255, 255, 255]);
    let hole = round_picture(&mut images, |d| if d < 0.3 { 0.0 } else if d < 0.65 { (d - 0.3) / 0.35 * 0.55 } else { 0.55 + (d - 0.65) / 0.35 * 0.45 }, [1, 4, 10]);
    commands.insert_resource(Lights { soft, hole });
}

fn clear(circles: &Circles, at: Vec2, room: f32) -> bool {
    circles.0.iter().all(|(c, r)| c.distance(at) > r + room)
}

pub fn build(mut commands: Commands, rules: Res<Rules>, run: Res<Run>, pictures: Res<Pictures>, circles: Res<Circles>, lights: Res<Lights>) {
    if run.phase != Phase::Building {
        return;
    }
    let data = &rules.0;
    let x = &data.extras;
    let (half, depth) = (data.world_x, data.stage.depth);
    let mut rng = Rng::new(run.seed ^ 0xe47a);
    // Mines: none in the shallows.
    let mut spots: Vec<Vec2> = vec![];
    for _ in 0..400 {
        if spots.len() >= (x.mine.count * 3) as usize {
            break;
        }
        let at = Vec2::new(rng.range(-half + 700.0, half - 700.0), rng.range(-depth + 250.0, depth * 0.35));
        if at.x.abs() < 900.0 || (at.x - run.wreck_x).abs() < 1100.0 || (at.x - run.lair_x).abs() < 1500.0 {
            continue;
        }
        if spots.iter().all(|m| m.distance(at) > 600.0) && clear(&circles, at, 140.0) {
            spots.push(at);
        }
    }
    for home in spots {
        commands.spawn((thing(&rules, &pictures, "things/mine", home.extend(0.8), 1.0), Mine { home, phase: rng.range(0.0, TAU) }, Round));
    }
    // Currents: bands of streaks sliding along.
    for i in 0..x.current.count * 2 {
        let size = Vec2::new(rng.range(1400.0, 2200.0), rng.range(260.0, 360.0));
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let centre = Vec2::new(side * rng.range(900.0 + size.x / 2.0, half - size.x / 2.0), rng.range(-depth + 500.0, depth - 450.0));
        let dir = if rng.next() < 0.5 { -1.0 } else { 1.0 };
        for index in 0..14 {
            commands.spawn((Sprite::from_color(Color::WHITE, Vec2::new(100.0, 7.0)), Transform::from_xyz(centre.x, centre.y, -1.0), Streak { centre, size, dir, index }, Round));
        }
    }
    // The dark: a round clear patch that follows you, and black all round it.
    for i in 0..5u8 {
        let sprite = if i == 0 { Sprite { image: lights.hole.clone(), custom_size: Some(Vec2::ONE), ..default() } } else { Sprite::from_color(Color::srgb_u8(1, 4, 10), Vec2::ONE) };
        commands.spawn((sprite, Transform::from_xyz(0.0, 0.0, 7.0), Visibility::Hidden, Dark(i), Round));
    }
    for i in 0..4 {
        let (mut sprite, transform) = (Sprite { image: pictures.get("icons/star"), custom_size: Some(Vec2::ONE), ..default() }, Transform::from_xyz(0.0, 0.0, 8.0));
        sprite.color = if i % 2 == 0 { Color::srgb_u8(0xb9, 0xff, 0x4a) } else { Color::srgb_u8(0xe0, 0xa0, 0xff) };
        commands.spawn((sprite, transform, Visibility::Hidden, Star(i), Round));
    }
    for i in 0..9 {
        commands.spawn((Sprite::from_color(Color::srgba(0.9, 0.99, 1.0, 0.8), Vec2::new(60.0, 8.0)), Transform::from_xyz(0.0, 0.0, 8.0), Visibility::Hidden, Swirl(i), Round));
    }
    commands.insert_resource(Hazards {
        rng: Rng::new(run.seed ^ 0x4a2), fall_wait: 6.0, bird_wait: 2.0, grow_wait: x.grow.first,
        suck_charge: 1.0, sucking: 0.0, glow: x.dark.base,
    });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn mines_and_currents(
    mut commands: Commands,
    time: Res<Time>,
    rules: Res<Rules>,
    bubble: Res<Bubble>,
    mut run: ResMut<Run>,
    mut player: Single<&mut Transform, With<Me>>,
    mut mines: Query<(Entity, &Mine, &mut Transform, &mut Visibility), Without<Me>>,
    mut streaks: Query<(&Streak, &mut Transform, &mut Sprite, &mut Visibility), (Without<Me>, Without<Mine>)>,
    mut prey: Query<(Entity, &mut Transform), (With<Prey>, Without<Me>, Without<Mine>, Without<Streak>)>,
) {
    if run.still() {
        return;
    }
    let data = &rules.0;
    let x = &data.extras;
    let dt = time.delta_secs().min(0.05);
    let t = run.time;
    let on = run.bonus.is_none();
    let mut at = player.translation.truncate();
    let my_r = run.length * data.shape_r[&data.class(&run.class).shape];
    let lift = middle(&rules, "things/mine");
    for (entity, mine, mut transform, mut seen) in &mut mines {
        *seen = if on { Visibility::Inherited } else { Visibility::Hidden };
        let here = mine.home + Vec2::Y * (t * 1.2 + mine.phase).sin() * 14.0;
        transform.translation = (here + lift).extend(transform.translation.z);
        if on && run.live() && run.safe <= 0.0 && at.distance(here) < x.mine.r + my_r * 0.7 {
            commands.entity(entity).despawn();
            reef::ring(&mut commands, &bubble, here, x.mine.blast);
            sea::burst(&mut commands, &bubble, here, 40, 460.0);
            for (fish, f) in &prey {
                if f.translation.truncate().distance(here) < x.mine.blast {
                    commands.entity(fish).despawn();
                }
            }
            run.hurts.push(Hurt { name: "sea mine".into(), how: Some("Blown up by a sea mine"), at: here });
        }
    }
    let mut pushed = 0.0;
    for (s, mut transform, mut sprite, mut seen) in &mut streaks {
        let u = (s.index as f32 * 0.618 + t * x.current.speed * 1.5 / s.size.x).fract();
        transform.translation.x = s.centre.x + s.dir * (u - 0.5) * s.size.x;
        transform.translation.y = s.centre.y + ((s.index as f32 * 0.377).fract() - 0.5) * s.size.y * 0.8;
        sprite.color = Color::srgba(0.9, 0.99, 1.0, (u * std::f32::consts::PI).sin() * 0.6);
        *seen = if on { Visibility::Inherited } else { Visibility::Hidden };
        if s.index == 0 && on {
            // Strongest in the middle, fading out at the ends.
            let push = |p: Vec2| {
                if (p.x - s.centre.x).abs() >= s.size.x / 2.0 || (p.y - s.centre.y).abs() >= s.size.y / 2.0 {
                    return 0.0;
                }
                s.dir * x.current.speed * ((s.size.x / 2.0 - (p.x - s.centre.x).abs()) / 250.0 + 0.25).min(1.0) * dt
            };
            pushed += push(at);
            for (_, mut f) in &mut prey {
                f.translation.x += push(f.translation.truncate());
            }
        }
    }
    at.x += pushed;
    player.translation.x = at.x;
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn falling_rocks(
    mut commands: Commands,
    time: Res<Time>,
    rules: Res<Rules>,
    pictures: Res<Pictures>,
    bubble: Res<Bubble>,
    view: Res<View>,
    circles: Res<Circles>,
    hazards: Option<ResMut<Hazards>>,
    mut run: ResMut<Run>,
    player: Single<(&Transform, &mut crate::fish::Swimmer), With<Me>>,
    mut rocks: Query<(Entity, &mut Falling, &mut Transform, &mut Sprite), Without<Me>>,
    prey: Query<(Entity, &Prey, &Transform), (Without<Me>, Without<Falling>)>,
) {
    let Some(mut h) = hazards else { return };
    if run.still() || run.bonus.is_some() {
        return;
    }
    let data = &rules.0;
    let x = &data.extras.rock;
    let dt = time.delta_secs().min(0.05);
    let (me, mut swimmer) = player.into_inner();
    let at = me.translation.truncate();
    let my_r = run.length * data.shape_r[&data.class(&run.class).shape];
    if run.live() && at.y < data.stage.depth * 0.2 {
        h.fall_wait -= dt;
        if h.fall_wait <= 0.0 {
            h.fall_wait = h.rng.range(x.every[0], x.every[1]);
            let px = (at.x + swimmer.velocity.x * 0.9 + h.rng.range(-160.0, 160.0)).clamp(-data.world_x + 100.0, data.world_x - 100.0);
            let y = view.edges()[3] - 340.0;
            let r = h.rng.range(55.0, 85.0);
            let (sprite, transform) = thing(&rules, &pictures, "things/warning", Vec3::new(px, y, 6.5), 1.0);
            commands.spawn((sprite, transform, Falling { warn: x.warn, fall: 0.0, r, hit: false }, Round));
        }
    }
    for (entity, mut k, mut t, mut sprite) in &mut rocks {
        if k.warn > 0.0 {
            k.warn -= dt;
            sprite.color = Color::WHITE.with_alpha(if (run.time * 7.0).fract() < 0.65 { 1.0 } else { 0.0 });
            if k.warn <= 0.0 {
                sprite.image = pictures.get("things/falling");
                sprite.custom_size = Some(Vec2::splat(k.r / 70.0 * 180.0));
                sprite.color = Color::WHITE;
            }
            continue;
        }
        k.fall = (k.fall - 900.0 * dt).max(-x.speed);
        t.translation.y += k.fall * dt;
        t.rotate_z(dt * if k.r > 70.0 { 1.6 } else { -1.6 });
        let here = t.translation.truncate();
        if run.live() && !k.hit && run.safe <= 0.0 && at.distance(here) < k.r + my_r {
            // A knock, not the end of the run.
            k.hit = true;
            run.stun = x.stun * run.stats.stun;
            swimmer.velocity.y = -600.0;
            run.meter = (run.meter - x.lose).max(0.0);
            sea::popup(&mut commands, "BONK!".into(), at + Vec2::Y * run.length * 0.8, view.size().y, Color::srgb(1.0, 0.55, 0.45));
        }
        for (fish, f, ft) in &prey {
            if f.tier <= 1 && ft.translation.truncate().distance(here) < k.r {
                commands.entity(fish).despawn();
            }
        }
        let landed = circles.0.iter().any(|(c, r)| c.distance(here) < r + k.r * 0.5);
        if here.y < floor_y(data.stage.depth, here.x) + k.r * 0.6 || landed {
            sea::burst(&mut commands, &bubble, here, 18, 240.0);
            commands.entity(entity).despawn();
        }
    }
}

// Insects over the water, and the gull that dives at anything near the top.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn above(
    mut commands: Commands,
    time: Res<Time>,
    rules: Res<Rules>,
    pictures: Res<Pictures>,
    bubble: Res<Bubble>,
    view: Res<View>,
    hazards: Option<ResMut<Hazards>>,
    mut run: ResMut<Run>,
    player: Single<&Transform, With<Me>>,
    mut bugs: Query<(Entity, &mut Bug, &mut Transform, &mut Sprite), (Without<Me>, Without<Gull>)>,
    mut gulls: Query<(Entity, &mut Gull, &mut Transform, &mut Sprite), (Without<Me>, Without<Bug>)>,
) {
    let Some(mut h) = hazards else { return };
    if run.still() {
        return;
    }
    let data = &rules.0;
    let x = &data.extras;
    let dt = time.delta_secs().min(0.05);
    let at = player.translation.truncate();
    let surface = data.stage.depth;
    let my_r = run.length * data.shape_r[&data.class(&run.class).shape];
    let on = run.bonus.is_none();
    let mut count = 0;
    for (entity, mut b, mut t, mut sprite) in &mut bugs {
        if (t.translation.x - at.x).abs() > 1700.0 {
            commands.entity(entity).despawn();
            continue;
        }
        count += 1;
        t.translation.x += b.speed * dt;
        t.translation.y = b.home_y + (run.time * 3.0 + b.phase).sin() * 28.0;
        sprite.flip_x = b.speed < 0.0;
        b.phase += dt * 0.01;
        if on && run.live() && at.distance(t.translation.truncate()) < my_r * run.stats.reach + 40.0 {
            commands.entity(entity).despawn();
            let points = x.bugs.points * data.level(run.size);
            run.score += points;
            run.pulse = 1.0;
            run.belly += 1.75 * run.stats.growth;
            sea::popup(&mut commands, format!("BUG +{points}"), t.translation.truncate(), view.size().y, Color::srgb(1.0, 0.85, 0.3));
            sea::burst(&mut commands, &bubble, t.translation.truncate(), 8, 90.0);
        }
    }
    while on && count < x.bugs.count {
        let far = count >= x.bugs.count / 2 && run.time > 1.0;
        let way = if h.rng.next() < 0.5 { -1.0 } else { 1.0 };
        let bx = at.x + if far { way * h.rng.range(900.0, 1500.0) } else { h.rng.range(-800.0, 800.0) };
        let y = surface + h.rng.range(50.0, 300.0);
        let speed = h.rng.range(30.0, 90.0) * if h.rng.next() < 0.5 { -1.0 } else { 1.0 };
        commands.spawn((thing(&rules, &pictures, "things/bug", Vec3::new(bx, y, 6.0), 1.0), Bug { home_y: y, speed, phase: h.rng.range(0.0, TAU) }, Round));
        count += 1;
    }
    // The gull spares the smallest.
    if gulls.is_empty() && on && run.live() && run.size >= 3 && at.y > surface - 320.0 {
        h.bird_wait -= dt;
        if h.bird_wait <= 0.0 {
            let side = if h.rng.next() < 0.5 { -1.0 } else { 1.0 };
            let y = (view.edges()[3] - 480.0).min(surface + 420.0).max(surface + 20.0);
            let gx = at.x + side * (view.size().x * 0.36).min(340.0);
            commands.spawn((thing(&rules, &pictures, "things/gull-up", Vec3::new(gx, y, 6.2), 1.0), Gull { velocity: Vec2::new(-side * 60.0, 0.0), wait: x.bird.warn, low: 0.0, mode: 0 }, Round));
        }
    }
    for (entity, mut g, mut t, mut sprite) in &mut gulls {
        g.wait -= dt;
        let here = t.translation.truncate();
        if g.mode == 0 && g.wait <= 0.0 {
            // It commits to where you are now: move!
            let target = Vec2::new(at.x, at.y.max(surface - 260.0));
            g.velocity = (target - here).normalize_or(Vec2::NEG_Y) * x.bird.speed;
            g.low = target.y;
            g.mode = 1;
        } else if g.mode == 1 && here.y <= g.low {
            g.mode = 2;
            g.velocity = Vec2::new(g.velocity.x * 0.6, x.bird.speed * 0.8);
            sea::burst(&mut commands, &bubble, Vec2::new(here.x, surface), 16, 220.0);
        }
        t.translation += (g.velocity * dt).extend(0.0);
        sprite.flip_x = g.velocity.x < 0.0;
        let name = if g.mode == 1 { "things/gull-dive" } else if (run.time * 4.0).fract() < 0.5 { "things/gull-up" } else { "things/gull-down" };
        sprite.image = pictures.get(name);
        sprite.color = if g.mode == 0 && (run.time * 8.0).fract() < 0.35 { Color::srgb(1.0, 0.45, 0.45) } else { Color::WHITE };
        if g.mode == 2 && t.translation.y > surface + 700.0 {
            h.bird_wait = h.rng.range(x.bird.every[0], x.bird.every[1]);
            commands.entity(entity).despawn();
        } else if g.mode != 0 && on && run.live() && run.safe <= 0.0 && at.distance(here) < my_r + 55.0 {
            g.mode = 2;
            g.velocity.y = x.bird.speed * 0.8;
            run.hurts.push(Hurt { name: "seabird".into(), how: Some("Snatched by a seabird"), at: here });
        }
    }
}

// The Grow Fish, sucking your dinner in, and the stars round your head when you're dizzy.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn treats(
    mut sea: Sea,
    time: Res<Time>,
    rules: Res<Rules>,
    controls: Res<Controls>,
    view: Res<View>,
    hazards: Option<ResMut<Hazards>>,
    mut run: ResMut<Run>,
    player: Single<(&Transform, &crate::fish::Swimmer), With<Me>>,
    mut prey: Query<(&Prey, &mut Transform), Without<Me>>,
    mut stars: Query<(&Star, &mut Transform, &mut Visibility, &mut Sprite), (Without<Me>, Without<Prey>, Without<Swirl>)>,
    mut swirls: Query<(&Swirl, &mut Transform, &mut Visibility), (Without<Me>, Without<Prey>, Without<Star>)>,
) {
    let Some(mut h) = hazards else { return };
    if run.still() {
        return;
    }
    let data = &rules.0;
    let x = &data.extras;
    let dt = time.delta_secs().min(0.05);
    let (me, swimmer) = player.into_inner();
    let at = me.translation.truncate();
    let face = swimmer.face;
    // The Grow Fish: a whole size in one bite.
    if run.live() && run.bonus.is_none() && run.size < data.stage.sizes {
        h.grow_wait -= dt;
        if h.grow_wait <= 0.0 {
            h.grow_wait = x.grow.every;
            if !prey.iter().any(|(p, _)| p.grow) {
                let side = if at.x + 700.0 > data.world_x || h.rng.next() < 0.5 { -1.0 } else { 1.0 };
                let limit = data.stage.depth - 200.0;
                let spot = Vec2::new(at.x + side * (view.size().x * 0.32).min(650.0), (at.y + h.rng.range(-200.0, 200.0)).clamp(-limit, limit));
                let tier = (run.size - 1).max(0);
                let fish = sea.fish(data, &mut run, data.fish.len(), spot, -side, None, tier);
                sea.commands.entity(fish).entry::<Prey>().and_modify(|mut p| p.grow = true);
                sea::popup(&mut sea.commands, "GROW FISH!".into(), spot + Vec2::Y * 90.0, view.size().y, Color::srgb(1.0, 0.85, 0.3));
            }
        }
    }
    // Suck: pull in the fish you can eat, from a cone in front of your mouth.
    h.sucking -= dt;
    if h.sucking <= 0.0 {
        h.suck_charge = (h.suck_charge + dt / x.suck.recharge).min(1.0);
    }
    if controls.suck && run.live() && h.suck_charge >= 1.0 && h.sucking <= 0.0 {
        h.sucking = x.suck.time;
        h.suck_charge = 0.0;
    }
    let range = x.suck.range + run.length * 2.0;
    let mouth = at + Vec2::new(face * run.length * 0.35, 0.0);
    let sucking = h.sucking > 0.0 && run.live();
    if sucking {
        for (p, mut t) in &mut prey {
            let here = t.translation.truncate();
            let d = here - at;
            let ahead = d.x * face;
            if run.size > p.tier && ahead > -run.length * 0.2 && d.length() < range && d.y.abs() < run.length * 0.5 + ahead.max(0.0) * 0.7 {
                t.translation = here.move_towards(mouth, x.suck.pull * dt).extend(t.translation.z);
            }
        }
    }
    for (s, mut t, mut seen) in &mut swirls {
        *seen = if sucking { Visibility::Inherited } else { Visibility::Hidden };
        let u = 1.0 - (run.time * 2.4 + s.0 as f32 / 9.0).fract();
        let angle = (s.0 % 3) as f32 * 0.42 - 0.42 + (s.0 as f32 * 2.7).sin() * 0.12;
        let way = Vec2::new(face * angle.cos(), angle.sin());
        t.translation = (mouth + way * range * u).extend(8.0);
        t.rotation = Quat::from_rotation_z(way.to_angle());
        t.scale = Vec3::new(0.4 + u * 1.2, 1.0, 1.0);
    }
    for (s, mut t, mut seen, mut sprite) in &mut stars {
        *seen = if run.confused > 0.0 && run.live() { Visibility::Inherited } else { Visibility::Hidden };
        let a = run.time * 5.0 + s.0 as f32 * TAU / 4.0;
        t.translation = (at + Vec2::new(face * run.length * 0.15 + a.cos() * run.length * 0.42, run.length * 0.42 + a.sin() * run.length * 0.12)).extend(8.0);
        sprite.custom_size = Some(Vec2::splat(run.length * 0.2));
    }
}

// The bottom of the sea is dark: you see a patch round you, wider for every glowing plankton you eat.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn dark(
    mut commands: Commands,
    time: Res<Time>,
    rules: Res<Rules>,
    view: Res<View>,
    lights: Res<Lights>,
    circles: Res<Circles>,
    boss: Res<crate::moray::Boss>,
    hazards: Option<ResMut<Hazards>>,
    mut run: ResMut<Run>,
    player: Single<&Transform, With<Me>>,
    mut veil: Query<(&Dark, &mut Transform, &mut Sprite, &mut Visibility), (Without<Me>, Without<Plankton>)>,
    mut plankton: Query<(Entity, &Plankton, &mut Transform), (Without<Me>, Without<Dark>)>,
) {
    let Some(mut h) = hazards else { return };
    if run.still() {
        return;
    }
    let data = &rules.0;
    let x = &data.extras.dark;
    let dt = time.delta_secs().min(0.05);
    let at = player.translation.truncate();
    let deep = data.depth_at(at.y) > 0.7 && run.bonus.is_none();
    h.glow = (h.glow - x.fade * dt).max(x.base);
    let mut count = 0;
    for (entity, p, mut t) in &mut plankton {
        let here = t.translation.truncate();
        if here.distance(at) > 2200.0 {
            commands.entity(entity).despawn();
            continue;
        }
        count += 1;
        t.translation.x += (run.time * 0.9 + p.0).sin() * 14.0 * dt;
        t.translation.y += (run.time * 0.7 + p.0).cos() * 14.0 * dt;
        t.scale = Vec3::splat(1.0 + (run.time * 4.0 + p.0).sin() * 0.2);
        let my_r = run.length * data.shape_r[&data.class(&run.class).shape];
        if run.live() && here.distance(at) < my_r + 34.0 {
            commands.entity(entity).despawn();
            h.glow = (h.glow + x.gain).min(x.max);
            run.score += 5 * data.level(run.size);
        }
    }
    if deep {
        for _ in 0..4 {
            if count >= x.plankton {
                break;
            }
            let p = Vec2::new(at.x + h.rng.range(-1500.0, 1500.0), h.rng.range(-data.stage.depth + 100.0, data.stage.depth * -0.4));
            if p.x.abs() < data.world_x && (p.y - at.y).abs() < 1200.0 && clear(&circles, p, 30.0) {
                let sprite = Sprite { image: lights.soft.clone(), custom_size: Some(Vec2::splat(60.0)), color: Color::srgb_u8(0x7d, 0xff, 0xd8), ..default() };
                commands.spawn((sprite, Transform::from_translation(p.extend(7.5)), Plankton(h.rng.range(0.0, TAU)), Round));
                count += 1;
            }
        }
    }
    // How dark it is where the camera looks. The Moray's lair stays dim: you can't fight what you can't see.
    let strength = ((data.depth_at(view.centre().y) - 0.74) / 0.16).clamp(0.0, 1.0) * if boss.fighting() { 0.45 } else { 1.0 };
    let r = h.glow + run.length * 0.5;
    let [x0, y0, x1, y1] = view.edges();
    let (x0, y0, x1, y1) = (x0 - 50.0, y0 - 50.0, x1 + 50.0, y1 + 50.0);
    for (d, mut t, mut sprite, mut seen) in &mut veil {
        *seen = if strength > 0.0 && run.bonus.is_none() { Visibility::Inherited } else { Visibility::Hidden };
        // The patch, then the black below, above, left and right of it.
        let (a, b) = match d.0 {
            0 => (at - Vec2::splat(r), at + Vec2::splat(r)),
            1 => (Vec2::new(x0, y0), Vec2::new(x1, (at.y - r).max(y0))),
            2 => (Vec2::new(x0, (at.y + r).min(y1)), Vec2::new(x1, y1)),
            3 => (Vec2::new(x0, at.y - r), Vec2::new((at.x - r).max(x0), at.y + r)),
            _ => (Vec2::new((at.x + r).min(x1), at.y - r), Vec2::new(x1, at.y + r)),
        };
        t.translation = ((a + b) / 2.0).extend(t.translation.z);
        sprite.custom_size = Some((b - a).max(Vec2::ZERO));
        sprite.color.set_alpha(strength);
        if d.0 > 0 {
            sprite.color = Color::srgba_u8(1, 4, 10, (strength * 255.0) as u8);
        }
    }
}
