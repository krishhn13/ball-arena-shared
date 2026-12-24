use crate::model::{benchmark_cap, Ball, Benchmark};
use crate::utils::{
    bounce_walls, clamp_ball, clamp_dt, clamp_i32, clamp_radius, clamp_speed, clamp_start_count,
    preset_defaults, reported_size_is_usable, resolve_ball_collisions, seed_balls, spawn_clone,
    DEFAULT_ARENA_HEIGHT, DEFAULT_ARENA_WIDTH, DEFAULT_MULTIPLIER, DEFAULT_RADIUS, DEFAULT_SEED,
    DEFAULT_SPEED, MAX_CAP, MAX_MULTIPLIER, MIN_CAP, MIN_MULTIPLIER, PRESET_START,
};

/// What the Home screen renders that is a product rule.
#[derive(Clone, Debug, PartialEq)]
pub struct HomeState {
    pub running: bool,
    pub started: bool,
    pub balls: Vec<Ball>,
    pub active_balls: i32,
    pub total_created: i32,
    pub wall_collisions: i32,
    pub fps: f64,
    pub min_fps: f64,
    pub max_fps: f64,
    pub memory: f64,
    pub elapsed: f64,
    pub benchmark: Benchmark,
    pub initial_balls: i32,
    pub speed: f64,
    pub radius: f64,
    pub cap: i32,
    pub multiplier: i32,
    pub seed: i64,
    pub trails: bool,
    pub glow: bool,
    pub ball_collisions: bool,
    pub wall_duplication: bool,
    pub arena_width: f64,
    pub arena_height: f64,
    pub cap_reached: bool,
    pub rng: i64,
    pub next_id: i32,
}

/// A user or frame event on the Home screen.
#[derive(Clone, Debug, PartialEq)]
pub enum HomeAction {
    Start,
    Pause,
    Resume,
    Reset,
    ChooseBenchmark { benchmark: Benchmark },
    SetInitialBalls { initial_balls: i32 },
    SetSpeed { speed: f64 },
    SetRadius { radius: f64 },
    SetCap { cap: i32 },
    SetMultiplier { multiplier: i32 },
    SetSeed { seed: i64 },
    SetTrails { trails: bool },
    SetGlow { glow: bool },
    SetBallCollisions { ball_collisions: bool },
    SetWallDuplication { wall_duplication: bool },
    SetArenaSize { width: f64, height: f64 },
    Tick { dt: f64, width: f64, height: f64 },
    ReportFrame { fps: f64, memory_mb: f64 },
}

/// Work the app must do after a Home transition. Home has no I/O, so this
/// variant is never emitted. The web bridge cannot export an empty enum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HomeEffect {
    None,
}

/// The next state and the effects to perform, in order.
#[derive(Clone, Debug, PartialEq)]
pub struct HomeStep {
    pub state: HomeState,
    pub effects: Vec<HomeEffect>,
}

/// The current Home snapshot. The generated view model owns one of these,
/// copies `state` after `dispatch`, and performs the effects. Fields stay
/// private so the bridge exports the object instead of a record.
pub struct HomeStore {
    state: HomeState,
}

impl HomeStore {
    pub fn new() -> Self {
        Self { state: home_load() }
    }

    pub fn state(&self) -> HomeState {
        self.state.clone()
    }

    /// Applies one action and returns the next step. Does not run effects.
    pub fn dispatch(&mut self, action: HomeAction) -> HomeStep {
        let step = home_reduce(self.state.clone(), action);
        self.state = step.state.clone();
        step
    }
}

impl Default for HomeStore {
    fn default() -> Self {
        Self::new()
    }
}

/// The idle Light snapshot. Home stores nothing across launches.
pub fn home_load() -> HomeState {
    let mut state = HomeState {
        running: false,
        started: false,
        balls: Vec::new(),
        active_balls: 0,
        total_created: 0,
        wall_collisions: 0,
        fps: 0.0,
        min_fps: 0.0,
        max_fps: 0.0,
        memory: -1.0,
        elapsed: 0.0,
        benchmark: Benchmark::Light,
        initial_balls: PRESET_START,
        speed: DEFAULT_SPEED,
        radius: DEFAULT_RADIUS,
        cap: benchmark_cap(Benchmark::Light),
        multiplier: DEFAULT_MULTIPLIER,
        seed: DEFAULT_SEED,
        trails: true,
        glow: true,
        ball_collisions: true,
        wall_duplication: true,
        arena_width: DEFAULT_ARENA_WIDTH,
        arena_height: DEFAULT_ARENA_HEIGHT,
        cap_reached: false,
        rng: DEFAULT_SEED,
        next_id: 0,
    };
    reset_run(&mut state);
    state
}

/// Applies one Home action. Pure: the caller performs `effects`.
pub fn home_reduce(mut state: HomeState, action: HomeAction) -> HomeStep {
    match action {
        HomeAction::Start => {
            if !state.started {
                state.started = true;
                state.running = true;
            }
        }
        HomeAction::Pause => {
            if state.running {
                state.running = false;
            }
        }
        HomeAction::Resume => {
            if state.started && !state.running {
                state.running = true;
            }
        }
        HomeAction::Reset => reset_run(&mut state),
        HomeAction::ChooseBenchmark { benchmark } => {
            let (initial_balls, speed, radius, cap, multiplier, seed) = preset_defaults(benchmark);
            state.benchmark = benchmark;
            state.initial_balls = initial_balls;
            state.speed = speed;
            state.radius = radius;
            state.cap = cap;
            state.multiplier = multiplier;
            state.seed = seed;
            reset_run(&mut state);
        }
        HomeAction::SetInitialBalls { initial_balls } => {
            state.initial_balls = clamp_start_count(initial_balls, state.cap);
            reset_run(&mut state);
        }
        HomeAction::SetSpeed { speed } => {
            state.speed = clamp_speed(speed);
            reset_run(&mut state);
        }
        HomeAction::SetRadius { radius } => {
            state.radius = clamp_radius(radius);
            reset_run(&mut state);
        }
        HomeAction::SetCap { cap } => {
            state.cap = clamp_i32(cap, MIN_CAP, MAX_CAP);
            state.initial_balls = clamp_start_count(state.initial_balls, state.cap);
            reset_run(&mut state);
        }
        HomeAction::SetMultiplier { multiplier } => {
            state.multiplier = clamp_i32(multiplier, MIN_MULTIPLIER, MAX_MULTIPLIER);
            reset_run(&mut state);
        }
        HomeAction::SetSeed { seed } => {
            state.seed = seed;
            reset_run(&mut state);
        }
        HomeAction::SetTrails { trails } => state.trails = trails,
        HomeAction::SetGlow { glow } => state.glow = glow,
        HomeAction::SetBallCollisions { ball_collisions } => {
            state.ball_collisions = ball_collisions
        }
        HomeAction::SetWallDuplication { wall_duplication } => {
            state.wall_duplication = wall_duplication
        }
        HomeAction::SetArenaSize { width, height } => apply_arena_size(&mut state, width, height),
        HomeAction::Tick { dt, width, height } => tick_state(&mut state, dt, width, height),
        HomeAction::ReportFrame { fps, memory_mb } => {
            report_frame_state(&mut state, fps, memory_mb)
        }
    }
    publish_counts(&mut state);
    HomeStep {
        state,
        effects: Vec::new(),
    }
}

fn reset_run(state: &mut HomeState) {
    state.running = false;
    state.started = false;
    state.wall_collisions = 0;
    state.fps = 0.0;
    state.min_fps = 0.0;
    state.max_fps = 0.0;
    state.elapsed = 0.0;
    state.rng = state.seed;
    state.next_id = 0;
    let count = clamp_start_count(state.initial_balls, state.cap).min(state.cap.max(0));
    state.balls = seed_balls(
        count,
        state.arena_width,
        state.arena_height,
        state.radius,
        state.speed,
        &mut state.rng,
        &mut state.next_id,
    );
    state.total_created = state.balls.len() as i32;
    publish_counts(state);
}

fn apply_arena_size(state: &mut HomeState, width: f64, height: f64) {
    let (next_width, next_height) = if reported_size_is_usable(width, height, state.radius) {
        (width, height)
    } else {
        (DEFAULT_ARENA_WIDTH, DEFAULT_ARENA_HEIGHT)
    };
    if next_width == state.arena_width && next_height == state.arena_height {
        return;
    }
    state.arena_width = next_width;
    state.arena_height = next_height;
    if !state.running {
        for ball in &mut state.balls {
            clamp_ball(ball, state.arena_width, state.arena_height, state.radius);
        }
    }
}

fn tick_state(state: &mut HomeState, dt: f64, width: f64, height: f64) {
    apply_arena_size(state, width, height);
    if !state.running {
        return;
    }
    let step = clamp_dt(dt);
    let arena_width = state.arena_width;
    let arena_height = state.arena_height;
    let radius = state.radius;
    let existing = state.balls.len();
    for index in 0..existing {
        state.balls[index].x += state.balls[index].vx * step;
        state.balls[index].y += state.balls[index].vy * step;
        let hit = bounce_walls(&mut state.balls[index], arena_width, arena_height, radius);
        if !hit {
            continue;
        }
        state.wall_collisions += 1;
        if !state.wall_duplication {
            continue;
        }
        for _ in 0..state.multiplier {
            if state.total_created >= state.cap || (state.balls.len() as i32) >= state.cap {
                break;
            }
            let parent = state.balls[index].clone();
            let clone = spawn_clone(
                &parent,
                arena_width,
                arena_height,
                radius,
                state.speed,
                &mut state.rng,
                &mut state.next_id,
            );
            state.balls.push(clone);
            state.total_created += 1;
        }
    }
    if state.ball_collisions {
        resolve_ball_collisions(&mut state.balls, radius);
        for ball in &mut state.balls {
            clamp_ball(ball, arena_width, arena_height, radius);
        }
    }
    if step > 0.0 {
        state.elapsed += step;
    }
}

fn report_frame_state(state: &mut HomeState, fps: f64, memory_mb: f64) {
    state.memory = if memory_mb.is_finite() {
        memory_mb
    } else {
        -1.0
    };
    if !fps.is_finite() || fps <= 0.0 {
        state.fps = 0.0;
        return;
    }
    state.fps = fps;
    if !state.running {
        return;
    }
    state.min_fps = if state.min_fps == 0.0 {
        fps
    } else {
        state.min_fps.min(fps)
    };
    state.max_fps = state.max_fps.max(fps);
}

fn publish_counts(state: &mut HomeState) {
    state.active_balls = state.balls.len() as i32;
    if state.total_created < state.active_balls {
        state.total_created = state.active_balls;
    }
    state.cap_reached = state.active_balls == state.cap && state.cap > 0;
}

pub fn start() -> HomeAction {
    HomeAction::Start
}

pub fn pause() -> HomeAction {
    HomeAction::Pause
}

pub fn resume() -> HomeAction {
    HomeAction::Resume
}

pub fn reset() -> HomeAction {
    HomeAction::Reset
}

/// Builds [HomeAction::ChooseBenchmark]. Web cannot construct a data-carrying enum, so every app uses this.
pub fn choose_benchmark(benchmark: Benchmark) -> HomeAction {
    HomeAction::ChooseBenchmark { benchmark }
}

pub fn set_initial_balls(initial_balls: i32) -> HomeAction {
    HomeAction::SetInitialBalls { initial_balls }
}

pub fn set_speed(speed: f64) -> HomeAction {
    HomeAction::SetSpeed { speed }
}

pub fn set_radius(radius: f64) -> HomeAction {
    HomeAction::SetRadius { radius }
}

pub fn set_cap(cap: i32) -> HomeAction {
    HomeAction::SetCap { cap }
}

pub fn set_multiplier(multiplier: i32) -> HomeAction {
    HomeAction::SetMultiplier { multiplier }
}

pub fn set_seed(seed: i64) -> HomeAction {
    HomeAction::SetSeed { seed }
}

pub fn set_trails(trails: bool) -> HomeAction {
    HomeAction::SetTrails { trails }
}

pub fn set_glow(glow: bool) -> HomeAction {
    HomeAction::SetGlow { glow }
}

pub fn set_ball_collisions(ball_collisions: bool) -> HomeAction {
    HomeAction::SetBallCollisions { ball_collisions }
}

pub fn set_wall_duplication(wall_duplication: bool) -> HomeAction {
    HomeAction::SetWallDuplication { wall_duplication }
}

pub fn set_arena_size(width: f64, height: f64) -> HomeAction {
    HomeAction::SetArenaSize { width, height }
}

pub fn tick(dt: f64, width: f64, height: f64) -> HomeAction {
    HomeAction::Tick { dt, width, height }
}

pub fn report_frame(fps: f64, memory_mb: f64) -> HomeAction {
    HomeAction::ReportFrame { fps, memory_mb }
}
