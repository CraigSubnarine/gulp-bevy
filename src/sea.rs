// The water, the sand and the rocks.
use bevy::{asset::RenderAssetUsages, mesh::Indices, mesh::PrimitiveTopology, prelude::*};

/// Half the width and height of the sea, in world units (a player at size 1 is 70 long).
pub const HALF: Vec2 = Vec2::new(2600.0, 1400.0);

#[derive(Component)]
pub struct Rock {
    pub radius: f32,
}

// A flat shape whose colour is set corner by corner.
fn painted(points: &[(Vec2, Color)], triangles: Vec<u32>) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points.iter().map(|(p, _)| [p.x, p.y, 0.0]).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, points.iter().map(|(_, c)| c.to_linear().to_f32_array()).collect::<Vec<_>>())
        .with_inserted_indices(Indices::U32(triangles))
}

pub fn build(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let white = materials.add(ColorMaterial::default());
    let mut add = |commands: &mut Commands, mesh: Mesh, z: f32| {
        commands.spawn((Mesh2d(meshes.add(mesh)), MeshMaterial2d(white.clone()), Transform::from_xyz(0.0, 0.0, z)));
    };
    let (top, mid, deep) = (Color::srgb_u8(0x8b, 0xe3, 0xf2), Color::srgb_u8(0x1d, 0x86, 0xb0), Color::srgb_u8(0x06, 0x22, 0x3e));
    let wide = HALF.x + 1500.0;
    // Water: light at the top, dark at the bottom.
    let rows = [(HALF.y, top), (200.0, mid), (-HALF.y - 700.0, deep)];
    let points: Vec<_> = rows.iter().flat_map(|&(y, c)| [(Vec2::new(-wide, y), c), (Vec2::new(wide, y), c)]).collect();
    add(&mut commands, painted(&points, vec![0, 2, 1, 1, 2, 3, 2, 4, 3, 3, 4, 5]), -30.0);
    // Sky above the surface, and the bright line where they meet.
    let sky = [
        (Vec2::new(-wide, HALF.y), Color::srgb_u8(0xd8, 0xf4, 0xff)),
        (Vec2::new(wide, HALF.y), Color::srgb_u8(0xd8, 0xf4, 0xff)),
        (Vec2::new(-wide, HALF.y + 900.0), Color::srgb_u8(0x6f, 0xbd, 0xee)),
        (Vec2::new(wide, HALF.y + 900.0), Color::srgb_u8(0x6f, 0xbd, 0xee)),
    ];
    add(&mut commands, painted(&sky, vec![0, 1, 2, 2, 1, 3]), -29.0);
    let foam = Color::srgba(1.0, 1.0, 1.0, 0.75);
    let line = [(-wide, HALF.y - 6.0), (wide, HALF.y - 6.0), (-wide, HALF.y + 4.0), (wide, HALF.y + 4.0)];
    add(&mut commands, painted(&line.map(|(x, y)| (Vec2::new(x, y), foam)), vec![0, 1, 2, 2, 1, 3]), -28.0);
    // Shafts of light.
    for i in 0..9 {
        let x = -HALF.x + 250.0 + i as f32 * 610.0;
        let (lit, gone) = (Color::srgba(1.0, 1.0, 1.0, 0.16), Color::srgba(1.0, 1.0, 1.0, 0.0));
        let ray = [(Vec2::new(x, HALF.y), lit), (Vec2::new(x + 130.0, HALF.y), lit), (Vec2::new(x - 420.0, -200.0), gone), (Vec2::new(x - 140.0, -200.0), gone)];
        add(&mut commands, painted(&ray, vec![0, 2, 1, 1, 2, 3]), -27.0);
    }
    // Sand with a gentle roll.
    let floor = |x: f32| -HALF.y + 40.0 + 26.0 * (x / 420.0).sin() + 16.0 * (x / 190.0 + 1.7).sin();
    let mut sand = Vec::new();
    let mut triangles = Vec::new();
    let steps = 160u32;
    for i in 0..=steps {
        let x = -wide + 2.0 * wide * i as f32 / steps as f32;
        sand.push((Vec2::new(x, floor(x)), Color::srgb_u8(0x8d, 0x86, 0x6c)));
        sand.push((Vec2::new(x, -HALF.y - 700.0), Color::srgb_u8(0x2c, 0x33, 0x3a)));
        if i < steps {
            let k = i * 2;
            triangles.extend([k, k + 1, k + 2, k + 2, k + 1, k + 3]);
        }
    }
    add(&mut commands, painted(&sand, triangles), -10.0);
    // Rocks in open water and on the sand. Each picture is a boulder of radius 100 in a 244 x 236 frame.
    let pictures: Vec<Handle<Image>> = (0..4).map(|i| assets.load(format!("rocks/rock{i}.png"))).collect();
    let rocks = [
        (260.0, -40.0, 135.0), (380.0, -95.0, 85.0), (-700.0, 420.0, 120.0), (-1500.0, -500.0, 160.0),
        (1300.0, 500.0, 110.0), (1900.0, -350.0, 150.0), (-300.0, -1300.0, 190.0), (900.0, -1320.0, 150.0),
    ];
    for (i, (x, y, r)) in rocks.into_iter().enumerate() {
        commands.spawn((
            Sprite { image: pictures[i % 4].clone(), custom_size: Some(Vec2::new(244.0, 236.0) * (r / 100.0)), ..default() },
            Transform::from_xyz(x, y, -5.0 + i as f32 * 0.01),
            Rock { radius: r * 0.92 },
        ));
    }
}
