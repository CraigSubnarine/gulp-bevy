// The screens you tap through: choosing your starter, and the skill tree.
use bevy::prelude::*;

use crate::{
    art::Pictures,
    controls::Controls,
    fish::Art,
    game::{unlocked, Phase, Progress, Rules, Run},
    rules::Data,
};

#[derive(Component)]
pub struct Screen;

#[derive(Component, Clone)]
pub enum Choice {
    Start(String),
    Skill(String),
    Learn(String),
    Close,
}

const GOLD: Color = Color::srgb(1.0, 0.88, 0.4);
const DIM: Color = Color::srgba(1.0, 1.0, 1.0, 0.55);
const PANEL: Color = Color::srgba(0.0, 0.1, 0.22, 0.75);

fn text(words: impl Into<String>, size: f32, colour: Color) -> impl Bundle {
    (Text::new(words), TextFont { font_size: FontSize::Px(size), ..default() }, TextColor(colour), TextLayout::justify(Justify::Center))
}

fn column(gap: f32) -> Node {
    Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(gap), ..default() }
}

fn button(parent: &mut ChildSpawnerCommands, choice: Choice, label: &str) {
    parent
        .spawn((
            Button,
            choice,
            Node { padding: UiRect::axes(px(22), px(10)), border: UiRect::all(px(2)), border_radius: BorderRadius::MAX, ..default() },
            BackgroundColor(Color::srgba(0.95, 0.55, 0.1, 0.9)),
            BorderColor::all(Color::WHITE),
        ))
        .with_children(|b| {
            b.spawn(text(label, 18.0, Color::WHITE));
        });
}

fn overlay(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), justify_content: JustifyContent::Center, padding: UiRect::all(px(8)), overflow: Overflow::scroll_y(), ..column(8.0) },
            BackgroundColor(Color::srgba(0.0, 0.08, 0.18, 0.86)),
            GlobalZIndex(6),
            Screen,
        ))
        .id()
}

fn picker(commands: &mut Commands, data: &Data, art: &Art, progress: &Progress) {
    let root = overlay(commands);
    commands.entity(root).with_children(|root| {
        root.spawn(text("CHOOSE YOUR FISH", 26.0, GOLD));
        for class in &data.classes {
            let open = unlocked(class, progress);
            let key = format!("class-{}", class.key);
            let mut card = root.spawn((
                Node { width: percent(100), max_width: px(380), align_items: AlignItems::Center, column_gap: px(10), padding: UiRect::all(px(8)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(12)), ..default() },
                BackgroundColor(PANEL),
                BorderColor::all(if open { Color::WHITE } else { DIM.with_alpha(0.25) }),
            ));
            if open {
                card.insert((Button, Choice::Start(class.key.clone())));
            }
            card.with_children(|card| {
                card.spawn((
                    Node { width: px(84), height: px(84), ..default() },
                    ImageNode::new(art.views[&key][0].clone()).with_color(if open { Color::WHITE } else { Color::srgba(0.0, 0.0, 0.0, 0.6) }),
                ));
                card.spawn(Node { flex_shrink: 1.0, flex_direction: FlexDirection::Column, row_gap: px(2), ..default() }).with_children(|words| {
                    words.spawn(text(class.name.clone(), 20.0, if open { Color::WHITE } else { DIM }));
                    let about = match &class.unlock {
                        Some(u) if !open => format!("Locked: {}", u.text),
                        _ => class.desc.clone(),
                    };
                    words.spawn((Text::new(about), TextFont { font_size: FontSize::Px(13.0), ..default() }, TextColor(DIM)));
                });
            });
        }
    });
}

fn hex(colour: &str) -> Color {
    Srgba::hex(colour).map_or(Color::WHITE, Color::from)
}

fn tree(commands: &mut Commands, data: &Data, pictures: &Pictures, run: &Run, picked: &str) {
    let root = overlay(commands);
    commands.entity(root).with_children(|root| {
        root.spawn(text(format!("SKILLS - {} point{}", run.points, if run.points == 1 { "" } else { "s" }), 24.0, GOLD));
        root.spawn(Node { column_gap: px(6), ..default() }).with_children(|branches| {
            for branch in &data.skills {
                let colour = hex(&branch.color);
                branches.spawn((Node { padding: UiRect::all(px(4)), border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(10)), ..column(4.0) }, BackgroundColor(PANEL), BorderColor::all(colour.with_alpha(0.6)))).with_children(|b| {
                    b.spawn(text(branch.name.clone(), 16.0, colour));
                    for row in 0..data.row_cost.len() {
                        b.spawn(Node { column_gap: px(2), ..default() }).with_children(|line| {
                            for col in -1..=1 {
                                let cell = Node { width: px(36), height: px(36), align_items: AlignItems::Center, justify_content: JustifyContent::Center, border: UiRect::all(px(2)), border_radius: BorderRadius::MAX, ..default() };
                                let Some(node) = branch.nodes.iter().find(|n| n.row == row && n.col == col) else {
                                    line.spawn(Node { width: px(36), height: px(36), ..default() });
                                    continue;
                                };
                                let owned = run.owned.contains(&node.id);
                                let can = data.can_buy(&run.owned, &node.id, run.points);
                                let edge = if picked == node.id { Color::WHITE } else if owned || can { colour } else { DIM.with_alpha(0.2) };
                                let tint = if owned { Color::srgb(0.02, 0.08, 0.15) } else if can { Color::WHITE } else { DIM.with_alpha(0.35) };
                                line.spawn((Button, Choice::Skill(node.id.clone()), cell, BackgroundColor(if owned { colour } else { Color::srgba(0.0, 0.0, 0.0, 0.35) }), BorderColor::all(edge)))
                                    .with_child((Node { width: px(22), height: px(22), ..default() }, ImageNode::new(pictures.get(&format!("icons/{}", node.icon))).with_color(tint)));
                            }
                        });
                    }
                });
            }
        });
        root.spawn(Node { width: percent(100), max_width: px(400), min_height: px(96), ..column(5.0) }).with_children(|about| {
            match data.skill(picked) {
                Some(node) => {
                    let owned = run.owned.contains(&node.id);
                    let cost = data.row_cost[node.row];
                    about.spawn(text(format!("{}: {}", node.name, node.desc), 14.0, Color::WHITE));
                    if owned {
                        about.spawn(text("Learned", 14.0, GOLD));
                    } else if data.can_buy(&run.owned, &node.id, run.points) {
                        button(about, Choice::Learn(node.id.clone()), &format!("Learn ({cost})"));
                    } else {
                        let why = if run.points < cost { format!("Needs {cost} points") } else { "Learn a skill above it first".into() };
                        about.spawn(text(why, 14.0, DIM));
                    }
                }
                None => {
                    about.spawn(text("Tap a skill to see what it does", 14.0, DIM));
                }
            }
        });
        let pairs: Vec<String> = data
            .combos
            .iter()
            .map(|c| {
                let names: Vec<&str> = c.needs.iter().filter_map(|n| data.skill(n)).map(|n| n.name.as_str()).collect();
                format!("{}{} = {}: {}", if run.stats.has(&c.key) { "* " } else { "" }, names.join(" + "), c.name, c.desc)
            })
            .collect();
        root.spawn(Node { max_width: px(400), ..default() }).with_child(text(pairs.join("\n"), 12.0, DIM));
        button(root, Choice::Close, if run.bonus_next.is_some() { "Bonus round!" } else { "Keep swimming" });
    });
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    mut commands: Commands,
    rules: Res<Rules>,
    art: Res<Art>,
    pictures: Res<Pictures>,
    progress: Res<Progress>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    mut scale: ResMut<UiScale>,
    window: Single<&Window>,
    presses: Query<(&Interaction, &Choice), Changed<Interaction>>,
    screens: Query<Entity, With<Screen>>,
    mut picked: Local<String>,
    mut shown: Local<Option<(Phase, usize, u32, String)>>,
) {
    let data = &rules.0;
    for (press, choice) in &presses {
        if *press != Interaction::Pressed || run.clock < 0.25 {
            continue;
        }
        match choice {
            Choice::Start(class) if run.phase == Phase::Pick => {
                run.class = class.clone();
                run.go(Phase::Fresh);
            }
            Choice::Skill(id) => picked.clone_from(id),
            Choice::Learn(id) => {
                run.learn(data, id);
            }
            Choice::Close if run.phase == Phase::Tree => run.go(Phase::Playing),
            _ => {}
        }
    }
    if run.phase == Phase::Tree && run.clock > 0.25 && (controls.pause || controls.skills) {
        run.go(Phase::Playing);
    }
    // A short window (a phone held sideways) draws these screens smaller, so that all of one fits.
    let fit = if matches!(run.phase, Phase::Pick | Phase::Tree) { (window.height() / 600.0).min(1.0) } else { 1.0 };
    if scale.0 != fit {
        scale.0 = fit;
    }
    let want = matches!(run.phase, Phase::Pick | Phase::Tree).then(|| (run.phase, run.owned.len(), run.points, picked.clone()));
    if *shown == want {
        return;
    }
    for e in &screens {
        commands.entity(e).despawn();
    }
    match run.phase {
        Phase::Pick => picker(&mut commands, data, &art, &progress),
        Phase::Tree => tree(&mut commands, data, &pictures, &run, &picked),
        _ => picked.clear(),
    }
    *shown = want;
}
