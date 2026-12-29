// Everything drawn over the sea: score, size, food chain, meter, depth gauge, joystick, banners and screens.
use bevy::prelude::*;

use crate::{
    art::Pictures,
    controls::{boost_centre, suck_centre, Controls, BOOST_R, SKILLS_TOP, STICK_R, SUCK_R},
    fish::Art,
    game::{Phase, Rules, Run, View},
    hazards::Hazards,
    moray::{Boss, Mode},
    reef::{self, Shard},
    rules::PICKUPS,
};

#[derive(Component, Clone, Copy, PartialEq)]
pub enum Part {
    Ring,
    Knob,
    Boost,
    Meter,
    DepthSafe,
    DepthYou,
    Danger,
    Cover,
    Banner,
    Suck,
    Skills,
    Health,
    HealthLeft,
    Mark(usize),
}

/// The arrow at the edge of the sea that points the way.
#[derive(Component)]
pub struct Arrow;

#[derive(Component, Clone, Copy)]
pub enum Words {
    Score,
    Size,
    Combo,
    Title,
    Sub,
    CoverTitle,
    CoverText,
    Frames,
    Extras,
    Timer,
    Skills,
}

#[derive(Component)]
pub struct Chain;

const INK: Color = Color::srgba(0.0, 0.1, 0.22, 0.55);

fn words(kind: Words, size: f32, colour: Color) -> impl Bundle {
    (
        Text::new(""),
        TextFont { font_size: FontSize::Px(size), ..default() },
        TextColor(colour),
        TextShadow { offset: Vec2::splat(2.0), ..default() },
        TextLayout::justify(Justify::Center),
        kind,
    )
}

fn boxed(left: Val, top: Val, width: Val, height: Val, fill: Color, round: bool) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left,
            top,
            width,
            height,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: if round { BorderRadius::MAX } else { BorderRadius::ZERO },
            ..default()
        },
        BackgroundColor(fill),
    )
}

pub fn build(mut commands: Commands, pictures: Res<Pictures>) {
    let white = Color::WHITE;
    // Top left: score, size, meter, food chain.
    commands.spawn((
        Node { position_type: PositionType::Absolute, left: px(12), top: px(8), flex_direction: FlexDirection::Column, align_items: AlignItems::FlexStart, row_gap: px(3), ..default() },
        children![
            words(Words::Score, 30.0, white),
            words(Words::Size, 16.0, white),
            (
                Node { width: px(220), height: px(14), border: UiRect::all(px(2)), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), ..default() },
                BackgroundColor(INK),
                BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.7)),
                children![(Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(Color::srgb_u8(0xff, 0x9f, 0x2e)), Part::Meter)],
            ),
            (Node { column_gap: px(8), margin: UiRect::top(px(4)), ..default() }, Chain),
            words(Words::Extras, 14.0, white),
            words(Words::Combo, 20.0, Color::srgb(1.0, 0.88, 0.4)),
        ],
    ));
    // The pause button, top right.
    commands.spawn((
        boxed(Val::Auto, px(10), px(44), px(44), INK, true),
        children![(Text::new("II"), TextFont { font_size: FontSize::Px(20.0), ..default() }, TextColor(white))],
    ))
    .entry::<Node>()
    .and_modify(|mut n| n.right = px(10));
    // Depth gauge down the left side: blue is safe for your size.
    commands.spawn((
        Node { position_type: PositionType::Absolute, left: px(10), top: percent(42), width: px(10), height: percent(34), ..default() },
        BackgroundColor(Color::srgba(0.75, 0.2, 0.16, 0.8)),
        children![
            (boxed(px(0), px(0), percent(100), percent(0), Color::srgb_u8(0x2f, 0x8f, 0xc4), false), Part::DepthSafe),
            (boxed(px(-3), percent(0), px(16), px(16), white, true), Part::DepthYou),
        ],
    ));
    for i in 0..data_shards() {
        commands.spawn((boxed(px(20), percent(42), px(8), px(8), Color::srgb_u8(0xff, 0xd2, 0x3b), true), Visibility::Hidden, Part::Mark(i)));
    }
    // Suck, above boost; the skills button under pause.
    commands.spawn((
        boxed(px(0), px(0), px(SUCK_R * 2.0), px(SUCK_R * 2.0), INK, true),
        Visibility::Hidden,
        Part::Suck,
        children![(Text::new("SUCK"), TextFont { font_size: FontSize::Px(13.0), ..default() }, TextColor(white))],
    ));
    commands
        .spawn((boxed(Val::Auto, px(SKILLS_TOP), px(90), px(36), Color::srgba(0.1, 0.55, 0.35, 0.9), true), Visibility::Hidden, Part::Skills, children![words(Words::Skills, 14.0, white)]))
        .entry::<Node>()
        .and_modify(|mut n| n.right = px(10));
    // Bonus round clock, and the Moray's health.
    commands.spawn((
        Node { position_type: PositionType::Absolute, width: percent(100), top: px(126), justify_content: JustifyContent::Center, ..default() },
        children![words(Words::Timer, 24.0, white)],
    ));
    commands.spawn((
        Node { position_type: PositionType::Absolute, width: percent(100), top: px(126), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(4), ..default() },
        Visibility::Hidden,
        Part::Health,
        children![
            (Text::new("GIANT MORAY"), TextFont { font_size: FontSize::Px(15.0), ..default() }, TextColor(white), TextShadow::default()),
            (
                Node { width: px(200), height: px(12), border: UiRect::all(px(2)), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), ..default() },
                BackgroundColor(INK),
                BorderColor::all(white),
                children![(Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(Color::srgb_u8(0xff, 0x4d, 0x4d)), Part::HealthLeft)],
            ),
        ],
    ));
    commands.spawn((Sprite { image: pictures.get("icons/arrow"), custom_size: Some(Vec2::ONE), color: Color::srgb_u8(0xff, 0xd2, 0x3b), ..default() }, Transform::from_xyz(0.0, 0.0, 9.5), Visibility::Hidden, Arrow));
    commands.spawn((
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), border: UiRect::all(px(12)), ..default() },
        BorderColor::all(Color::srgba(1.0, 0.1, 0.05, 0.7)),
        Visibility::Hidden,
        Part::Danger,
    ));
    // Banners in the middle.
    commands.spawn((
        Node { position_type: PositionType::Absolute, width: percent(100), top: percent(27), padding: UiRect::horizontal(px(16)), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() },
        Part::Banner,
        children![words(Words::Title, 40.0, Color::srgb(1.0, 0.88, 0.4)), words(Words::Sub, 17.0, white)],
    ));
    commands.spawn((boxed(px(0), px(0), px(STICK_R * 2.0), px(STICK_R * 2.0), Color::srgba(1.0, 1.0, 1.0, 0.18), true), Visibility::Hidden, Part::Ring));
    commands.spawn((boxed(px(0), px(0), px(48), px(48), Color::srgba(1.0, 1.0, 1.0, 0.55), true), Visibility::Hidden, Part::Knob));
    commands.spawn((
        boxed(px(0), px(0), px(BOOST_R * 2.0), px(BOOST_R * 2.0), INK, true),
        Part::Boost,
        children![(Text::new("BOOST"), TextFont { font_size: FontSize::Px(18.0), ..default() }, TextColor(white))],
    ));
    commands.spawn((
        Node { position_type: PositionType::Absolute, left: px(10), bottom: px(8), ..default() },
        words(Words::Frames, 12.0, Color::srgba(1.0, 1.0, 1.0, 0.7)),
    ));
    // The screen over the sea when you are eaten or paused.
    commands.spawn((
        Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, row_gap: px(14), padding: UiRect::all(px(20)), ..default() },
        BackgroundColor(Color::srgba(0.0, 0.08, 0.18, 0.72)),
        Visibility::Hidden,
        GlobalZIndex(5),
        Part::Cover,
        children![words(Words::CoverTitle, 46.0, Color::srgb(1.0, 0.88, 0.4)), words(Words::CoverText, 20.0, white)],
    ));
}

fn data_shards() -> usize {
    5
}

// The food chain: what feeds you now, your own size, and what can eat you.
fn chain(commands: &mut Commands, row: Entity, rules: &Rules, art: &Art, size: i32) {
    commands.entity(row).despawn_related::<Children>();
    let some = |from: i32, to: i32, n: usize| {
        let list: Vec<_> = rules.0.fish.iter().filter(|f| f.rank >= from && f.rank <= to).collect();
        list[list.len().saturating_sub(n)..].iter().map(|f| art.views[&f.key][0].clone()).collect::<Vec<_>>()
    };
    let chips = [
        ("eat", Color::srgb_u8(0x2e, 0xc9, 0x8a), some(size - 2, size - 1, 3)),
        ("same", Color::srgb_u8(0x8a, 0xa5, 0xb5), some(size, size, 2)),
        ("run", Color::srgb_u8(0xff, 0x4d, 0x4d), some(size + 1, size + 3, 3)),
    ];
    commands.entity(row).with_children(|row| {
        for (label, colour, pictures) in chips {
            if pictures.is_empty() {
                continue;
            }
            row.spawn((
                Node { height: px(30), align_items: AlignItems::Center, padding: UiRect::horizontal(px(4)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(10)), ..default() },
                BackgroundColor(colour.with_alpha(0.28)),
                BorderColor::all(colour),
            ))
            .with_children(|chip| {
                for picture in pictures {
                    chip.spawn((Node { width: px(34), height: px(34), margin: UiRect::horizontal(px(-3)), ..default() }, ImageNode::new(picture)));
                }
                chip.spawn((Text::new(label), TextFont { font_size: FontSize::Px(11.0), ..default() }, TextColor(Color::WHITE)));
            });
        }
    });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn show(
    mut commands: Commands,
    time: Res<Time>,
    rules: Res<Rules>,
    art: Res<Art>,
    run: Res<Run>,
    controls: Res<Controls>,
    (view, boss, hazards): (Res<View>, Res<Boss>, Option<Res<Hazards>>),
    shards: Query<(&Shard, &Transform), Without<Arrow>>,
    arrow: Single<(&mut Transform, &mut Visibility), (With<Arrow>, Without<crate::game::Me>)>,
    window: Single<&Window>,
    player: Query<&Transform, (With<crate::game::Me>, Without<Arrow>)>,
    row: Single<Entity, With<Chain>>,
    mut parts: Query<(&Part, &mut Node, &mut Visibility, Option<&mut BackgroundColor>), Without<Arrow>>,
    mut texts: Query<(&Words, &mut Text)>,
    (mut shown, mut frames): (Local<(i32, u32)>, Local<(u32, f32, f32, String)>),
) {
    let data = &rules.0;
    let at = player.iter().next().map_or(Vec2::ZERO, |t| t.translation.truncate());
    let y = at.y;
    let playing = run.phase == Phase::Playing;
    let won = run.phase == Phase::Won;
    // Its health shows while you're anywhere near its rock.
    let moray = boss.moray.as_ref().filter(|m| m.mode != Mode::Lurk && playing && at.distance(reef::lair(&rules, &run)) < 2400.0);
    let narrow = window.width() < 500.0;
    let see = |on: bool| if on { Visibility::Inherited } else { Visibility::Hidden };
    let over = run.phase == Phase::Over;
    for (part, mut node, mut seen, fill) in &mut parts {
        let place = |node: &mut Node, at: Vec2, r: f32| (node.left, node.top) = (px(at.x - r), px(at.y - r));
        match part {
            Part::Ring | Part::Knob => {
                let finger = controls.finger.filter(|_| run.phase == Phase::Playing);
                *seen = see(finger.is_some());
                if let Some((_, start, now)) = finger {
                    match part {
                        Part::Ring => place(&mut node, start, STICK_R),
                        _ => place(&mut node, start + (now - start).clamp_length_max(STICK_R), 24.0),
                    }
                }
            }
            Part::Boost => {
                *seen = see(playing);
                place(&mut node, boost_centre(&window), BOOST_R);
                if let Some(mut fill) = fill {
                    fill.0 = if run.charge >= 1.0 { Color::srgba(0.95, 0.55, 0.1, 0.85) } else { Color::srgba(0.0, 0.1, 0.25, 0.3 + 0.3 * run.charge) };
                }
            }
            Part::Meter => node.width = percent(if run.size >= data.stage.sizes { 100.0 } else { run.meter / data.need(run.size) * 100.0 }),
            Part::DepthSafe => node.height = percent(data.safe_depth(run.size) * 100.0),
            Part::DepthYou => {
                node.top = percent(data.depth_at(y) * 100.0);
                node.margin = UiRect::top(px(-8));
            }
            Part::Danger => *seen = see(run.deep && run.phase == Phase::Playing && (time.elapsed_secs() * 2.5) % 1.0 < 0.75),
            Part::Cover => *seen = see(over || won || run.phase == Phase::Paused),
            Part::Banner => *seen = see(run.banner.2 > 0.0 && playing),
            Part::Suck => {
                *seen = see(playing);
                place(&mut node, suck_centre(&window), SUCK_R);
                if let Some(mut fill) = fill {
                    let charge = hazards.as_ref().map_or(0.0, |h| h.suck_charge);
                    fill.0 = if charge >= 1.0 { Color::srgba(0.1, 0.6, 0.75, 0.85) } else { Color::srgba(0.0, 0.1, 0.25, 0.3 + 0.3 * charge) };
                }
            }
            Part::Skills => *seen = see(playing && run.points > 0 && run.bonus.is_none()),
            Part::Health => *seen = see(moray.is_some()),
            Part::HealthLeft => node.width = percent(moray.map_or(0.0, |m| m.hp as f32 / m.max as f32 * 100.0)),
            Part::Mark(i) => {
                let shard = shards.iter().find(|(s, _)| s.0 == *i);
                *seen = see(shard.is_some());
                if let Some((_, t)) = shard {
                    node.top = percent(42.0 + 34.0 * data.depth_at(t.translation.y));
                    node.margin = UiRect::top(px(-4));
                }
            }
        }
    }
    // The way to the Moray's rock while it waits, then to the nearest shard once it's beaten (or with Shard Sense).
    let lurking = boss.moray.as_ref().is_some_and(|m| m.mode == Mode::Lurk);
    let target = if !playing || run.bonus.is_some() {
        None
    } else if lurking {
        Some(reef::lair(&rules, &run))
    } else if run.stats.shard_sense || run.apex_done {
        shards.iter().map(|(_, t)| t.translation.truncate()).min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
    } else {
        None
    };
    let (mut pointer, mut pointing) = arrow.into_inner();
    let half = view.size() / 2.0;
    let off = target.map(|t| t - view.centre()).filter(|d| d.x.abs() > half.x || d.y.abs() > half.y);
    *pointing = see(off.is_some());
    if let Some(d) = off {
        let size = view.size().y * 0.055;
        let k = ((half.x - size) / d.x.abs().max(1.0)).min((half.y * 0.6) / d.y.abs().max(1.0));
        pointer.translation = (view.centre() + d * k).extend(9.5);
        pointer.rotation = Quat::from_rotation_z(d.to_angle());
        pointer.scale = Vec3::splat(size * (1.0 + (time.elapsed_secs() * 6.0).sin() * 0.12));
    }
    let mut extras = vec![];
    if run.shard_count() > 0 || run.apex_done {
        extras.push(format!("shards {}/{}", run.shard_count(), data.shards_per_zone));
    }
    if run.pearls > 0 {
        extras.push(format!("pearls {}", run.pearls));
    }
    if run.shields > 0 {
        extras.push(format!("shields {}", run.shields));
    }
    if run.lives > 0 {
        extras.push(format!("lives {}", run.lives));
    }
    if run.gulps > 0 {
        extras.push(format!("gulps {}", run.gulps));
    }
    let mut extras = extras.join("  ");
    if let Some((kind, left)) = run.power
        && PICKUPS.contains(&kind)
    {
        extras = format!("{extras}  {} {}s", data.pickups.kinds[kind].name, left.ceil());
    }
    let timer = match &run.bonus {
        Some(b) if b.kind == "race" => format!("{:.1}s   ring {}/{}", b.left.max(0.0), b.next, b.gates.len()),
        Some(b) => format!("{:.0}s   {} gulped", b.left.max(0.0).ceil(), b.eaten),
        None => String::new(),
    };
    let combo = if run.combo_time > 0.0 && run.combo > 1 { format!("x{}", run.combo.min(run.stats.combo_max)) } else { String::new() };
    // Frames a second, averaged over half a second.
    frames.0 += 1;
    frames.1 += time.delta_secs();
    frames.2 = frames.2.max(time.delta_secs());
    if frames.1 >= 0.5 {
        frames.3 = format!("{:.0} frames a second (slowest {:.0} ms)", frames.0 as f32 / frames.1, frames.2 * 1000.0);
        (frames.0, frames.1, frames.2) = (0, 0.0, 0.0);
    }
    for (kind, mut text) in &mut texts {
        let new = match kind {
            Words::Score => run.score.to_string(),
            Words::Size => format!("{}size {}/{}", if narrow { "" } else { "Sunny Reef - " }, run.size, data.stage.sizes),
            Words::Combo => combo.clone(),
            Words::Title => run.banner.0.clone(),
            Words::Sub => run.banner.1.clone(),
            Words::CoverTitle => if over { "GULPED!".into() } else if won { "REEF FINISHED!".into() } else { "PAUSED".into() },
            Words::CoverText => if over {
                format!("{}\nSize {} of {}  -  {} points\n\nTap or press Space to play again", run.eaten_by, run.size, data.stage.sizes, run.score)
            } else if won {
                format!("All {} shards: the portal is open.\nThe Kelp Forest comes next.\n\n{} points\n\nTap or press Space to play again", data.shards_per_zone, run.score)
            } else {
                "Tap or press P to carry on\n\nDrag to swim, or use the mouse, arrows or WASD.\nBOOST or Space: a burst of speed\nSUCK or E: pull your dinner in".into()
            },
            Words::Frames => frames.3.clone(),
            Words::Extras => extras.clone(),
            Words::Timer => timer.clone(),
            Words::Skills => format!("SKILLS ({})", run.points),
        };
        if text.0 != new {
            text.0 = new;
        }
    }
    if *shown != (run.size, 1) {
        *shown = (run.size, 1);
        chain(&mut commands, *row, &rules, &art, run.size);
    }
}
