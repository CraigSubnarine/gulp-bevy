// Fish: the picture, the swimming bend, turning round, and how the player moves.
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    reflect::TypePath,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d},
};
use std::f32::consts::{FRAC_PI_2, PI};

use crate::{controls::Controls, sea};

include!(concat!(env!("OUT_DIR"), "/my_art.rs"));

const BOX: f32 = 1.7; // a picture's width and height in body lengths
const SLICES: u32 = 24;
const TURNS: usize = 6;
// Today's numbers (js/data.js).
const LENGTH: f32 = 70.0;
const SPEED: f32 = 380.0;
const TURN: f32 = 7.0;
const BOOST_SPEED: f32 = 2.3;
const BOOST_TIME: f32 = 0.55;
pub const BOOST_RECHARGE: f32 = 4.0;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FishMaterial {
    #[uniform(0)]
    swim: Vec4,
    #[texture(1)]
    #[sampler(2)]
    picture: Handle<Image>,
}

impl Material2d for FishMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/fish.wgsl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/fish.wgsl".into()
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

#[derive(Component)]
pub struct Swimmer {
    pub velocity: Vec2,
    length: f32,
    face: f32,
    turn_rate: f32, // how fast it comes round, radians a second
    steered: bool,  // faces where it is told to, not where it happens to be drifting
    yaw: f32,
    pitch: f32,
    phase: f32,
    rim: f32,
}

#[derive(Component, Default)]
pub struct Player {
    boost: f32,
    pub charge: f32,
}

/// A fish that just cruises, for testing how many the phone can draw.
#[derive(Component)]
pub struct Other;

/// The pictures of the fish: side on first, then the views while turning (none for your own art).
#[derive(Resource)]
pub struct Art {
    views: Vec<Handle<Image>>,
    strip: Handle<Mesh>,
}

// A square cut into upright slices, so the shader has corners to move.
fn strip() -> Mesh {
    let (mut positions, mut uvs, mut triangles) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..=SLICES {
        let u = i as f32 / SLICES as f32;
        let x = (u - 0.5) * BOX;
        positions.extend([[x, BOX / 2.0, 0.0], [x, -BOX / 2.0, 0.0]]);
        uvs.extend([[u, 0.0], [u, 1.0]]);
        if i < SLICES {
            let k = i * 2;
            triangles.extend([k, k + 1, k + 2, k + 2, k + 1, k + 3]);
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(triangles))
}

pub fn load(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FishMaterial>>,
) {
    let key = "class-shark";
    let own = MY_ART.iter().find(|(name, _)| *name == key).and_then(|(_, bytes)| {
        Image::from_buffer(bytes, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::linear(), RenderAssetUsages::default()).ok()
    });
    let views = match own {
        Some(image) => vec![images.add(image)],
        None => std::iter::once(format!("fish/{key}.png"))
            .chain((1..=TURNS).map(|s| format!("fish/{key}.turn{s}.png")))
            .map(|path| assets.load(path))
            .collect(),
    };
    let art = Art { views, strip: meshes.add(strip()) };
    spawn(&mut commands, &art, &mut materials, Vec2::ZERO, LENGTH, 1.0)
        .insert(Player { charge: 1.0, ..default() })
        .entry::<Swimmer>()
        .and_modify(|mut fish| (fish.turn_rate, fish.steered) = (11.0, true));
    commands.insert_resource(art);
}

pub fn spawn<'a>(
    commands: &'a mut Commands,
    art: &Art,
    materials: &mut Assets<FishMaterial>,
    at: Vec2,
    length: f32,
    rim: f32,
) -> EntityCommands<'a> {
    let material = materials.add(FishMaterial { swim: Vec4::ZERO, picture: art.views[0].clone() });
    commands.spawn((
        Mesh2d(art.strip.clone()),
        MeshMaterial2d(material),
        Transform::from_translation(at.extend(rim + length * 0.001)),
        Swimmer { velocity: Vec2::ZERO, length, face: 1.0, turn_rate: 6.5, steered: false, yaw: 0.0, pitch: 0.0, phase: at.x, rim },
    ))
}

// Keeps a fish out of the rocks and inside the sea. Sliding along a rock keeps the speed that isn't into it.
fn settle(at: &mut Vec2, velocity: &mut Vec2, radius: f32, rocks: &Query<(&sea::Rock, &Transform), Without<Swimmer>>) {
    for (rock, t) in rocks {
        let away = *at - t.translation.truncate();
        let (gap, reach) = (away.length(), rock.radius + radius);
        if gap < reach && gap > 0.001 {
            let out = away / gap;
            *at += out * (reach - gap);
            *velocity -= out * velocity.dot(out).min(0.0);
        }
    }
    let limit = sea::HALF - Vec2::new(40.0, radius * 0.7);
    *at = at.clamp(-limit, limit);
}

pub fn swim_player(
    time: Res<Time>,
    controls: Res<Controls>,
    player: Single<(&mut Swimmer, &mut Player, &mut Transform)>,
    rocks: Query<(&sea::Rock, &Transform), Without<Swimmer>>,
) {
    let dt = time.delta_secs().min(0.05);
    let (mut fish, mut me, mut transform) = player.into_inner();
    let mut at = transform.translation.truncate();
    let mut stick = controls.stick(at);
    let (mut speed, mut turn) = (SPEED, TURN);
    if controls.boost && me.charge >= 1.0 {
        let way = if stick.length() < 0.2 { Vec2::new(fish.face, 0.0) } else { stick.normalize() };
        fish.velocity = way * SPEED * BOOST_SPEED;
        me.boost = BOOST_TIME;
        me.charge = 0.0;
    }
    if me.boost > 0.0 {
        me.boost -= dt;
        speed *= BOOST_SPEED;
        turn *= 2.0;
        stick = if stick.length() < 0.2 { fish.velocity.normalize_or_zero() } else { stick.normalize() };
    } else {
        me.charge = (me.charge + dt / BOOST_RECHARGE).min(1.0);
    }
    // Turn the moment you steer the other way, without waiting for the fish to slow down.
    if stick.x.abs() > 0.1 {
        fish.face = stick.x.signum();
    }
    let goal = stick * speed;
    let v = fish.velocity;
    fish.velocity = v + (goal - v) * (dt * turn).min(1.0);
    at += fish.velocity * dt;
    let radius = fish.length * 0.35;
    settle(&mut at, &mut fish.velocity, radius, &rocks);
    transform.translation = at.extend(transform.translation.z);
}

pub fn swim_others(
    time: Res<Time>,
    mut others: Query<(&mut Swimmer, &mut Transform), With<Other>>,
    rocks: Query<(&sea::Rock, &Transform), Without<Swimmer>>,
) {
    let (dt, t) = (time.delta_secs().min(0.05), time.elapsed_secs());
    for (mut fish, mut transform) in &mut others {
        let mut at = transform.translation.truncate();
        if at.x * fish.face > sea::HALF.x - 300.0 {
            fish.face = -fish.face;
        }
        let goal = Vec2::new(fish.face * (90.0 + fish.length), (t * 0.8 + fish.length).sin() * 40.0);
        let v = fish.velocity;
        fish.velocity = v + (goal - v) * (dt * 2.5).min(1.0);
        at += fish.velocity * dt;
        let radius = fish.length * 0.35;
        settle(&mut at, &mut fish.velocity, radius, &rocks);
        transform.translation = at.extend(transform.translation.z);
    }
}

// Which way the fish faces, how it tips, and where its tail is in the stroke.
pub fn pose(
    time: Res<Time>,
    art: Res<Art>,
    mut materials: ResMut<Assets<FishMaterial>>,
    mut fish: Query<(&mut Swimmer, &mut Transform, &MeshMaterial2d<FishMaterial>)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (mut f, mut transform, material) in &mut fish {
        if !f.steered && f.velocity.x.abs() > 12.0 {
            f.face = f.velocity.x.signum();
        }
        let turn = if f.face > 0.0 { 0.0 } else { PI } - f.yaw;
        f.yaw += turn.signum() * turn.abs().min(dt * f.turn_rate);
        let pitch = f.velocity.y.atan2(f.velocity.x.abs() + 20.0).clamp(-0.6, 0.6);
        f.pitch += (pitch - f.pitch) * (dt * 5.0).min(1.0);
        let speed = f.velocity.length();
        f.phase += dt * (5.0 + speed / 35.0);
        let swing = 0.6 + (speed / 300.0).min(1.0) * 0.4;

        let cos = f.yaw.cos();
        let side = if cos >= 0.0 { 1.0 } else { -1.0 };
        let turned = (cos.abs() / 0.939).min(1.0).acos() / FRAC_PI_2;
        // With turning views, pick one; with a single picture, thin it instead.
        let (view, squash) = if art.views.len() > 1 {
            ((turned * TURNS as f32).round() as usize, 1.0)
        } else {
            (0, (cos.abs() / 0.939).clamp(0.14, 1.0))
        };
        let size = f.length * 1.14;
        transform.scale = Vec3::new(size * side * squash, size, 1.0);
        transform.rotation = Quat::from_rotation_z(f.pitch * side);
        if let Some(mut m) = materials.get_mut(&material.0) {
            m.swim = Vec4::new(0.075 * swing * (1.0 - turned), f.phase, f.rim, 0.0);
            if m.picture != art.views[view] {
                m.picture = art.views[view].clone();
            }
        }
    }
}
