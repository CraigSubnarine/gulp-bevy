// The floating joystick, the BOOST button, mouse and keys.
use bevy::prelude::*;

use crate::game::{Phase, Run};

pub const STICK_R: f32 = 56.0;
pub const BOOST_R: f32 = 44.0;
pub const SUCK_R: f32 = 32.0;

/// The skills button: under the pause button.
pub const SKILLS_TOP: f32 = 62.0;
fn on_skills(window: &Window, at: Vec2) -> bool {
    at.x > window.width() - 100.0 && at.y > SKILLS_TOP && at.y < SKILLS_TOP + 36.0
}

#[derive(Resource, Default)]
pub struct Controls {
    /// id, where it landed, where it is (screen pixels, y down)
    pub finger: Option<(u64, Vec2, Vec2)>,
    keys: Vec2,
    mouse: Option<Vec2>, // where the pointer is, in the sea
    pub boost: bool,
    pub suck: bool,
    /// The key that opens the skill tree.
    pub skills: bool,
    pub pause: bool,
    /// A tap or click anywhere, or Enter.
    pub tap: bool,
}

impl Controls {
    #[cfg(test)]
    pub fn set_keys(&mut self, way: Vec2) {
        self.keys = way;
    }

    /// Which way to swim (length up to 1), for a fish at `from`.
    pub fn stick(&self, from: Vec2) -> Vec2 {
        if self.keys != Vec2::ZERO {
            return self.keys.normalize();
        }
        if let Some((_, start, now)) = self.finger {
            let drag = now - start;
            return if drag.length() < 6.0 { Vec2::ZERO } else { Vec2::new(drag.x, -drag.y).clamp_length_max(STICK_R) / STICK_R };
        }
        match self.mouse {
            Some(at) if at.distance(from) > 10.0 => ((at - from) / 112.0).clamp_length_max(1.0),
            _ => Vec2::ZERO,
        }
    }
}

pub fn boost_centre(window: &Window) -> Vec2 {
    Vec2::new(window.width() - 18.0 - BOOST_R, window.height() - 34.0 - BOOST_R)
}
pub fn suck_centre(window: &Window) -> Vec2 {
    boost_centre(window) - Vec2::new(0.0, BOOST_R + SUCK_R + 16.0)
}
fn on_pause(window: &Window, at: Vec2) -> bool {
    at.x > window.width() - 64.0 && at.y < 64.0
}

#[allow(clippy::too_many_arguments)]
pub fn read(
    mut controls: ResMut<Controls>,
    run: Res<Run>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mut moved: MessageReader<CursorMoved>,
) {
    let c = &mut *controls;
    (c.boost, c.suck, c.skills, c.pause, c.tap) = (false, false, false, false, false);
    let held = |a, b| keys.pressed(a) || keys.pressed(b);
    let axis = |plus: bool, minus: bool| plus as i8 as f32 - minus as i8 as f32;
    c.keys = Vec2::new(
        axis(held(KeyCode::ArrowRight, KeyCode::KeyD), held(KeyCode::ArrowLeft, KeyCode::KeyA)),
        axis(held(KeyCode::ArrowUp, KeyCode::KeyW), held(KeyCode::ArrowDown, KeyCode::KeyS)),
    );
    c.boost |= keys.just_pressed(KeyCode::Space);
    c.suck |= keys.just_pressed(KeyCode::KeyE) || keys.just_pressed(KeyCode::ShiftLeft);
    c.skills |= keys.just_pressed(KeyCode::KeyK);
    c.pause |= keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyP);
    c.tap |= keys.just_pressed(KeyCode::Enter);
    let playing = run.phase == Phase::Playing;

    for touch in touches.iter_just_pressed() {
        let at = touch.position();
        c.mouse = None;
        if on_pause(&window, at) {
            c.pause = true;
        } else if playing && at.distance(boost_centre(&window)) < BOOST_R + 14.0 {
            c.boost = true;
        } else if playing && at.distance(suck_centre(&window)) < SUCK_R + 10.0 {
            c.suck = true;
        } else if playing && on_skills(&window, at) {
            c.skills = true;
        } else {
            c.tap = true;
            if c.finger.is_none() {
                c.finger = Some((touch.id(), at, at));
            }
        }
    }
    if let Some((id, start, _)) = c.finger {
        c.finger = touches.get_pressed(id).map(|t| (id, start, t.position()));
    }

    c.suck |= playing && buttons.just_pressed(MouseButton::Right);

    let pointer = window.cursor_position();
    let (camera, eye) = *camera;
    if moved.read().count() > 0 || c.mouse.is_some() {
        c.mouse = pointer.and_then(|p| camera.viewport_to_world_2d(eye, p).ok());
    }
    if buttons.just_pressed(MouseButton::Left)
        && let Some(p) = pointer
    {
        if on_pause(&window, p) {
            c.pause = true;
        } else if playing && p.distance(suck_centre(&window)) < SUCK_R + 6.0 {
            c.suck = true;
        } else if playing && on_skills(&window, p) {
            c.skills = true;
        } else {
            c.tap = true;
            c.boost |= playing;
        }
    }
}
