// Gulp! on Bevy: the Sunny Reef, from size 1 to size 12.
mod controls;
mod fish;
mod game;
mod hud;
mod rules;
mod sea;
#[cfg(test)]
mod bot;

use bevy::{asset::AssetMetaCheck, prelude::*, sprite_render::Material2dPlugin, winit::WinitSettings};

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
        .insert_resource(game::Rules(rules::Data::load()))
        .init_resource::<controls::Controls>()
        .init_resource::<game::Run>()
        .init_resource::<game::View>()
        .init_resource::<sea::Circles>()
        .add_systems(Startup, (game::setup_camera, fish::load, sea::build, hud::build))
        .add_systems(
            Update,
            (
                controls::read,
                game::menu,
                game::restart,
                game::swim_player,
                game::swim_prey,
                game::collide,
                game::tend,
                fish::pose,
                game::follow,
                sea::effects,
                sea::safe_line,
                hud::show,
            )
                .chain(),
        )
        .run();
}
