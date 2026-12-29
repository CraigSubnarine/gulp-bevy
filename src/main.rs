// Gulp! on Bevy: the Sunny Reef, from size 1 to the Giant Moray.
mod art;
mod bonus;
mod controls;
mod fish;
mod game;
mod hazards;
mod hud;
mod moray;
#[cfg(feature = "peek")]
mod peek;
mod progress;
mod reef;
mod rules;
mod scenery;
mod screens;
mod sea;
#[cfg(test)]
mod bot;

use bevy::{asset::AssetMetaCheck, ecs::schedule::ScheduleConfigs, ecs::system::ScheduleSystem, prelude::*, sprite_render::Material2dPlugin, winit::WinitSettings};

/// Everything that has to be in place before the first frame.
pub fn set_up(app: &mut App) {
    let data = rules::Data::load();
    app.insert_resource(game::Run::new(&data, "shark"))
        .insert_resource(game::Rules(data))
        .insert_resource(progress::load())
        .init_resource::<controls::Controls>()
        .init_resource::<game::View>()
        .init_resource::<sea::Circles>()
        .init_resource::<moray::Boss>()
        .add_systems(Startup, (game::setup_camera, art::load, hazards::lights, fish::load, sea::build, scenery::build, hud::build).chain());
}

/// One frame of the game, in order.
pub fn frame() -> ScheduleConfigs<ScheduleSystem> {
    (
        game::menu,
        screens::show,
        // A new sea, when one is due: cleared, laid out, then filled.
        (game::begin, sea::rocks, reef::build, hazards::build, game::populate).chain(),
        (game::swim_player, game::swim_prey, hazards::mines_and_currents, hazards::falling_rocks, hazards::above, hazards::treats).chain(),
        (game::collide, reef::shards_and_oysters, reef::pickups, moray::swim, game::resolve_hurts, bonus::play, game::digest).chain(),
        (game::tend, fish::pose, game::follow, scenery::parallax, hazards::dark, sea::effects, sea::safe_line, hud::show, progress::save).chain(),
    )
        .chain()
        .into_configs()
}

fn main() {
    let mut app = App::new();
    app.add_plugins(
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
    .insert_resource(WinitSettings::continuous());
    set_up(&mut app);
    app.add_systems(Update, (controls::read, frame()).chain());
    #[cfg(feature = "peek")]
    app.add_systems(Update, peek::keys);
    app.run();
}
