// The two bonus rounds on the way up: an all-you-can-eat feast after size 5, and a race through rings after
// size 9. They happen in the shallows, with nothing that can end your run; afterwards you're back where you were.
use bevy::prelude::*;

use crate::{
    fish::Swimmer,
    game::{Me, Prey, Round, Rules, Run, Sea, View},
    rules::Rng,
    sea::{self, Bubble},
};

pub struct Bonus {
    pub kind: &'static str,
    pub left: f32,
    pub eaten: u32,
    pub next: usize,
    pub gates: Vec<Vec2>,
    /// Seconds the result stays up.
    over: Option<f32>,
    back: Vec2,
}

#[derive(Component)]
pub struct Gate(usize);

#[allow(clippy::too_many_arguments)]
pub fn play(
    mut sea: Sea,
    time: Res<Time>,
    rules: Res<Rules>,
    bubble: Res<Bubble>,
    view: Res<View>,
    mut run: ResMut<Run>,
    player: Single<(&mut Transform, &mut Swimmer), With<Me>>,
    prey: Query<Entity, With<Prey>>,
    mut gates: Query<(Entity, &Gate, &mut Transform, &MeshMaterial2d<ColorMaterial>), Without<Me>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    if !run.live() {
        return;
    }
    let data = &rules.0;
    let x = &data.extras;
    let dt = time.delta_secs().min(0.05);
    let (mut transform, mut swimmer) = player.into_inner();
    let at = transform.translation.truncate();

    // Time for one?
    if run.bonus.is_none() {
        let Some(kind) = run.bonus_next else { return };
        if run.belly > 0.0 || run.tree_wait > 0.0 || run.size >= data.stage.sizes {
            return;
        }
        run.bonus_next = None;
        let start = Vec2::new(0.0, data.stage.depth - 900.0);
        for e in &prey {
            sea.commands.entity(e).despawn();
        }
        let mut list = vec![];
        if kind == "race" {
            let r = &x.race;
            let mut rng = Rng::new(run.seed ^ 0x7ace);
            let (mut gx, mut gy) = (280.0, start.y);
            for i in 0..r.gates {
                for _ in 0..40 {
                    let y = (gy + rng.range(-450.0, 450.0)).clamp(start.y - 750.0, data.stage.depth - 200.0);
                    if sea.circles.0.iter().all(|(c, cr)| c.distance(Vec2::new(gx, y)) > cr + 130.0) {
                        gy = y;
                        break;
                    }
                }
                list.push(Vec2::new(gx, gy));
                // A ring: a dark edge with a bright one inside it.
                let ring = sea.commands.spawn((Transform::from_xyz(gx, gy, 0.9), Visibility::default(), Gate(i), Round, MeshMaterial2d(materials.add(ColorMaterial::from_color(Color::WHITE))))).id();
                let edge = materials.add(ColorMaterial::from_color(Color::srgb_u8(0x0a, 0x1c, 0x2c)));
                sea.commands.entity(ring).insert(Mesh2d(meshes.add(Annulus::new(r.r - 11.0, r.r + 11.0))));
                sea.commands.entity(ring).with_child((Mesh2d(meshes.add(Annulus::new(r.r - 17.0, r.r + 17.0))), MeshMaterial2d(edge), Transform::from_xyz(0.0, 0.0, -0.01)));
                gx += r.spacing;
            }
        }
        transform.translation = start.extend(transform.translation.z);
        swimmer.velocity = Vec2::ZERO;
        let seconds = if kind == "feast" { x.feast.time } else { x.race.time };
        run.bonus = Some(Bonus { kind, left: seconds, eaten: 0, next: 0, gates: list, over: None, back: at });
        run.safe = 2.0;
        run.deep = false;
        let words = if kind == "feast" {
            format!("All you can eat! No hunters: gulp as many as you can in {seconds:.0} seconds")
        } else {
            format!("Race the clock! Swim through all {} rings. Each one adds time", x.race.gates)
        };
        run.say("BONUS ROUND", words, 3.0);
        return;
    }

    let level = data.level(run.size);
    let charges = run.stats.boost_charges;
    let r = &x.race;
    let mine = run.length * data.shape_r["torpedo"];
    let Some(mut b) = run.bonus.take() else { return };
    let mut finished = None;
    if let Some(over) = &mut b.over {
        *over -= dt;
        if *over <= 0.0 {
            // Back to where you left off.
            for e in &prey {
                sea.commands.entity(e).despawn();
            }
            for (e, ..) in &gates {
                sea.commands.entity(e).despawn();
            }
            transform.translation = b.back.extend(transform.translation.z);
            swimmer.velocity = Vec2::ZERO;
            run.safe = 2.0;
            for _ in 0..18 {
                sea.arrive(data, &mut run, &view, b.back, true);
            }
            return;
        }
    } else {
        b.left -= dt;
        if b.kind == "race"
            && let Some(&gate) = b.gates.get(b.next)
            && at.distance(gate) < r.r + mine * 0.5
        {
            b.next += 1;
            b.left += r.add;
            let points = r.points * level;
            run.score += points;
            run.charge = charges; // every ring refills your boost
            sea::popup(&mut sea.commands, format!("+{}s  +{points}", r.add), gate + Vec2::Y * r.r, view.size().y, Color::srgb(1.0, 0.85, 0.3));
            sea::burst(&mut sea.commands, &bubble, gate, 20, 260.0);
            if b.next >= b.gates.len() {
                finished = Some(true);
            }
        }
        if finished.is_none() && b.left <= 0.0 {
            finished = Some(false);
        }
    }
    if let Some(won) = finished {
        b.over = Some(2.2);
        let (title, words, bonus) = if b.kind == "race" {
            let bonus = if won { (b.left * r.per_second).round() as u32 * level } else { 0 };
            if won {
                ("FINISHED!", format!("All {} rings - +{bonus} for {:.1}s to spare", b.gates.len(), b.left), bonus)
            } else {
                ("TIME'S UP!", format!("{}/{} rings", b.next, b.gates.len()), bonus)
            }
        } else {
            let bonus = b.eaten * x.feast.per_fish * level;
            ("FEAST OVER!", format!("{} fish gulped - +{bonus}", b.eaten), bonus)
        };
        run.score += bonus;
        run.say(title, words, 2.2);
    }
    for (_, gate, mut t, material) in &mut gates {
        t.scale = Vec3::new(0.55, 1.0, 1.0) * if gate.0 == b.next { 1.0 + (run.time * 7.0).sin() * 0.05 } else { 1.0 };
        if let Some(mut m) = materials.get_mut(&material.0) {
            m.color = if gate.0 < b.next {
                Color::NONE
            } else if gate.0 == b.next {
                Color::srgb_u8(0xff, 0xd2, 0x3b)
            } else {
                Color::srgba(0.9, 0.98, 1.0, 0.45)
            };
        }
    }
    run.bonus = Some(b);
}
