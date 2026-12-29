// What's behind the play area: three hazed layers of reef that slide past more slowly the further off they are,
// and clouds and land above the water (js/scenery.js).
use bevy::prelude::*;

use crate::{
    art::{thing, Pictures},
    game::{Rules, View},
    rules::Rng,
    sea::{floor_y, painted},
};

/// A layer of the background: how big and fast it looks against the play area (sideways only for the sky).
#[derive(Component)]
pub struct Layer {
    k: f32,
    sky: bool,
}

pub fn build(mut commands: Commands, rules: Res<Rules>, pictures: Res<Pictures>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<ColorMaterial>>) {
    let (half, depth) = (rules.0.world_x, rules.0.stage.depth);
    let white = materials.add(ColorMaterial::default());
    let mut rng = Rng::new(17);
    let span = half + 1600.0;
    let base = -depth - 50.0;
    // (how big and fast, how hazed, the sand's colour, props, spires, where the layer sits in the picture)
    let layers = [(0.34, Color::srgb_u8(0x3c, 0x5c, 0x6c), 130, 9, -26.0), (0.54, Color::srgb_u8(0x63, 0x78, 0x76), 150, 9, -24.0), (0.78, Color::srgb_u8(0x96, 0x99, 0x84), 170, 0, -22.0)];
    for (i, &(k, sand, props, spires, z)) in layers.iter().enumerate() {
        commands.spawn((Transform::from_xyz(0.0, 0.0, z), Visibility::default(), Layer { k, sky: false })).with_children(|layer| {
            let (mut points, mut triangles) = (Vec::new(), Vec::new());
            let steps = 200u32;
            for s in 0..=steps {
                let x = -span + 2.0 * span * s as f32 / steps as f32;
                points.push((Vec2::new(x, floor_y(depth, x * 1.3) - 40.0 - 10.0 + 40.0), sand));
                points.push((Vec2::new(x, base - 2000.0), sand));
                if s < steps {
                    let n = s * 2;
                    triangles.extend([n, n + 1, n + 2, n + 2, n + 1, n + 3]);
                }
            }
            layer.spawn((Mesh2d(meshes.add(painted(&points, triangles))), MeshMaterial2d(white.clone()), Transform::from_xyz(0.0, 0.0, 0.0)));
            let mut put = |name: &str, x: f32, y: f32, scale: f32, flip: bool, z: f32| {
                let (mut sprite, transform) = thing(&rules, &pictures, name, Vec3::new(x, y, z), scale);
                sprite.flip_x = flip;
                layer.spawn((sprite, transform));
            };
            for s in 0..spires {
                let x = -span + (s as f32 + 0.5) * 2.0 * span / spires as f32 + rng.range(-200.0, 200.0);
                put(&format!("back/spire{i}"), x, base - 30.0, rng.range(0.8, 1.9), rng.next() < 0.5, 0.1);
            }
            for p in 0..props {
                let roll = rng.next();
                let kind = if roll < 0.26 { "branch" } else if roll < 0.42 { "brain" } else if roll < 0.58 { "tube" } else if roll < 0.70 { "fan" } else if roll < 0.80 { "rock" } else if roll < 0.90 { "weed" } else { "anemone" };
                let x = rng.range(-span, span);
                put(&format!("back/{kind}{i}"), x, floor_y(depth, x * 1.3) - rng.range(0.0, 40.0), rng.range(0.65, 1.35), rng.next() < 0.5, 0.2 + p as f32 * 0.001);
            }
        });
    }
    // Clouds, low ones small and faint, higher ones bigger, and islands on the horizon.
    let surface = depth;
    for (k, gap, lift, scale, alpha, what, z) in [(0.07, 430.0, 100.0, 0.44, 0.75, "cloud", -28.9), (0.2, 780.0, 320.0, 0.8, 0.95, "cloud", -28.8), (0.12, 2100.0, -20.0, 0.9, 1.0, "coast", -28.7)] {
        commands.spawn((Transform::from_xyz(0.0, 0.0, z), Visibility::default(), Layer { k, sky: true })).with_children(|layer| {
            let mut x = -half * k - 3000.0;
            let mut n = 0;
            while x < half * k + 3000.0 {
                let count = if what == "cloud" { 3 } else { 2 };
                let at = Vec3::new(x + rng.range(0.0, 300.0), surface + lift + rng.range(0.0, 90.0), n as f32 * 0.001);
                let (mut sprite, transform) = thing(&rules, &pictures, &format!("back/{what}{}", n % count), at, scale * rng.range(0.8, 1.3));
                sprite.color = Color::WHITE.with_alpha(alpha);
                layer.spawn((sprite, transform));
                x += gap;
                n += 1;
            }
        });
    }
}

// A layer shrinks towards the middle of the screen and moves with you, which is what being far away looks like.
pub fn parallax(view: Res<View>, mut layers: Query<(&Layer, &mut Transform)>) {
    let centre = view.centre();
    for (layer, mut t) in &mut layers {
        let k = layer.k;
        t.translation.x = centre.x * (1.0 - k);
        if !layer.sky {
            t.translation.y = centre.y * (1.0 - k);
            t.scale = Vec3::new(k, k, 1.0);
        }
    }
}
