// The floating joystick, the BOOST button, mouse and keys, and the frame-rate readout.
use bevy::prelude::*;

use crate::fish::{self, FishMaterial};

const STICK_R: f32 = 56.0;
const BOOST_R: f32 = 44.0;

#[derive(Resource, Default)]
pub struct Controls {
    finger: Option<(u64, Vec2, Vec2)>, // id, where it landed, where it is (screen pixels, y down)
    keys: Vec2,
    mouse: Option<Vec2>, // where the pointer is, in the sea
    pub boost: bool,
    more: bool,
}

impl Controls {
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

fn boost_centre(window: &Window) -> Vec2 {
    Vec2::new(window.width() - 18.0 - BOOST_R, window.height() - 34.0 - BOOST_R)
}
fn more_area(at: Vec2) -> bool {
    at.x < 130.0 && at.y > 70.0 && at.y < 118.0
}

pub fn read(
    mut controls: ResMut<Controls>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mut moved: MessageReader<CursorMoved>,
) {
    let c = &mut *controls;
    (c.boost, c.more) = (false, false);
    let held = |a, b| keys.pressed(a) || keys.pressed(b);
    let axis = |plus: bool, minus: bool| plus as i8 as f32 - minus as i8 as f32;
    c.keys = Vec2::new(
        axis(held(KeyCode::ArrowRight, KeyCode::KeyD), held(KeyCode::ArrowLeft, KeyCode::KeyA)),
        axis(held(KeyCode::ArrowUp, KeyCode::KeyW), held(KeyCode::ArrowDown, KeyCode::KeyS)),
    );
    c.boost |= keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::ShiftLeft);

    for touch in touches.iter_just_pressed() {
        let at = touch.position();
        c.mouse = None;
        if at.distance(boost_centre(&window)) < BOOST_R + 14.0 {
            c.boost = true;
        } else if more_area(at) {
            c.more = true;
        } else if c.finger.is_none() {
            c.finger = Some((touch.id(), at, at));
        }
    }
    if let Some((id, start, _)) = c.finger {
        c.finger = touches.get_pressed(id).map(|t| (id, start, t.position()));
    }

    let pointer = window.cursor_position();
    let (camera, eye) = *camera;
    if moved.read().count() > 0 || c.mouse.is_some() {
        c.mouse = pointer.and_then(|p| camera.viewport_to_world_2d(eye, p).ok());
    }
    if buttons.just_pressed(MouseButton::Left) && let Some(p) = pointer {
        if more_area(p) {
            c.more = true;
        } else {
            c.boost = true;
        }
    }
}

#[derive(Component)]
pub struct Ring;
#[derive(Component)]
pub struct Knob;
#[derive(Component)]
pub struct BoostButton;
#[derive(Component)]
pub struct Readout;

fn circle(radius: f32, fill: Color) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            width: px(radius * 2.0),
            height: px(radius * 2.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(fill),
    )
}

pub fn build(mut commands: Commands) {
    let text = |size| (TextFont { font_size: FontSize::Px(size), ..default() }, TextColor(Color::WHITE));
    commands.spawn((circle(STICK_R, Color::srgba(1.0, 1.0, 1.0, 0.18)), Visibility::Hidden, Ring));
    commands.spawn((circle(24.0, Color::srgba(1.0, 1.0, 1.0, 0.55)), Visibility::Hidden, Knob));
    commands.spawn((circle(BOOST_R, Color::srgba(0.0, 0.1, 0.25, 0.55)), BoostButton, children![(Text::new("BOOST"), text(18.0))]));
    commands.spawn((
        Node { position_type: PositionType::Absolute, left: px(12), top: px(12), ..default() },
        Text::new(""),
        text(18.0),
        TextShadow::default(),
        Readout,
    ));
    commands.spawn((
        Node { position_type: PositionType::Absolute, left: px(12), top: px(70), width: px(110), height: px(44), align_items: AlignItems::Center, justify_content: JustifyContent::Center, border_radius: BorderRadius::all(px(12)), ..default() },
        BackgroundColor(Color::srgba(0.0, 0.1, 0.25, 0.55)),
        children![(Text::new("+10 fish"), text(18.0))],
    ));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn show(
    mut commands: Commands,
    controls: Res<Controls>,
    time: Res<Time>,
    window: Single<&Window>,
    art: Res<fish::Art>,
    mut materials: ResMut<Assets<FishMaterial>>,
    mut ring: Single<(&mut Node, &mut Visibility), (With<Ring>, Without<Knob>, Without<BoostButton>)>,
    mut knob: Single<(&mut Node, &mut Visibility), (With<Knob>, Without<Ring>, Without<BoostButton>)>,
    mut boost: Single<(&mut Node, &mut BackgroundColor), (With<BoostButton>, Without<Ring>, Without<Knob>)>,
    mut readout: Single<&mut Text, With<Readout>>,
    player: Single<&fish::Player>,
    others: Query<(), With<fish::Other>>,
    mut frames: Local<(u32, f32, f32)>,
) {
    let place = |node: &mut Node, at: Vec2, r: f32| (node.left, node.top) = (px(at.x - r), px(at.y - r));
    match controls.finger {
        Some((_, start, now)) => {
            place(&mut ring.0, start, STICK_R);
            place(&mut knob.0, start + (now - start).clamp_length_max(STICK_R), 24.0);
            (*ring.1, *knob.1) = (Visibility::Visible, Visibility::Visible);
        }
        None => (*ring.1, *knob.1) = (Visibility::Hidden, Visibility::Hidden),
    }
    place(&mut boost.0, boost_centre(&window), BOOST_R);
    boost.1.0 = if player.charge >= 1.0 { Color::srgba(0.95, 0.55, 0.1, 0.85) } else { Color::srgba(0.0, 0.1, 0.25, 0.3 + 0.3 * player.charge) };

    if controls.more {
        let start = others.iter().count();
        for i in start..start + 10 {
            let spread = |k: f32| (i as f32 * k).fract() * 2.0 - 1.0;
            let at = Vec2::new(spread(0.618) * 900.0, spread(0.414) * 600.0);
            fish::spawn(&mut commands, &art, &mut materials, at, 40.0 + (i % 5) as f32 * 18.0, 0.0).insert(fish::Other);
        }
    }
    // Frames per second, averaged over half a second, and the slowest frame in it.
    frames.0 += 1;
    frames.1 += time.delta_secs();
    frames.2 = frames.2.max(time.delta_secs());
    if frames.1 >= 0.5 {
        readout.0 = format!(
            "{:.0} frames a second (slowest {:.0} ms)\n{} fish",
            frames.0 as f32 / frames.1,
            frames.2 * 1000.0,
            others.iter().count() + 1
        );
        *frames = (0, 0.0, 0.0);
    }
}
