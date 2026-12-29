// Only in a look-around build (cargo feature "peek"), never in the game people play: number keys jump about.
use bevy::prelude::*;

use crate::game::{Me, Rules, Run};
use crate::reef::{self, Shard};

pub fn keys(rules: Res<Rules>, keys: Res<ButtonInput<KeyCode>>, mut run: ResMut<Run>, mut me: Query<&mut Transform, With<Me>>, shards: Query<&Transform, (With<Shard>, Without<Me>)>) {
    run.safe = 40.0;
    let Ok(mut me) = me.single_mut() else { return };
    let depth = rules.0.stage.depth;
    if keys.just_pressed(KeyCode::Digit1) {
        run.belly = 1000.0;
    }
    if keys.just_pressed(KeyCode::Digit7) {
        (run.size, run.tree_wait, run.bonus_next) = (11, 0.0, None);
    }
    if keys.just_pressed(KeyCode::Digit8) {
        (run.size, run.bonus_next) = (5, Some("feast"));
    }
    if keys.just_pressed(KeyCode::Digit9) {
        (run.size, run.bonus_next) = (9, Some("race"));
    }
    if keys.just_pressed(KeyCode::Digit0) && let Some(b) = &mut run.bonus {
        b.left = 0.0;
    }
    let to = if keys.just_pressed(KeyCode::Digit2) {
        shards.iter().next().map(|t| t.translation.truncate() - Vec2::new(150.0, 0.0))
    } else if keys.just_pressed(KeyCode::Digit3) {
        Some(reef::lair(&rules, &run) + Vec2::new(850.0, 200.0))
    } else if keys.just_pressed(KeyCode::Digit4) {
        Some(Vec2::new(run.wreck_x, -depth + 700.0))
    } else if keys.just_pressed(KeyCode::Digit5) {
        Some(Vec2::new(1200.0, -depth + 250.0))
    } else if keys.just_pressed(KeyCode::Digit6) {
        Some(Vec2::new(400.0, depth - 150.0))
    } else {
        None
    };
    if let Some(to) = to {
        me.translation = to.extend(me.translation.z);
    }
}
