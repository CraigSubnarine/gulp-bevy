// Gulp! trial run: one swimming fish, the joystick and some rocks, to measure download size and frame rate.
mod controls;
mod fish;
mod sea;

use bevy::{asset::AssetMetaCheck, camera::ScalingMode, prelude::*, sprite_render::Material2dPlugin, winit::WinitSettings};

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Gulp!".into(),
                        canvas: Some("#game".into()),
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: true,
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin { meta_check: AssetMetaCheck::Never, ..default() }),
        )
        .add_plugins(Material2dPlugin::<fish::FishMaterial>::default())
        // Draw every frame even before the page has the keyboard's attention.
        .insert_resource(WinitSettings::continuous())
        .init_resource::<controls::Controls>()
        .add_systems(Startup, (setup_camera, sea::build, fish::load, controls::build))
        .add_systems(
            Update,
            (controls::read, fish::swim_player, fish::swim_others, fish::pose, follow, controls::show).chain(),
        )
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

// The camera follows the fish, a little ahead of where it is going, and stays inside the sea.
fn follow(
    time: Res<Time>,
    window: Single<&Window>,
    player: Single<(&fish::Swimmer, &Transform), With<fish::Player>>,
    camera: Single<(&mut Transform, &mut Projection), (With<Camera2d>, Without<fish::Player>)>,
) {
    let (swimmer, at) = player.into_inner();
    let (mut eye, mut projection) = camera.into_inner();
    let aspect = window.width() / window.height().max(1.0);
    // At least 1000 units tall, and on an upright phone at least 620 wide.
    let height = 1000.0_f32.max(620.0 / aspect);
    if let Projection::Orthographic(o) = &mut *projection {
        o.scaling_mode = ScalingMode::FixedVertical { viewport_height: height };
    }
    let half = Vec2::new(height * aspect, height) / 2.0;
    let edge = (sea::HALF + Vec2::new(0.0, 250.0) - half).max(Vec2::ZERO);
    let goal = (at.translation.truncate() + swimmer.velocity * 0.25).clamp(-edge, edge);
    let next = eye.translation.truncate().lerp(goal, (time.delta_secs() * 4.0).min(1.0));
    eye.translation = next.extend(eye.translation.z);
}
