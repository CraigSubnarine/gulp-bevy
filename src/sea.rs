// The water, the sand, the floating rocks, the dashed line where safe water ends, bubbles and floating words.
use bevy::{asset::RenderAssetUsages, mesh::Indices, mesh::PrimitiveTopology, prelude::*};

use crate::{
    fish,
    game::{Phase, Rules, Run, View},
    rules::Rng,
};

/// The solid things fish bump into: centre and radius.
#[derive(Resource, Default)]
pub struct Circles(pub Vec<(Vec2, f32)>);

// A flat shape whose colour is set corner by corner.
fn painted(points: &[(Vec2, Color)], triangles: Vec<u32>) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points.iter().map(|(p, _)| [p.x, p.y, 0.0]).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, points.iter().map(|(_, c)| c.to_linear().to_f32_array()).collect::<Vec<_>>())
        .with_inserted_indices(Indices::U32(triangles))
}

#[derive(Resource)]
pub struct Bubble {
    mesh: Handle<Mesh>,
    paint: Handle<ColorMaterial>,
}

#[derive(Component)]
pub struct Particle {
    velocity: Vec2,
    life: f32,
}

#[derive(Component)]
pub struct Dash(i32);
#[derive(Component)]
pub struct DashLabel;

const DASHES: i32 = 64;
const DASH_STEP: f32 = 80.0;

pub fn build(
    mut commands: Commands,
    rules: Res<Rules>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut circles: ResMut<Circles>,
) {
    let (half, depth) = (rules.0.world_x, rules.0.stage.depth);
    let white = materials.add(ColorMaterial::default());
    let mut add = |commands: &mut Commands, mesh: Mesh, z: f32| {
        commands.spawn((Mesh2d(meshes.add(mesh)), MeshMaterial2d(white.clone()), Transform::from_xyz(0.0, 0.0, z)));
    };
    let wide = half + 2500.0;
    // Water: light at the top, dark down deep.
    let rows = [
        (depth, Color::srgb_u8(0x8b, 0xe3, 0xf2)),
        (depth * 0.55, Color::srgb_u8(0x2a, 0x9a, 0xc0)),
        (0.0, Color::srgb_u8(0x14, 0x66, 0x90)),
        (-depth - 900.0, Color::srgb_u8(0x06, 0x22, 0x3e)),
    ];
    let points: Vec<_> = rows.iter().flat_map(|&(y, c)| [(Vec2::new(-wide, y), c), (Vec2::new(wide, y), c)]).collect();
    add(&mut commands, painted(&points, vec![0, 2, 1, 1, 2, 3, 2, 4, 3, 3, 4, 5, 4, 6, 5, 5, 6, 7]), -30.0);
    // Sky above the surface, and the bright line where they meet.
    let band = |y0: f32, y1: f32, low: Color, high: Color| {
        painted(&[(Vec2::new(-wide, y0), low), (Vec2::new(wide, y0), low), (Vec2::new(-wide, y1), high), (Vec2::new(wide, y1), high)], vec![0, 1, 2, 2, 1, 3])
    };
    add(&mut commands, band(depth, depth + 1800.0, Color::srgb_u8(0xd8, 0xf4, 0xff), Color::srgb_u8(0x6f, 0xbd, 0xee)), -29.0);
    let foam = Color::srgba(1.0, 1.0, 1.0, 0.75);
    add(&mut commands, band(depth - 8.0, depth + 6.0, foam, foam), -28.0);
    // Shafts of light from the surface.
    for i in 0..22 {
        let x = -half + 300.0 + i as f32 * 610.0;
        let (lit, gone) = (Color::srgba(1.0, 1.0, 1.0, 0.15), Color::srgba(1.0, 1.0, 1.0, 0.0));
        let ray = [(Vec2::new(x, depth), lit), (Vec2::new(x + 140.0, depth), lit), (Vec2::new(x - 700.0, depth - 2200.0), gone), (Vec2::new(x - 380.0, depth - 2200.0), gone)];
        add(&mut commands, painted(&ray, vec![0, 2, 1, 1, 2, 3]), -27.0);
    }
    // Sand with a gentle roll.
    let floor = move |x: f32| -depth + 40.0 + 26.0 * (x / 420.0).sin() + 16.0 * (x / 190.0 + 1.7).sin();
    let (mut sand, mut triangles) = (Vec::new(), Vec::new());
    let steps = 320u32;
    for i in 0..=steps {
        let x = -wide + 2.0 * wide * i as f32 / steps as f32;
        sand.push((Vec2::new(x, floor(x)), Color::srgb_u8(0x8d, 0x86, 0x6c)));
        sand.push((Vec2::new(x, -depth - 900.0), Color::srgb_u8(0x1c, 0x23, 0x2a)));
        if i < steps {
            let k = i * 2;
            triangles.extend([k, k + 1, k + 2, k + 2, k + 1, k + 3]);
        }
    }
    add(&mut commands, painted(&sand, triangles), -10.0);

    let rocks: Vec<Handle<Image>> = (0..4).map(|i| fish::picture(&mut images, &format!("rocks/rock{i}.png"))).collect();
    let corals: Vec<Handle<Image>> = (0..3).map(|i| fish::picture(&mut images, &format!("rocks/coral{i}.png"))).collect();
    let mut rng = Rng::new(99);
    let mut z = -5.0;
    let mut boulder = |commands: &mut Commands, i: usize, at: Vec2, r: f32| {
        z += 0.001;
        commands.spawn((
            Sprite { image: rocks[i % 4].clone(), custom_size: Some(Vec2::new(244.0, 236.0) * (r / 100.0)), ..default() },
            Transform::from_translation(at.extend(z)),
        ));
    };
    let coral = |commands: &mut Commands, i: usize, at: Vec2, scale: f32| {
        let size = Vec2::new(240.0, 130.0) * scale;
        commands.spawn((
            Sprite { image: corals[i % 3].clone(), custom_size: Some(size), ..default() },
            Transform::from_translation((at + Vec2::new(0.0, size.y / 2.0)).extend(-4.0)),
        ));
    };
    // Rocks hanging in open water, up and down the deep sea (js/scenery.js, floatingRocks).
    let count = rules.0.stage.floating;
    let (low, high) = (-depth - 50.0 + 1900.0, depth - 800.0);
    let spread = half - 400.0;
    for i in 0..count {
        let x = -spread + ((i as f32 + 0.5) / count as f32) * 2.0 * spread + rng.range(-90.0, 90.0);
        let y = low + (i as f32 * 0.618_034).fract() * (high - low) + rng.range(-90.0, 90.0);
        if x.abs() < 750.0 && y > depth - 1500.0 {
            continue; // open water where you start
        }
        let r = rng.range(95.0, 165.0);
        if circles.0.iter().any(|(c, cr)| c.distance(Vec2::new(x, y)) < cr + r + 260.0) {
            continue;
        }
        let n = 1 + (rng.next() * 3.0) as usize;
        let mut parts = vec![(Vec2::new(x, y), r)];
        for k in 1..n {
            let side = if k == 1 { -1.0 } else { 1.0 };
            let at = Vec2::new(x + side * r * rng.range(1.0, 1.25), y + rng.range(-35.0, 25.0));
            parts.push((at, r * rng.range(0.55, 0.75)));
        }
        circles.0.extend(parts.iter().map(|&(c, pr)| (c, pr * 0.9)));
        let keel = [(Vec2::new(x + rng.range(-25.0, 25.0), y - r * 0.95), r * 0.34), (Vec2::new(x + rng.range(-20.0, 20.0), y - r * 0.55), r * 0.62)];
        for (k, &(at, pr)) in keel.iter().chain(parts.iter().skip(1)).chain(parts.iter().take(1)).enumerate() {
            boulder(&mut commands, i as usize + k, at, pr);
        }
        if rng.next() < 0.6 {
            coral(&mut commands, i as usize, Vec2::new(x, y + r * 0.55), r / 150.0);
        }
    }
    // Rocks and coral along the sand.
    let mut x = -half;
    let mut i = 0;
    while x < half {
        if rng.next() < 0.4 {
            let r = rng.range(80.0, 190.0);
            let at = Vec2::new(x, floor(x) + r * 0.35);
            circles.0.push((at, r * 0.9));
            boulder(&mut commands, i, at, r);
        } else {
            coral(&mut commands, i, Vec2::new(x, floor(x) - 14.0), rng.range(0.7, 1.4));
        }
        x += rng.range(170.0, 380.0);
        i += 1;
    }

    for i in 0..DASHES {
        commands.spawn((Sprite::from_color(Color::WHITE, Vec2::new(46.0, 8.0)), Transform::from_xyz(0.0, 0.0, -2.0), Visibility::Hidden, Dash(i)));
    }
    commands.spawn((
        Text2d::new(""),
        TextFont { font_size: FontSize::Px(30.0), ..default() },
        TextColor(Color::WHITE),
        Transform::from_xyz(0.0, 0.0, -2.0),
        Visibility::Hidden,
        DashLabel,
    ));
    commands.insert_resource(Bubble {
        mesh: meshes.add(Circle::new(1.0)),
        paint: materials.add(ColorMaterial::from_color(Color::srgba(1.0, 1.0, 1.0, 0.55))),
    });
}

/// A puff of bubbles.
pub fn burst(commands: &mut Commands, bubble: &Bubble, at: Vec2, n: u32, speed: f32) {
    for i in 0..n {
        let a = i as f32 * 2.399 + at.x;
        let fast = speed * (0.35 + (i as f32 * 0.618).fract());
        commands.spawn((
            Mesh2d(bubble.mesh.clone()),
            MeshMaterial2d(bubble.paint.clone()),
            Transform::from_translation(at.extend(8.0)).with_scale(Vec3::splat(3.0 + (i % 3) as f32 * 2.5)),
            Particle { velocity: Vec2::from_angle(a) * fast, life: 0.45 + (i % 4) as f32 * 0.1 },
        ));
    }
}

/// Words that float up from where something happened.
pub fn popup(commands: &mut Commands, text: String, at: Vec2, height: f32, colour: Color) {
    commands.spawn((
        Text2d::new(text),
        TextFont { font_size: FontSize::Px(48.0), ..default() },
        TextColor(colour),
        TextShadow { offset: Vec2::new(3.0, 3.0), ..default() },
        Transform::from_translation(at.extend(9.0)).with_scale(Vec3::splat(height / 700.0)),
        Particle { velocity: Vec2::new(0.0, height * 0.07), life: 0.9 },
    ));
}

pub fn effects(mut commands: Commands, time: Res<Time>, run: Res<Run>, mut particles: Query<(Entity, &mut Particle, &mut Transform)>) {
    if run.phase == Phase::Paused {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    for (entity, mut p, mut t) in &mut particles {
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        t.translation += (p.velocity * dt).extend(0.0);
        p.velocity = p.velocity * (1.0 - dt * 2.0) + Vec2::new(0.0, 60.0 * dt);
    }
}

// The dashed line where your safe water ends, with a word on it.
pub fn safe_line(
    rules: Res<Rules>,
    run: Res<Run>,
    view: Res<View>,
    mut dashes: Query<(&Dash, &mut Transform, &mut Sprite, &mut Visibility), Without<DashLabel>>,
    label: Single<(&mut Transform, &mut Text2d, &mut TextColor, &mut Visibility), With<DashLabel>>,
) {
    let y = rules.0.y_at(rules.0.safe_depth(run.size));
    let on = run.size < rules.0.stage.sizes;
    let colour = if run.deep { Color::srgba(1.0, 0.35, 0.29, 0.85) } else { Color::srgba(1.0, 0.82, 0.23, 0.75) };
    let first = (view.centre().x / DASH_STEP).floor() as i32 - DASHES / 2;
    for (dash, mut t, mut sprite, mut seen) in &mut dashes {
        t.translation.x = (first + dash.0) as f32 * DASH_STEP;
        t.translation.y = y;
        sprite.color = colour;
        *seen = if on { Visibility::Inherited } else { Visibility::Hidden };
    }
    let (mut t, mut text, mut text_colour, mut seen) = label.into_inner();
    t.translation.x = view.centre().x;
    t.translation.y = y - 30.0;
    let words = if run.deep { format!("TOO DEEP FOR SIZE {}", run.size) } else { format!("deeper water: size {} and up", run.size + 1) };
    if text.0 != words {
        text.0 = words;
    }
    text_colour.0 = colour;
    *seen = if on { Visibility::Inherited } else { Visibility::Hidden };
}
