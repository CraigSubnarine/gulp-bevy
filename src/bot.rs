// A bot plays the real game systems, with no window or graphics, from size 1 upwards.
use bevy::{asset::AssetPlugin, prelude::*, time::TimeUpdateStrategy, window::PrimaryWindow};
use std::time::Duration;

use crate::{
    controls::Controls,
    fish::FishMaterial,
    game::{self, Phase, Prey, Rules, Run},
    moray::{Boss, Mode},
    hazards::{Falling, Gull, Mine},
    reef::Shard,
};

// Swim at the best meal nearby, away from anything that can eat you, and not below your depth.
fn steer(rules: Res<Rules>, run: Res<Run>, me: Query<&Transform, With<game::Me>>, prey: Query<(&Prey, &Transform)>, dangers: Query<&Transform, Or<(With<Mine>, With<Falling>)>>, gulls: Query<&Transform, With<Gull>>, mut controls: ResMut<Controls>) {
    *controls = Controls::default();
    controls.tap = run.phase == Phase::Over;
    controls.pause = run.phase == Phase::Tree && run.clock > 0.3; // shuts the skill tree
    let Ok(me) = me.single() else { return };
    let at = me.translation.truncate();
    let floor = rules.0.y_at(rules.0.safe_depth(run.size));
    let mut goal: Option<(f32, Vec2)> = None;
    let mut away = Vec2::ZERO;
    for (p, t) in &prey {
        let to = t.translation.truncate() - at;
        let d = to.length().max(1.0);
        if p.tier() > run.size && d < 330.0 {
            away -= to / d * (330.0 - d) / 100.0;
        } else if p.tier() < run.size && t.translation.y > floor {
            let worth = d / (0.2 + rules.0.growth(run.size, p.tier()));
            if goal.is_none_or(|(best, _)| worth < best) {
                goal = Some((worth, to / d));
            }
        }
    }
    for t in &dangers {
        let to = t.translation.truncate() - at;
        let d = to.length().max(1.0);
        if d < 320.0 {
            away -= to / d * (320.0 - d) / 60.0;
        }
    }
    // A seabird overhead: get down and out from under it.
    for t in &gulls {
        away += Vec2::new(if t.translation.x > at.x { -2.0 } else { 2.0 }, -4.0);
    }
    let home = Vec2::new(-at.x.signum() * 0.2, if at.y < floor { 1.0 } else { -0.2 });
    let way = goal.map_or(home, |g| g.1) + away * 2.0 + if at.y < floor { Vec2::Y } else { Vec2::ZERO };
    controls.set_keys(way.normalize_or_zero());
    controls.boost = away.length() > 1.0;
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<ColorMaterial>()
        .init_asset::<FishMaterial>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(50)));
    app.init_resource::<UiScale>();
    crate::set_up(&mut app);
    app.add_systems(Update, (steer, crate::frame()).chain());
    app.world_mut().spawn((Window { resolution: (1000, 700).into(), ..default() }, PrimaryWindow));
    app
}

#[test]
fn a_bot_can_grow_through_the_reef() {
    let mut app = app();
    let (mut best, mut deaths, mut was, mut first_at_12) = (1, 0, Phase::Fresh, None);
    let mut times = [None; 13];
    for frame in 0..20 * 60 * 20 {
        app.update();
        if frame % 200 == 0 && frame < 2000 {
            let w = app.world_mut();
            let me = w.query_filtered::<&Transform, With<game::Me>>().single(w).unwrap().translation;
            let near = w.query::<(&Prey, &Transform)>().iter(w).filter(|(p, _)| p.tier() < 1).map(|(_, t)| t.translation.truncate()).min_by(|a, b| a.distance(me.truncate()).total_cmp(&b.distance(me.truncate())));
            let n = w.query::<&Prey>().iter(w).count();
            let run = w.resource::<Run>();
            println!("f{frame} me {me:?} food {near:?} fish {n} phase {:?} meter {} score {} dt {}", run.phase, run.meter, run.score, w.resource::<Time>().delta_secs());
        }
        let run = app.world().resource::<Run>();
        if run.phase == Phase::Over && was != Phase::Over {
            deaths += 1;
            println!("died at size {}: {}", run.size, run.eaten_by);
        }
        was = run.phase;
        best = best.max(run.size);
        times[run.size as usize].get_or_insert(frame / 20);
        if run.size == 12 {
            first_at_12 = Some(frame);
            break;
        }
    }
    println!("best size {best}, deaths {deaths}, seconds to each size {times:?}, size 12 at frame {first_at_12:?}");
    assert!(best >= 8, "the bot only reached size {best}");
    // Whatever happened, the sea stayed stocked and nothing piled up.
    let fish = app.world_mut().query::<&Prey>().iter(app.world()).count();
    assert!((10..120).contains(&fish), "{fish} fish in the sea");
}

#[test]
fn being_eaten_ends_the_run_and_a_tap_starts_again() {
    let mut app = app();
    for _ in 0..10 {
        app.update();
    }
    {
        let mut run = app.world_mut().resource_mut::<Run>();
        run.score = 500;
        run.eaten_by = "Grouper".into();
        run.go(Phase::Dying);
    }
    let mut seen = vec![];
    for _ in 0..60 {
        app.update();
        let phase = app.world().resource::<Run>().phase;
        if seen.last() != Some(&phase) {
            seen.push(phase);
        }
    }
    assert_eq!(&seen[..3], &[Phase::Dying, Phase::Over, Phase::Playing]);
    assert_eq!(app.world().resource::<Run>().score, 0);
}

fn place(app: &mut App, to: Vec2) {
    let w = app.world_mut();
    let mut me = w.query_filtered::<&mut Transform, With<game::Me>>().single_mut(w).unwrap();
    me.translation = to.extend(me.translation.z);
}

fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.update();
    }
}

// The end of the reef: collect the five shards, bite the Moray's tail until it gives up, and the portal opens.
#[test]
fn five_shards_and_the_moray_finish_the_reef() {
    let mut app = app();
    app.world_mut().resource_mut::<Time<Virtual>>().set_max_delta(Duration::from_millis(100));
    // Steering would fight the teleporting below.
    frames(&mut app, 5);
    app.world_mut().resource_mut::<Run>().size = 12;
    for _ in 0..5 {
        app.world_mut().resource_mut::<Run>().safe = 30.0;
        let w = app.world_mut();
        let Some(at) = w.query::<(&Shard, &Transform)>().iter(w).map(|(_, t)| t.translation.truncate()).next() else { break };
        place(&mut app, at);
        frames(&mut app, 1);
    }
    assert_eq!(app.world().resource::<Run>().shard_count(), 5);
    let mut bites = 0;
    for _ in 0..20 * 120 {
        if app.world().resource::<Run>().phase == Phase::Won {
            break;
        }
        app.world_mut().resource_mut::<Run>().safe = 30.0;
        let lair = {
            let w = app.world();
            crate::reef::lair(w.resource::<Rules>(), w.resource::<Run>())
        };
        let boss = app.world().resource::<Boss>().moray.as_ref().map(|m| (m.mode, m.at, m.heading, m.hp));
        let goal = match boss {
            Some((Mode::Out, at, heading, hp)) => {
                bites = 6 - hp;
                at - heading * app.world().resource::<Rules>().0.apex.size * 200.0 * 0.4
            }
            _ => lair + Vec2::new(900.0, 300.0),
        };
        place(&mut app, goal);
        frames(&mut app, 1);
    }
    let run = app.world().resource::<Run>();
    println!("bites seen {bites}, phase {:?}, apex done {}, score {}", run.phase, run.apex_done, run.score);
    assert_eq!(run.phase, Phase::Won);
}

// Growing earns a skill point, the tree opens, a skill can be bought, and both bonus rounds start and end.
#[test]
fn skills_and_bonus_rounds() {
    let mut app = app();
    frames(&mut app, 5);
    {
        let mut run = app.world_mut().resource_mut::<Run>();
        run.size = 4;
        run.belly = 1000.0;
        run.safe = 500.0;
    }
    let mut seen = vec![];
    for _ in 0..20 * 80 {
        app.world_mut().resource_mut::<Run>().safe = 500.0;
        app.update();
        let run = app.world().resource::<Run>();
        let now = (run.phase, run.bonus.as_ref().map(|b| b.kind));
        if seen.last() != Some(&now) {
            seen.push(now);
        }
        if run.phase == Phase::Tree && run.owned.is_empty() {
            let w = app.world_mut();
            w.resource_scope(|w, rules: Mut<Rules>| assert!(w.resource_mut::<Run>().learn(&rules.0, "camouflage")));
        }
    }
    println!("{seen:?}");
    assert_eq!(app.world().resource::<Run>().owned, ["camouflage"]);
    assert!(seen.contains(&(Phase::Tree, None)));
    assert!(seen.contains(&(Phase::Playing, Some("feast"))));
    assert_eq!(app.world().resource::<Run>().bonus.as_ref().map(|b| b.kind), None);
    {
        let mut run = app.world_mut().resource_mut::<Run>();
        run.size = 8;
        run.meter = 0.0;
        run.belly = 1000.0;
        run.safe = 500.0;
    }
    let mut raced = false;
    for _ in 0..20 * 60 {
        app.update();
        raced |= app.world().resource::<Run>().bonus.as_ref().is_some_and(|b| b.kind == "race");
    }
    assert!(raced);
    assert!(app.world().resource::<Run>().bonus.is_none());
}
