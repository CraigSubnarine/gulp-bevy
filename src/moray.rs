// The Giant Moray. It hides in one of its rock's holes; a hole bubbles (the warning), it strikes out towards you
// and stays stretched out for a moment (bite its tail!), then pulls back in. Its jaws eat you. From updateLair.
use bevy::prelude::*;

use crate::{
    art::Pictures,
    fish::{strip, FishMaterial, Swimmer},
    game::{Hurt, Me, Phase, Progress, Round, Rules, Run, View},
    reef,
    rules::{apex_contact, apex_phase, Bite, Rng},
    sea::{self, Bubble},
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    /// Waiting for you to come to its rock.
    Lurk,
    Hide,
    /// The hole bubbles: it is coming.
    Tell,
    Lunge,
    /// Stretched out, tail showing.
    Out,
    Back,
    Dying,
}

pub struct Moray {
    pub mode: Mode,
    pub hp: u32,
    pub max: u32,
    pub at: Vec2,
    stage: usize,
    t: f32,
    left: u32,
    inv: f32,
    flash: f32,
    pub heading: Vec2,
    hole: usize,
    face: f32,
    wave: f32,
    entity: Entity,
}

#[derive(Resource, Default)]
pub struct Boss {
    pub moray: Option<Moray>,
    rng: u32,
}

impl Boss {
    pub fn fighting(&self) -> bool {
        self.moray.as_ref().is_some_and(|m| m.mode != Mode::Lurk)
    }
}

#[derive(Component)]
pub struct Body;

const LENGTH: f32 = 200.0; // a full-grown you in today's level-by-level game, which its size is measured against

#[allow(clippy::too_many_arguments)]
pub fn swim(
    mut commands: Commands,
    time: Res<Time>,
    rules: Res<Rules>,
    pictures: Res<Pictures>,
    bubble: Res<Bubble>,
    view: Res<View>,
    mut run: ResMut<Run>,
    mut progress: ResMut<Progress>,
    mut boss: ResMut<Boss>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FishMaterial>>,
    player: Single<(&Transform, &mut Swimmer), With<Me>>,
    mut body: Query<(&mut Transform, &mut Visibility, &MeshMaterial2d<FishMaterial>), (With<Body>, Without<Me>)>,
) {
    if run.phase == Phase::Building {
        boss.moray = None;
        boss.rng = run.seed;
    }
    if run.still() || run.phase == Phase::Building {
        return;
    }
    let data = &rules.0;
    let a = &data.apex;
    let len = LENGTH * a.size;
    let (me, mut swimmer) = player.into_inner();
    let at = me.translation.truncate();
    let lair = reef::lair(&rules, &run);
    let holes = reef::holes(&rules, &run);
    if boss.moray.is_none() {
        if !run.live() || run.size < data.stage.sizes || run.apex_done || run.bonus.is_some() {
            return;
        }
        let entity = commands
            .spawn((
                Mesh2d(meshes.add(strip(1.24, 0.62))),
                MeshMaterial2d(materials.add(FishMaterial::new(pictures.get("things/moray")))),
                Transform::from_xyz(lair.x, lair.y, 3.5),
                Visibility::Hidden,
                Body,
                Round,
            ))
            .id();
        boss.moray = Some(Moray {
            mode: Mode::Lurk, hp: a.hp, max: a.hp, at: lair, stage: 0, t: 0.0, left: 0, inv: 0.0, flash: 0.0,
            heading: Vec2::X, hole: 0, face: 1.0, wave: 0.0, entity,
        });
        return;
    }
    let dt = time.delta_secs().min(0.05);
    boss.rng = boss.rng.wrapping_add(1);
    let mut rng = Rng::new(boss.rng);
    let Some(m) = &mut boss.moray else { return };
    let rage = if m.stage > 0 { 1.35 } else { 1.0 };
    m.t -= dt;
    m.inv -= dt;
    m.flash = (m.flash - dt * 4.0).max(0.0);
    let say = |commands: &mut Commands, words: &str, at: Vec2| sea::popup(commands, words.to_string(), at, view.size().y * 0.7, Color::srgb(1.0, 0.9, 0.75));
    let strike = a.lunge * data.player.speed * rage / len; // the share of its length it shoots out in a second
    // Its body `k` of the way out of the hole (0 hidden, 1 fully out).
    let out = |m: &mut Moray, k: f32| m.at = holes[m.hole].0 + m.heading * len * (k - 0.5);
    match m.mode {
        Mode::Lurk => {
            if at.distance(lair) < 1300.0 {
                (m.mode, m.t) = (Mode::Hide, 1.2);
                say(&mut commands, &format!("\"{}\"", a.intro), lair + Vec2::Y * 600.0);
            }
        }
        Mode::Hide if m.t <= 0.0 => {
            // The nearest hole to you, or another one.
            let mut order = [0, 1, 2];
            order.sort_by(|&i, &j| at.distance(holes[i].0).total_cmp(&at.distance(holes[j].0)));
            m.hole = if rng.next() < 0.6 { order[0] } else { order[1 + (rng.next() * 2.0) as usize % 2] };
            let kinds = &a.phases[m.stage];
            let kind = &kinds[(rng.next() * kinds.len() as f64) as usize % kinds.len()];
            m.left = if kind == "double" { 2 } else { 1 };
            (m.mode, m.t) = (Mode::Tell, a.tell / rage);
        }
        Mode::Tell => {
            let (hole, dir) = holes[m.hole];
            if (run.time * 30.0) as i32 % 2 == 0 {
                sea::burst(&mut commands, &bubble, hole + Vec2::Y * 40.0, 1, 60.0);
            }
            if m.t <= 0.0 {
                // Towards where you are, but never back through its own rock.
                let side = if dir != 0.0 { dir } else if at.x < hole.x { -1.0 } else { 1.0 };
                let tilt = (at.y - hole.y).atan2(((at.x - hole.x) * side).max(1.0)).clamp(if dir != 0.0 { -0.6 } else { 0.0 }, 0.6);
                m.heading = Vec2::new(side * tilt.cos(), tilt.sin());
                m.face = side;
                (m.mode, m.t) = (Mode::Lunge, 1.0 / strike);
                out(m, 0.0);
            }
        }
        Mode::Lunge => {
            out(m, (1.0 - m.t * strike).clamp(0.0, 1.0));
            if m.t <= 0.0 {
                (m.mode, m.t) = (Mode::Out, if m.stage > 0 { 1.5 } else { 2.0 });
                out(m, 1.0);
            }
        }
        Mode::Out if m.t <= 0.0 => (m.mode, m.t) = (Mode::Back, 0.5),
        Mode::Back => {
            out(m, (m.t / 0.5).clamp(0.0, 1.0));
            if m.t <= 0.0 {
                m.left = m.left.saturating_sub(1);
                m.t = if m.left > 0 { 0.25 } else if m.stage > 0 { 1.1 } else { 1.6 } + if m.left > 0 { 0.0 } else { rng.next() as f32 * 0.6 };
                m.mode = Mode::Hide;
            }
        }
        Mode::Dying => m.at.y -= 260.0 * dt, // rolls over, sinks and shrinks away
        _ => {}
    }

    // You bite its tail; its jaws bite you; anything else just pushes you apart.
    let seen = matches!(m.mode, Mode::Lunge | Mode::Out | Mode::Back);
    if seen && run.live() {
        let (p, h, r) = ((m.at.x, m.at.y), (m.heading.x, m.heading.y), len * a.touch);
        let bite = apex_contact(p, h, len, r, (at.x, at.y), run.length * data.shape_r["oval"] * run.stats.reach, a.head_share);
        let mine = apex_contact(p, h, len, r, (at.x, at.y), run.length * data.shape_r[&data.class(&run.class).shape], a.head_share);
        if bite == Some(Bite::Tail) && m.inv <= 0.0 {
            let boosting = run.boost > 0.0;
            let damage = if boosting { a.boost_damage } else { 1 } + run.stats.apex_damage;
            let points = a.bite_points * damage * data.level(run.size);
            m.hp = m.hp.saturating_sub(damage);
            (m.inv, m.flash) = (a.inv, 1.0);
            run.score += points;
            say(&mut commands, &format!("{}BITE! +{points}", if damage > 1 { "BOOST " } else { "" }), m.at + Vec2::Y * len * 0.15);
            swimmer.velocity = (at - m.at).normalize_or(Vec2::Y) * 500.0; // you bounce off
            run.boost = 0.0;
            sea::burst(&mut commands, &bubble, at, 28, 260.0);
            if m.hp == 0 {
                (m.mode, m.t) = (Mode::Dying, 1.8);
                progress.apex_beaten = true;
                let bonus = a.bonus * data.level(run.size);
                run.score += bonus;
                run.points += 1;
                run.safe = 99.0;
                say(&mut commands, &format!("\"{}\"", a.defeat), m.at + Vec2::Y * len * 0.35);
                run.say(&format!("{} DEFEATED!", a.short.to_uppercase()), format!("+{bonus} - +1 skill point"), 1.8);
                sea::burst(&mut commands, &bubble, m.at, 60, 400.0);
            } else {
                let phase = apex_phase(m.hp, m.max, a.phases.len());
                if phase > m.stage {
                    m.stage = phase; // angry: more attacks
                    say(&mut commands, &format!("\"{}\"", a.rage), m.at + Vec2::Y * len * 0.35);
                } else {
                    m.left = 0;
                }
                (m.mode, m.t) = (Mode::Back, 0.45); // bitten: it yanks itself back in
            }
        } else if mine == Some(Bite::Head) && run.safe <= 0.0 {
            run.hurts.push(Hurt { name: "Giant Moray".into(), how: None, at: m.at });
            (m.mode, m.t) = (Mode::Back, 0.45);
        } else if mine.is_some() {
            swimmer.velocity += (at - m.at).normalize_or(Vec2::Y) * 60.0;
        }
    }

    if let Ok((mut t, mut visibility, material)) = body.get_mut(m.entity) {
        let shown = seen || m.mode == Mode::Dying;
        *visibility = if shown { Visibility::Inherited } else { Visibility::Hidden };
        let shrink = if m.mode == Mode::Dying { (m.t / 1.8).max(0.01) } else { 1.0 };
        t.translation = m.at.extend(3.5);
        t.scale = Vec3::new(len * m.face * shrink, len * shrink, 1.0);
        t.rotation = Quat::from_rotation_z((m.heading.y.atan2(m.heading.x.abs()) * m.face) + if m.mode == Mode::Dying { (1.8 - m.t) * 4.0 } else { 0.0 });
        // It ripples like a snake, faster when it strikes; the jaws gape while it is out.
        m.wave += dt * match m.mode { Mode::Lunge => 15.0, Mode::Back => 12.0, _ => 6.5 };
        let picture = pictures.get(if matches!(m.mode, Mode::Lunge | Mode::Out) { "things/moray-open" } else { "things/moray" });
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.slither(picture, 0.06, m.wave, m.flash);
        }
    }

    // Gone: the reef is yours. With all five shards the portal opens; without them, go and find the rest.
    if m.mode == Mode::Dying && m.t <= 0.0 {
        commands.entity(m.entity).despawn();
        boss.moray = None;
        run.apex_done = true;
        run.safe = 2.0;
        let (n, all) = (run.shard_count(), data.shards_per_zone);
        if n >= all {
            progress.portals += 1;
            run.go(Phase::Won);
        } else {
            let more = all - n;
            run.say("THE REEF IS YOURS!", format!("The portal needs {more} more shard{}. Follow the arrow", if more > 1 { "s" } else { "" }), 3.5);
        }
    }
}
