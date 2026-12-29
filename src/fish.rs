// Fish pictures: loading them, bending them to swim, turning them round.
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    platform::collections::HashMap,
    prelude::*,
    reflect::TypePath,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d},
};
use std::f32::consts::{FRAC_PI_2, PI};

use crate::{
    art::Pictures,
    game::{Phase, Rules, Run},
};

/// A picture's width and height in body lengths.
pub const BOX: f32 = 1.7;
const SLICES: u32 = 20;
const TURNS: usize = 6;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FishMaterial {
    #[uniform(0)]
    look: Look,
    #[texture(1)]
    #[sampler(2)]
    picture: Handle<Image>,
}

#[derive(bevy::render::render_resource::ShaderType, Debug, Clone, Copy, Default)]
struct Look {
    swim: Vec4, // tail swing, where in the stroke, rim width, tint
    rim: Vec4,  // rim colour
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
    /// Drawn length in world units.
    pub length: f32,
    pub face: f32,
    /// How fast it comes round, radians a second.
    pub turn_rate: f32,
    /// Faces where it is told to, not where it happens to be drifting.
    pub steered: bool,
    /// Rolled on its side (knocked out).
    pub limp: bool,
    /// Rim width in body lengths (0: none) and colour.
    pub rim: (f32, LinearRgba),
    /// 0 plain, 1 golden, 2 a dizzy fish.
    pub tint: f32,
    wag: f32,
    yaw: f32,
    pitch: f32,
    phase: f32,
}

#[derive(Resource)]
pub struct Art {
    /// For each fish: side on first, then the views while turning (none for your own art).
    pub views: HashMap<String, Vec<Handle<Image>>>,
    pub spikes: HashMap<String, Handle<Image>>,
    strip: Handle<Mesh>,
}

/// A rectangle cut into upright slices, so the shader has corners to move.
pub fn strip(width: f32, height: f32) -> Mesh {
    let (mut positions, mut uvs, mut triangles) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..=SLICES {
        let u = i as f32 / SLICES as f32;
        let x = (u - 0.5) * width;
        positions.extend([[x, height / 2.0, 0.0], [x, -height / 2.0, 0.0]]);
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

impl FishMaterial {
    pub fn new(picture: Handle<Image>) -> Self {
        FishMaterial { look: Look::default(), picture }
    }
    /// The body wave of a long serpent: biggest in the middle, head and tail tip steadier.
    pub fn slither(&mut self, picture: Handle<Image>, amount: f32, phase: f32, flash: f32) {
        self.look = Look { swim: Vec4::new(amount, phase, 0.0, 3.0), rim: Vec4::new(1.0, 0.0, 0.0, flash) };
        self.picture = picture;
    }
}

pub fn load(mut commands: Commands, rules: Res<Rules>, pictures: Res<Pictures>, mut meshes: ResMut<Assets<Mesh>>) {
    let mut views = HashMap::default();
    let mut spikes = HashMap::default();
    let fish = rules.0.fish.iter().chain([&rules.0.grow_fish]).map(|f| f.key.clone());
    let keys = fish.chain(rules.0.classes.iter().map(|c| format!("class-{}", c.key)));
    for key in keys {
        let mut list = vec![pictures.get(&format!("fish/{key}"))];
        if !pictures.own(&key) {
            list.extend((1..=TURNS).map(|s| pictures.get(&format!("fish/{key}.turn{s}"))));
        }
        views.insert(key, list);
    }
    for f in rules.0.fish.iter().chain([&rules.0.grow_fish]) {
        spikes.entry(f.shape.clone()).or_insert_with(|| pictures.get(&format!("spikes/{}", f.shape)));
    }
    commands.insert_resource(Art { views, spikes, strip: meshes.add(strip(BOX, BOX)) });
}

/// A new fish picture, facing `face`, ready to be given its part in the game.
pub fn spawn<'a>(
    commands: &'a mut Commands,
    art: &Art,
    materials: &mut Assets<FishMaterial>,
    key: &str,
    at: Vec3,
    length: f32,
    face: f32,
) -> EntityCommands<'a> {
    let material = materials.add(FishMaterial::new(art.views[key][0].clone()));
    let yaw = if face > 0.0 { 0.0 } else { PI };
    commands.spawn((
        Mesh2d(art.strip.clone()),
        MeshMaterial2d(material),
        Transform::from_translation(at).with_scale(Vec3::new(length * face, length, 1.0)),
        Swimmer { velocity: Vec2::ZERO, length, face, turn_rate: 6.5, steered: false, rim: (0.0, LinearRgba::WHITE), tint: 0.0, limp: false, wag: 1.0, yaw, pitch: 0.0, phase: at.x },
        Fins(key.to_string()),
        Visibility::default(),
    ))
}

#[derive(Component)]
pub struct Fins(pub String);

// Which way each fish faces, how it tips, and where its tail is in the stroke.
pub fn pose(
    time: Res<Time>,
    run: Res<Run>,
    art: Res<Art>,
    mut materials: ResMut<Assets<FishMaterial>>,
    mut fish: Query<(&mut Swimmer, &Fins, &mut Transform, &MeshMaterial2d<FishMaterial>)>,
) {
    if matches!(run.phase, Phase::Paused | Phase::Tree | Phase::Pick) {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    for (mut f, fins, mut transform, material) in &mut fish {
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
        f.wag = swing;

        let views = &art.views[&fins.0];
        let cos = f.yaw.cos();
        let side = if cos >= 0.0 { 1.0 } else { -1.0 };
        let turned = (cos.abs() / 0.939).min(1.0).acos() / FRAC_PI_2;
        // With turning views, pick one; with a single picture, thin it instead.
        let (view, squash) = if views.len() > 1 {
            ((turned * TURNS as f32).round() as usize, 1.0)
        } else {
            (0, (cos.abs() / 0.939).clamp(0.14, 1.0))
        };
        let size = f.length * 1.14;
        transform.scale = Vec3::new(size * side * squash, size, 1.0);
        transform.rotation = Quat::from_rotation_z(f.pitch * side);
        if f.limp {
            transform.scale.y *= -0.55;
        }
        if let Some(mut m) = materials.get_mut(&material.0) {
            let rim = f.rim.1;
            m.look = Look {
                swim: Vec4::new(0.075 * f.wag * (1.0 - turned), f.phase, f.rim.0 / BOX, f.tint),
                rim: Vec4::new(rim.red, rim.green, rim.blue, rim.alpha),
            };
            if m.picture != views[view] {
                m.picture = views[view].clone();
            }
        }
    }
}
