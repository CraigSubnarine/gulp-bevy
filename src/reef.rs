// What the reef holds: the wreck, the Moray's rock, the five shards, the oysters and the power-up bubbles.
use bevy::prelude::*;

use crate::{
    art::{thing, Pictures},
    game::{Hurt, Me, Phase, Prey, Progress, Round, Rules, Run, View},
    rules::{Behavior, Rng, Shell, PICKUPS},
    sea::{self, floor_y, painted, Bubble, Circles},
};

#[derive(Resource)]
pub struct Reef {
    pick_wait: f32,
    rng: Rng,
}

#[derive(Component)]
pub struct Shard(pub usize);

#[derive(Component)]
pub struct Oyster {
    t: f32,
    has: bool,
    black: bool,
    regrow: f32,
    was: Shell,
    rng: Rng,
}

#[derive(Component)]
pub struct Pickup {
    kind: &'static str,
    left: f32,
    phase: f32,
}

/// The holes in the Moray's rock: where, and which way it strikes from them (0: towards you).
pub fn holes(rules: &Rules, run: &Run) -> [(Vec2, f32); 3] {
    let floor = -rules.0.stage.depth - 20.0;
    [(-560.0, 170.0, -1.0), (560.0, 190.0, 1.0), (0.0, 790.0, 0.0)].map(|(x, y, dir)| (Vec2::new(run.lair_x + x, floor + y), dir))
}
/// Where you find the Moray's rock.
pub fn lair(rules: &Rules, run: &Run) -> Vec2 {
    Vec2::new(run.lair_x, -rules.0.stage.depth + 450.0)
}

// The wreck's solid parts. The dice must match the ones the picture was painted with (tools/export-art.js).
fn wreck_circles(floor: f32, x0: f32) -> Vec<(Vec2, f32)> {
    let mut seed: u64 = 7;
    let mut roll = |a: f32, b: f32| {
        seed = (seed * 16807) % 2_147_483_647;
        a + (seed as f64 / 2_147_483_647.0) as f32 * (b - a)
    };
    let mut out = vec![];
    for (cx, cy, len, h, tilt) in [(-470.0, 150.0, 680.0f32, 230.0f32, 0.22f32), (450.0, 165.0, 620.0, 240.0, -0.3)] {
        let n = (len / (h * 0.75)).ceil() as i32;
        for k in 0..n {
            let t = -len / 2.0 + h / 2.0 + k as f32 * (len - h) / (n - 1).max(1) as f32;
            out.push((Vec2::new(x0 + cx + tilt.cos() * t, floor + cy + tilt.sin() * t), h * 0.55));
        }
    }
    // The mast, snapped in the middle: the way down to the shard.
    let mast = |x: f32| floor + 520.0 + (400.0 - 520.0) * (x + 560.0) / 1120.0;
    for (a, b) in [(-560.0f32, -210.0f32), (210.0, 560.0)] {
        for k in 0..=4 {
            let x = a + (b - a) * k as f32 / 4.0;
            out.push((Vec2::new(x0 + x, mast(x)), 40.0));
        }
    }
    let crates = [-980.0 + roll(-60.0, 60.0), 920.0 + roll(-60.0, 60.0), -1130.0 + roll(-40.0, 40.0)];
    for x in crates {
        let s = roll(90.0, 130.0);
        roll(-0.2, 0.2);
        out.push((Vec2::new(x0 + x, floor + s / 2.0), s * 0.62));
    }
    out
}

pub fn build(
    mut commands: Commands,
    rules: Res<Rules>,
    run: Res<Run>,
    pictures: Res<Pictures>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut circles: ResMut<Circles>,
) {
    if run.phase != Phase::Building {
        return;
    }
    let data = &rules.0;
    let depth = data.stage.depth;
    let floor = -depth - 20.0;
    let mut rng = Rng::new(run.seed ^ 0x5ea);
    let white = materials.add(ColorMaterial::default());
    commands.spawn((thing(&rules, &pictures, "things/wreck", Vec3::new(run.wreck_x, floor, -5.5), 1.0), Round));
    commands.spawn((thing(&rules, &pictures, "things/lair", Vec3::new(run.lair_x, floor, -5.4), 1.0), Round));
    circles.0.extend(wreck_circles(floor, run.wreck_x));
    circles.0.extend([(0.0, 260.0, 380.0), (-330.0, 150.0, 240.0), (330.0, 170.0, 240.0), (0.0, 560.0, 230.0)].map(|(x, y, r)| (Vec2::new(run.lair_x + x, floor + y), r)));

    // Five shards: four above floating rocks, each deeper than the last, and one in the wreck.
    let mut spots = vec![];
    for depth_of in [0.15, 0.32, 0.5, 0.68] {
        let y = data.y_at(depth_of);
        let mut near: Vec<_> = circles.1.iter().filter(|c| c.0.x.abs() < 4500.0).copied().collect();
        near.sort_by(|a, b| (a.0.y - y).abs().total_cmp(&(b.0.y - y).abs()));
        near.truncate(4);
        let (c, r) = near[((rng.next() * near.len() as f64) as usize).min(near.len() - 1)];
        spots.push(c + Vec2::new(0.0, r * 1.7 + 70.0));
    }
    spots.push(Vec2::new(run.wreck_x, floor + 95.0));
    for (i, at) in spots.into_iter().enumerate() {
        // A shaft of gold light over it, so you can spot it from a way off.
        let (lit, gone) = (Color::srgba(1.0, 0.9, 0.5, 0.38), Color::srgba(1.0, 0.9, 0.5, 0.0));
        let beam = painted(&[(Vec2::new(-30.0, -40.0), lit), (Vec2::new(30.0, -40.0), lit), (Vec2::new(-95.0, 900.0), gone), (Vec2::new(95.0, 900.0), gone)], vec![0, 1, 2, 2, 1, 3]);
        let (sprite, transform) = thing(&rules, &pictures, "things/shard", at.extend(0.6), 1.0);
        commands
            .spawn((sprite, transform, Shard(i), Round))
            .with_child((Mesh2d(meshes.add(beam)), MeshMaterial2d(white.clone()), Transform::from_xyz(0.0, 0.0, -0.1)));
    }

    // Oysters on the sand.
    let size = data.oyster.size;
    let mut taken: Vec<f32> = vec![];
    for i in 0..data.oyster.per_level {
        let mut x = 0.0;
        for _ in 0..30 {
            x = rng.range(-1.0, 1.0) * (data.world_x - 600.0);
            if x.abs() > 700.0 && taken.iter().all(|o: &f32| (o - x).abs() > size * 3.0) && circles.0.iter().all(|(c, r)| (c.x - x).abs() > r + size || c.y > floor + r + size) {
                break;
            }
        }
        taken.push(x);
        let black = rng.next() < data.oyster.black_chance;
        commands.spawn((
            thing(&rules, &pictures, "things/oyster-closed", Vec3::new(x, floor_y(depth, x) - 26.0, 0.7), size),
            Oyster { t: rng.range(0.0, 6.0), has: true, black, regrow: 0.0, was: Shell::Closed, rng: Rng::new(run.seed.wrapping_add(i)) },
            Round,
        ));
    }
    commands.insert_resource(Reef { pick_wait: data.pickups.every * 0.5, rng: Rng::new(run.seed ^ 0x91c) });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn shards_and_oysters(
    mut commands: Commands,
    time: Res<Time>,
    rules: Res<Rules>,
    pictures: Res<Pictures>,
    bubble: Res<Bubble>,
    view: Res<View>,
    mut run: ResMut<Run>,
    mut progress: ResMut<Progress>,
    player: Single<&Transform, With<Me>>,
    mut shards: Query<(Entity, &Shard, &mut Transform), (Without<Me>, Without<Oyster>)>,
    mut oysters: Query<(&mut Oyster, &mut Sprite, &Transform), (Without<Me>, Without<Shard>)>,
) {
    if run.still() {
        return;
    }
    let data = &rules.0;
    let dt = time.delta_secs().min(0.05);
    let at = player.translation.truncate();
    let my_r = run.length * data.shape_r[&data.class(&run.class).shape];
    let pull = if run.stats.magnet { 120.0 } else { 0.0 };
    let live = run.live() && run.bonus.is_none();
    for (entity, shard, mut t) in &mut shards {
        t.scale.x = (run.time * 1.5 + shard.0 as f32).cos().abs().max(0.35);
        if !live || at.distance(t.translation.truncate()) > my_r + 45.0 + pull {
            continue;
        }
        run.shards[shard.0] = true;
        commands.entity(entity).despawn();
        let points = data.shards.points * data.level(run.size);
        run.score += points;
        let (n, all) = (run.shard_count(), data.shards_per_zone);
        let words = if n < all {
            format!("+{points} - the others glow at other depths: find all {all} to open the portal")
        } else if run.apex_done {
            "The orb is whole!".into()
        } else {
            "The orb is whole! Beat the Moray to open the portal".into()
        };
        run.say(&format!("SHARD {n}/{all}"), words, 2.2);
        sea::burst(&mut commands, &bubble, t.translation.truncate(), 30, 260.0);
        if run.apex_done && n >= all {
            progress.portals += 1;
            run.go(Phase::Won);
        }
    }
    let o = &data.oyster;
    let size = o.size;
    for (mut oyster, mut sprite, transform) in &mut oysters {
        oyster.t += dt;
        let shell = o.phase(oyster.t, run.stats.oyster_open);
        let open = matches!(shell, Shell::Open | Shell::Tell);
        if !oyster.has {
            oyster.regrow -= dt;
            if oyster.regrow <= 0.0 && shell == Shell::Closed {
                oyster.has = true; // a new pearl grows inside
                oyster.black = oyster.rng.next() < o.black_chance;
            }
        }
        // The shell's zero point, from where the closed picture was put.
        let base = transform.translation.truncate() - Vec2::new(rules.0.sizes["things/oyster-closed"][2], rules.0.sizes["things/oyster-closed"][3]) * size;
        let name = match (open, oyster.has, oyster.black) {
            (false, _, _) => "things/oyster-closed",
            (true, false, _) => "things/oyster-empty",
            (true, true, false) => "things/oyster-white",
            (true, true, true) => "things/oyster-black",
        };
        let picture = pictures.get(name);
        if sprite.image != picture {
            sprite.image = picture;
        }
        // It shivers before it snaps.
        sprite.flip_x = shell == Shell::Tell && (oyster.t * 24.0) as i32 % 2 == 0;
        if live && oyster.has && open && at.distance(base + Vec2::Y * size * 0.25) < my_r + size * 0.14 + pull {
            oyster.has = false;
            oyster.regrow = o.regrow;
            let pearls = if oyster.black { o.black_pearls } else { 1 } * run.stats.pearl_mul;
            let points = if oyster.black { o.black } else { o.white } * data.level(run.size);
            let before = run.pearls / data.pearls_per_point;
            run.pearls += pearls;
            run.score += points;
            let name = if oyster.black { "BLACK PEARL" } else { "PEARL" };
            sea::popup(&mut commands, format!("{name} +{points}"), base + Vec2::Y * size * 0.6, view.size().y, Color::srgb(1.0, 0.85, 0.3));
            sea::burst(&mut commands, &bubble, base + Vec2::Y * size * 0.3, 14, 150.0);
            let gained = run.pearls / data.pearls_per_point - before;
            if gained > 0 {
                run.points += gained; // every few pearls: a bonus skill point
                sea::popup(&mut commands, "+1 SKILL POINT".into(), at + Vec2::Y * run.length * 1.4, view.size().y, Color::srgb(0.6, 1.0, 0.8));
            }
        }
        if live && shell == Shell::Snap && oyster.was != Shell::Snap && run.safe <= 0.0 && (at.x - base.x).abs() < size * 0.45 + my_r * 0.3 && at.y - base.y < size * 0.3 + my_r * 0.5 {
            if run.size <= 4 && !run.stats.oyster_proof {
                run.hurts.push(Hurt { name: "oyster".into(), how: Some("Snapped up by an oyster"), at: base });
            } else {
                run.stun = o.pinch * run.stats.stun; // too big to swallow: just a nasty pinch
                sea::popup(&mut commands, "PINCHED!".into(), at + Vec2::Y * run.length * 0.8, view.size().y, Color::srgb(1.0, 0.55, 0.45));
            }
        }
        oyster.was = shell;
    }
}

// A bubble drifts down from the top of the screen now and then; swim into it to take its power.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn pickups(
    mut commands: Commands,
    time: Res<Time>,
    rules: Res<Rules>,
    pictures: Res<Pictures>,
    bubble: Res<Bubble>,
    view: Res<View>,
    mut run: ResMut<Run>,
    reef: Option<ResMut<Reef>>,
    player: Single<&Transform, With<Me>>,
    mut bubbles: Query<(Entity, &mut Pickup, &mut Transform, &mut Visibility), Without<Me>>,
    mut prey: Query<(&mut Prey, &Transform), (Without<Me>, Without<Pickup>)>,
) {
    let Some(mut reef) = reef else { return };
    if !run.live() || run.bonus.is_some() {
        return;
    }
    let data = &rules.0;
    let p = &data.pickups;
    let dt = time.delta_secs().min(0.05);
    let at = player.translation.truncate();
    reef.pick_wait -= dt;
    if bubbles.is_empty() && reef.pick_wait <= 0.0 {
        reef.pick_wait = p.every;
        let kind = p.roll(&mut reef.rng);
        let edge = data.world_x - 200.0;
        let x = (at.x + reef.rng.range(-0.35, 0.35) * view.size().x).clamp(-edge, edge);
        let y = (at.y + view.size().y * 0.45).min(data.stage.depth - 80.0);
        commands.spawn((thing(&rules, &pictures, &format!("things/pickup-{kind}"), Vec3::new(x, y, 6.0), 1.0), Pickup { kind, left: p.life, phase: x }, Round));
    }
    for (entity, mut b, mut t, mut seen) in &mut bubbles {
        b.left -= dt;
        t.translation.y -= p.fall * dt;
        t.translation.x += (run.time * 1.3 + b.phase).sin() * 25.0 * dt;
        let here = t.translation.truncate();
        let d = at.distance(here);
        if run.stats.magnet && d < 700.0 && d > 1.0 {
            t.translation += ((at - here) / d * 320.0 * dt).extend(0.0);
        }
        *seen = if b.left > 2.0 || (run.time * 6.0).fract() < 0.6 { Visibility::Inherited } else { Visibility::Hidden }; // blinks before it pops
        if b.left <= 0.0 || here.y < -data.stage.depth + 40.0 {
            sea::burst(&mut commands, &bubble, here, 10, 100.0);
            commands.entity(entity).despawn();
            continue;
        }
        if d > run.length * 0.35 + 48.0 {
            continue;
        }
        // Yours.
        commands.entity(entity).despawn();
        let k = &p.kinds[b.kind];
        sea::popup(&mut commands, k.name.to_uppercase(), at + Vec2::Y * run.length, view.size().y, Color::srgb(0.6, 1.0, 0.9));
        sea::burst(&mut commands, &bubble, at, 18, 220.0);
        if let Some(time) = k.time {
            run.power = PICKUPS.iter().find(|n| **n == b.kind).map(|n| (*n, time));
        }
        match b.kind {
            "shield" => run.shields += 1,
            "life" => run.lives = (run.lives + 1).min(k.max.unwrap_or(2)),
            "shock" => {
                // Fish near you go limp.
                for (mut f, t) in &mut prey {
                    if at.distance(t.translation.truncate()) < k.range.unwrap_or(900.0) {
                        f.stun = k.time.unwrap_or(3.0);
                        f.chase = 0.0;
                        f.rest = f.rest.max(f.stun);
                    }
                }
                ring(&mut commands, &bubble, at, k.range.unwrap_or(900.0));
            }
            "shrink" => {
                // Fish one size bigger than you shrink into food.
                for (mut f, t) in &mut prey {
                    let s = data.species(f.species);
                    if f.tier == run.size + 1 && s.behavior != Behavior::Puff && (t.translation.x - at.x).abs() < 1400.0 {
                        f.shrink = k.time.unwrap_or(6.0);
                    }
                }
                ring(&mut commands, &bubble, at, 700.0);
            }
            _ => {}
        }
    }
}

/// A burst of bubbles all round, for a jolt or a blast.
pub fn ring(commands: &mut Commands, bubble: &Bubble, at: Vec2, reach: f32) {
    for i in 0..36 {
        let a = i as f32 / 36.0 * std::f32::consts::TAU;
        sea::burst(commands, bubble, at + Vec2::from_angle(a) * reach * 0.45, 1, reach);
    }
}
