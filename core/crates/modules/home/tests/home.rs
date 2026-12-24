use home::{
    benchmark_cap, benchmark_options, choose_benchmark, home_load, home_reduce, report_frame,
    set_arena_size, set_ball_collisions, set_cap, set_wall_duplication, tick, Benchmark,
    HomeAction, HomeStore,
};

fn tick_until_wall_hit(store: &mut HomeStore, limit: i32) -> bool {
    for _ in 0..limit {
        store.dispatch(tick(0.05, 320.0, 480.0));
        if store.state().wall_collisions > 0 {
            return true;
        }
    }
    false
}

#[test]
fn load_is_idle_light_with_two_balls() {
    let state = home_load();
    assert_eq!(state.benchmark, Benchmark::Light);
    assert!(!state.running);
    assert!(!state.started);
    assert_eq!(state.cap, 100);
    assert_eq!(state.initial_balls, 2);
    assert_eq!(state.active_balls, 2);
    assert_eq!(state.balls.len(), 2);
    assert_eq!(state.elapsed, 0.0);
    assert_eq!(state.speed, 180.0);
    assert_eq!(state.radius, 22.0);
    assert_eq!(state.multiplier, 8);
    assert_eq!(state.seed, 1);
}

#[test]
fn store_loads_once_and_dispatch_matches_reduce() {
    let mut store = HomeStore::new();
    assert_eq!(store.state(), home_load());
    let action = HomeAction::Start;
    let step = home_reduce(store.state(), action.clone());
    assert_eq!(store.dispatch(action), step);
    assert_eq!(store.state(), step.state);
}

#[test]
fn start_pause_resume_freezes_then_continues() {
    let mut store = HomeStore::new();
    store.dispatch(set_arena_size(320.0, 480.0));
    store.dispatch(HomeAction::Start);
    assert!(store.state().running);
    assert!(store.state().started);
    assert!(tick_until_wall_hit(&mut store, 400));
    store.dispatch(tick(0.05, 320.0, 480.0));
    assert!(store.state().elapsed > 0.0);

    store.dispatch(HomeAction::Pause);
    let paused = store.state();
    store.dispatch(tick(0.05, 320.0, 480.0));
    store.dispatch(tick(0.05, 320.0, 480.0));
    assert_eq!(store.state().active_balls, paused.active_balls);
    assert_eq!(store.state().wall_collisions, paused.wall_collisions);
    assert_eq!(store.state().elapsed, paused.elapsed);
    assert_eq!(store.state().balls, paused.balls);

    store.dispatch(HomeAction::Resume);
    store.dispatch(tick(0.05, 320.0, 480.0));
    assert!(store.state().elapsed > paused.elapsed);
}

#[test]
fn wall_hit_below_cap_duplicates() {
    let mut store = HomeStore::new();
    store.dispatch(set_ball_collisions(false));
    store.dispatch(HomeAction::Start);
    let start = store.state();
    assert!(tick_until_wall_hit(&mut store, 400));
    let after = store.state();
    assert!(after.wall_collisions >= 1);
    assert!(after.active_balls > start.active_balls);
    assert!(after.total_created > start.total_created);
    assert!(after.active_balls < after.cap);
}

#[test]
fn cap_stops_spawning_but_hits_still_count() {
    let mut store = HomeStore::new();
    store.dispatch(set_cap(4));
    store.dispatch(set_ball_collisions(false));
    store.dispatch(HomeAction::Start);
    for _ in 0..800 {
        store.dispatch(tick(0.05, 320.0, 480.0));
        if store.state().active_balls == store.state().cap {
            break;
        }
    }
    assert_eq!(store.state().active_balls, 4);
    assert!(store.state().cap_reached);
    let hits_at_cap = store.state().wall_collisions;
    for _ in 0..80 {
        store.dispatch(tick(0.05, 320.0, 480.0));
    }
    assert_eq!(store.state().active_balls, 4);
    assert_eq!(store.state().total_created, 4);
    assert!(store.state().wall_collisions > hits_at_cap);
}

#[test]
fn reset_restores_preset_and_zeros_counters() {
    let mut store = HomeStore::new();
    store.dispatch(HomeAction::Start);
    assert!(tick_until_wall_hit(&mut store, 400));
    store.dispatch(report_frame(60.0, 32.0));
    store.dispatch(HomeAction::Reset);
    let state = store.state();
    assert_eq!(state.benchmark, Benchmark::Light);
    assert!(!state.running);
    assert!(!state.started);
    assert_eq!(state.active_balls, 2);
    assert_eq!(state.total_created, 2);
    assert_eq!(state.wall_collisions, 0);
    assert_eq!(state.elapsed, 0.0);
    assert_eq!(state.min_fps, 0.0);
    assert_eq!(state.max_fps, 0.0);
    assert_eq!(state.cap, 100);
}

#[test]
fn choosing_a_benchmark_loads_that_preset() {
    let mut store = HomeStore::new();
    store.dispatch(HomeAction::Start);
    store.dispatch(tick(0.05, 320.0, 480.0));
    store.dispatch(choose_benchmark(Benchmark::Medium));
    let state = store.state();
    assert_eq!(state.benchmark, Benchmark::Medium);
    assert_eq!(state.cap, 500);
    assert_eq!(state.initial_balls, 2);
    assert_eq!(state.active_balls, 2);
    assert!(!state.running);
    assert_eq!(state.wall_collisions, 0);
    assert_eq!(state.elapsed, 0.0);

    store.dispatch(choose_benchmark(Benchmark::Stress));
    assert_eq!(store.state().benchmark, Benchmark::Stress);
    assert_eq!(store.state().cap, 10_000);
    assert_eq!(store.state().active_balls, 2);
}

#[test]
fn running_sample_updates_fps_and_memory() {
    let mut store = HomeStore::new();
    store.dispatch(HomeAction::Start);
    store.dispatch(tick(0.016, 320.0, 480.0));
    store.dispatch(report_frame(58.0, 41.5));
    assert_eq!(store.state().fps, 58.0);
    assert_eq!(store.state().min_fps, 58.0);
    assert_eq!(store.state().max_fps, 58.0);
    assert_eq!(store.state().memory, 41.5);

    store.dispatch(report_frame(40.0, -1.0));
    assert_eq!(store.state().fps, 40.0);
    assert_eq!(store.state().min_fps, 40.0);
    assert_eq!(store.state().max_fps, 58.0);
    assert!(store.state().memory < 0.0);

    store.dispatch(report_frame(f64::NAN, 12.0));
    assert_eq!(store.state().fps, 0.0);
    assert_eq!(store.state().min_fps, 40.0);
    assert_eq!(store.state().max_fps, 58.0);
}

#[test]
fn changing_cap_resets_the_run() {
    let mut store = HomeStore::new();
    store.dispatch(HomeAction::Start);
    assert!(tick_until_wall_hit(&mut store, 400));
    store.dispatch(set_cap(50));
    let state = store.state();
    assert_eq!(state.cap, 50);
    assert!(!state.running);
    assert!(!state.started);
    assert_eq!(state.active_balls, 2);
    assert_eq!(state.wall_collisions, 0);
    assert_eq!(state.elapsed, 0.0);
}

#[test]
fn wall_duplication_off_stops_new_balls() {
    let mut store = HomeStore::new();
    store.dispatch(set_ball_collisions(false));
    store.dispatch(set_wall_duplication(false));
    store.dispatch(HomeAction::Start);
    assert!(tick_until_wall_hit(&mut store, 400));
    let hits = store.state().wall_collisions;
    for _ in 0..40 {
        store.dispatch(tick(0.05, 320.0, 480.0));
    }
    assert!(store.state().wall_collisions >= hits);
    assert_eq!(store.state().active_balls, 2);
    assert_eq!(store.state().total_created, 2);
}

#[test]
fn idle_ticks_keep_elapsed_at_zero() {
    let mut store = HomeStore::new();
    let start = store.state();
    store.dispatch(tick(0.05, 320.0, 480.0));
    store.dispatch(tick(0.05, 400.0, 600.0));
    store.dispatch(set_arena_size(360.0, 520.0));
    let state = store.state();
    assert_eq!(state.elapsed, 0.0);
    assert_eq!(state.active_balls, start.active_balls);
    assert_eq!(state.wall_collisions, 0);
    assert!(!state.running);
}

#[test]
fn presets_and_caps_match_the_spec() {
    assert_eq!(
        benchmark_options(),
        vec![
            Benchmark::Light,
            Benchmark::Medium,
            Benchmark::Heavy,
            Benchmark::Extreme,
            Benchmark::Stress
        ]
    );
    assert_eq!(benchmark_cap(Benchmark::Light), 100);
    assert_eq!(benchmark_cap(Benchmark::Medium), 500);
    assert_eq!(benchmark_cap(Benchmark::Heavy), 1_000);
    assert_eq!(benchmark_cap(Benchmark::Extreme), 5_000);
    assert_eq!(benchmark_cap(Benchmark::Stress), 10_000);
}
