// A bot plays the real game systems, with no window or graphics, from size 1 upwards.
use bevy::{asset::AssetPlugin, prelude::*, time::TimeUpdateStrategy, window::PrimaryWindow};
use std::time::Duration;

use crate::{
    controls::Controls,
    fish::{self, FishMaterial},
    game::{self, Phase, Prey, Rules, Run, View},
    hud,
    rules::Data,
    sea::{self, Circles},
};

// Swim at the best meal nearby, away from anything that can eat you, and not below your depth.
fn steer(rules: Res<Rules>, run: Res<Run>, me: Query<&Transform, With<game::Me>>, prey: Query<(&Prey, &Transform)>, mut controls: ResMut<Controls>) {
    *controls = Controls::default();
    controls.tap = run.phase == Phase::Over;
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
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(50)))
        .insert_resource(Rules(Data::load()))
        .init_resource::<Controls>()
        .init_resource::<Run>()
        .init_resource::<View>()
        .init_resource::<Circles>()
        .add_systems(Startup, (game::setup_camera, fish::load, sea::build, hud::build))
        .add_systems(
            Update,
            (steer, game::menu, game::restart, game::swim_player, game::swim_prey, game::collide, game::tend, fish::pose, game::follow, sea::effects, sea::safe_line, hud::show).chain(),
        );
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
            println!("died at size {} by a {}", run.size, run.eaten_by);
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
