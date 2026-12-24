//! Pure rules for Falling Leaves: which leaf blocks shed particles, at what
//! chance, in what burst counts, where a particle starts, and the config file
//! those numbers come from.
//!
//! Numbers are upstream 1.17.1's (`FallingLeavesConfig`, `LeafUtil`,
//! `ConfigDefaults`): each spawn rate is a per-pick chance of rate / 10 / 75,
//! conifer base rate 0, jungle/palm/shrub factor 0, decay burst binomial over
//! `maxDecayLeaves` trials, hit/break burst binomial over 3 trials, particle
//! lifetime 200 ticks, spawn point just below an occluding block.

use std::fmt::Write as _;

/// Upstream hit burst: binomial over 3 trials (0..=3 leaves).
pub const BREAK_TRIALS: u32 = 3;
/// Upstream hit snow burst: binomial over 6 trials.
pub const SNOW_HIT_TRIALS: u32 = 6;

// --- The wind (upstream `Wind`, `SmoothNoise`, `TriangularDistribution`) ------

/// Upstream `Wind.TAU`: a full turn in radians.
pub const WIND_TAU: f32 = std::f32::consts::TAU;
/// The velocity noise's interval in ticks (upstream `2 * 20`).
pub const VELOCITY_INTERVAL: u32 = 2 * 20;
/// The direction trend's interval in ticks (upstream `30 * 60 * 20`).
pub const DIRECTION_TREND_INTERVAL: u32 = 30 * 60 * 20;
/// The direction noise's interval in ticks (upstream `10 * 20`).
pub const DIRECTION_INTERVAL: u32 = 10 * 20;
/// How long a wind state holds, in ticks (upstream `6 * 60 * 20`).
pub const STATE_DURATION: i32 = 6 * 60 * 20;

// --- The config file ----------------------------------------------------------

/// The config file the port registers in the game's `config/` folder: a file
/// named after its mod id, as `ConfigPath::owned_by` requires.
pub const CONFIG_FILE: &str = "fallingleaves-common.toml";

/// Upstream 1.17.1's `FallingLeavesConfig` defaults as the TOML text the game
/// writes when the file is missing.
pub const DEFAULT_CONFIG_TEXT: &str = "\
# Falling Leaves settings, upstream 1.17.1's defaults. Edit and save while
# playing: the game reloads a changed file within a second.
enabled = true
leafSize = 5
leafLifespan = 200
leafSpawnRate = 10
coniferLeafSpawnRate = 0
cherrySpawnRate = 10
snowflakeSpawnRate = 15
dropFromPlayerPlacedBlocks = true
leavesOnBlockHit = true
minimumFreeSpaceBelow = 1
windEnabled = true
windlessDimensions = [\"minecraft:the_nether\", \"minecraft:the_end\"]
leafSpawners = []
# Per-block overrides, upstream's leafSettings map. One entry per block id:
# { id = minecraft:jungle_leaves, spawnRateFactor = 1.0, isConiferBlock = false, spawnBreakingLeaves = true }
# A field left out keeps upstream's default for that block (factor 1.0, except
# jungle 0.0; the block's own kind; breaking leaves on).
leafSettings = []
fallSpawnRateFactor = 1.8
winterSpawnRateFactor = 0.1
startingSpawnRadius = 0
decaySpawnRateFactor = 2.6
maxDecayLeaves = 9
registerParticles = true
";

/// Upstream `FallingLeavesConfig`'s values the port reads, in Rust's
/// spelling. The keys keep upstream's camelCase in the file.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// `enabled`: the master gate of every route.
    pub enabled: bool,
    /// `leafSize` (1..=10): `getLeafSize()` is this over 50.
    pub leaf_size: i32,
    /// `leafLifespan`: a particle's lifetime in ticks.
    pub leaf_lifespan: i32,
    /// `leafSpawnRate`: regular leaves' rate; the chance is rate / 10 / 75.
    pub leaf_spawn_rate: i32,
    /// `coniferLeafSpawnRate`: conifer leaves' rate, the same formula.
    pub conifer_leaf_spawn_rate: i32,
    /// `cherrySpawnRate`: the vanilla cherry-petal rate factor (not ported).
    pub cherry_spawn_rate: i32,
    /// `snowflakeSpawnRate`: snowflakes' rate, the same formula.
    pub snowflake_spawn_rate: i32,
    /// `dropFromPlayerPlacedBlocks`: player-placed leaves shed when true.
    pub drop_from_player_placed_blocks: bool,
    /// `leavesOnBlockHit`: a mined leaf bursts leaves when true.
    pub leaves_on_block_hit: bool,
    /// `minimumFreeSpaceBelow` (1..=20): the probe is half as deep.
    pub minimum_free_space_below: i32,
    /// `windEnabled`: whether the wind system runs (the wind vector).
    pub wind_enabled: bool,
    /// `windlessDimensions`: dimensions where the wind reads zero.
    pub windless_dimensions: Vec<String>,
    /// `startingSpawnRadius`: the no-spawn radius around the player.
    pub starting_spawn_radius: i32,
    /// `decaySpawnRateFactor`: the multiplier on a decaying leaf's chance.
    pub decay_spawn_rate_factor: f32,
    /// `fallSpawnRateFactor`: the autumn multiplier (Seasons, not ported).
    pub fall_spawn_rate_factor: f32,
    /// `winterSpawnRateFactor`: the winter multiplier (Seasons, not ported).
    pub winter_spawn_rate_factor: f32,
    /// `maxDecayLeaves`: the decay burst's binomial trials.
    pub max_decay_leaves: i32,
    /// `registerParticles`: whether the particle types are registered; every
    /// spawn route refuses while it is false.
    pub register_particles: bool,
    /// `leafSpawners`: extra block states that shed like leaves, each
    /// `id` or `id[property=value,...]`.
    pub leaf_spawners: Vec<String>,
    /// `leafSettings`: per-block overrides of the spawn factor, the particle
    /// kind and the breaking-leaves bursts, keyed by block id.
    pub leaf_settings: Vec<LeafSettingsEntry>,
}

impl Config {
    /// Upstream 1.17.1's `FallingLeavesConfig` defaults (the tag's field
    /// initializers, `1.17.1` = `a5e69d1`).
    #[must_use]
    pub fn upstream_defaults() -> Self {
        Self {
            enabled: true,
            leaf_size: 5,
            leaf_lifespan: 200,
            leaf_spawn_rate: 10,
            conifer_leaf_spawn_rate: 0,
            cherry_spawn_rate: 10,
            snowflake_spawn_rate: 15,
            drop_from_player_placed_blocks: true,
            leaves_on_block_hit: true,
            minimum_free_space_below: 1,
            wind_enabled: true,
            windless_dimensions: vec![
                "minecraft:the_nether".to_owned(),
                "minecraft:the_end".to_owned(),
            ],
            starting_spawn_radius: 0,
            decay_spawn_rate_factor: 2.6,
            fall_spawn_rate_factor: 1.8,
            winter_spawn_rate_factor: 0.1,
            max_decay_leaves: 9,
            register_particles: true,
            leaf_spawners: Vec::new(),
            leaf_settings: Vec::new(),
        }
    }

    /// Upstream `getLeafSize()`: the setting over 50.
    #[must_use]
    pub fn leaf_scale(&self) -> f32 {
        self.leaf_size as f32 / 50.0
    }

    /// The configured `leafSettings` entry for `block_id`, if the file names
    /// one: it overrides that block's factor, kind and breaking-leaves bursts.
    #[must_use]
    pub fn leaf_settings_entry(&self, block_id: &str) -> Option<&LeafSettingsEntry> {
        self.leaf_settings.iter().find(|e| e.id == block_id)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::upstream_defaults()
    }
}

/// Parse the config text: `key = value` lines, `#` comments, sections
/// ignored. An unknown key or an unparsable value keeps the default, where
/// upstream's Gson would refuse the whole file.
#[must_use]
pub fn parse_config(text: &str) -> Config {
    let mut config = Config::default();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        set_config_value(&mut config, key.trim(), value.trim());
    }
    config
}

/// One `key = value` pair into `config`, by upstream's camelCase key. An
/// unknown key or a value of the wrong shape changes nothing.
pub fn set_config_value(config: &mut Config, key: &str, value: &str) {
    match key {
        "enabled" => set_bool(&mut config.enabled, value),
        "leafSize" => set_int(&mut config.leaf_size, value),
        "leafLifespan" => set_int(&mut config.leaf_lifespan, value),
        "leafSpawnRate" => set_int(&mut config.leaf_spawn_rate, value),
        "coniferLeafSpawnRate" => set_int(&mut config.conifer_leaf_spawn_rate, value),
        "cherrySpawnRate" => set_int(&mut config.cherry_spawn_rate, value),
        "snowflakeSpawnRate" => set_int(&mut config.snowflake_spawn_rate, value),
        "dropFromPlayerPlacedBlocks" => {
            set_bool(&mut config.drop_from_player_placed_blocks, value);
        }
        "leavesOnBlockHit" => set_bool(&mut config.leaves_on_block_hit, value),
        "minimumFreeSpaceBelow" => set_int(&mut config.minimum_free_space_below, value),
        "windEnabled" => set_bool(&mut config.wind_enabled, value),
        "windlessDimensions" => config.windless_dimensions = parse_string_list(value),
        "startingSpawnRadius" => set_int(&mut config.starting_spawn_radius, value),
        "decaySpawnRateFactor" => set_float(&mut config.decay_spawn_rate_factor, value),
        "fallSpawnRateFactor" => set_float(&mut config.fall_spawn_rate_factor, value),
        "winterSpawnRateFactor" => set_float(&mut config.winter_spawn_rate_factor, value),
        "maxDecayLeaves" => set_int(&mut config.max_decay_leaves, value),
        "registerParticles" => set_bool(&mut config.register_particles, value),
        "leafSpawners" => config.leaf_spawners = parse_string_list(value),
        "leafSettings" => config.leaf_settings = parse_leaf_settings(value),
        _ => {}
    }
}

fn set_bool(slot: &mut bool, value: &str) {
    match value {
        "true" => *slot = true,
        "false" => *slot = false,
        _ => {}
    }
}

fn set_int(slot: &mut i32, value: &str) {
    if let Ok(parsed) = value.parse() {
        *slot = parsed;
    }
}

fn set_float(slot: &mut f32, value: &str) {
    if let Ok(parsed) = value.parse() {
        *slot = parsed;
    }
}

/// The master gate: upstream asks `CONFIG.enabled` before every route.
#[must_use]
pub fn is_enabled(config: &Config) -> bool {
    config.enabled
}

/// Whether a spawn route may submit a particle: the mod is on and its custom
/// particle types are registered. Upstream registers `falling_leaf` and
/// `falling_leaf_conifer` only when `registerParticles` is true, so either
/// switch off means nothing can appear. The providers register before the
/// config loads at the pin, so the port refuses the spawn instead.
#[must_use]
pub fn spawn_allowed(config: &Config) -> bool {
    is_enabled(config) && config.register_particles
}

// --- The wind (upstream `Wind`, `SmoothNoise`, `TriangularDistribution`) ------

/// Whether the wind is off here: the master switch or a dimension on the
/// config's `windlessDimensions` list.
#[must_use]
pub fn is_windless(config: &Config, dimension: &str) -> bool {
    if !config.wind_enabled {
        return true;
    }
    config
        .windless_dimensions
        .iter()
        .any(|entry| entry == dimension)
}

/// Upstream `SmoothNoise`: a value that eases from one sampled number to the
/// next over `interval` ticks, linearly or with smoothstep.
#[derive(Clone, Debug)]
pub struct SmoothNoise {
    left: f32,
    right: f32,
    ticks: u32,
    t: f32,
    interval: u32,
}

impl SmoothNoise {
    /// A noise starting at `left` and easing toward `right`.
    #[must_use]
    pub fn new(interval: u32, left: f32, right: f32) -> Self {
        Self {
            left,
            right,
            ticks: 0,
            t: 0.0,
            interval: interval.max(1),
        }
    }

    /// Advance one tick; `next` samples the following value when the interval
    /// ends (upstream calls it once per interval, so it may draw randomness).
    pub fn tick(&mut self, next: impl FnOnce(f32) -> f32) {
        self.ticks += 1;
        if self.ticks == self.interval {
            self.ticks = 0;
            self.left = self.right;
            self.right = next(self.left);
        }
        self.t = self.ticks as f32 / self.interval as f32;
    }

    /// The linear interpolation between the two samples.
    #[must_use]
    pub fn lerp(&self) -> f32 {
        self.left + self.t * (self.right - self.left)
    }

    /// The smoothstep interpolation between the two samples.
    #[must_use]
    pub fn noise(&self) -> f32 {
        self.left + smoothstep(self.t) * (self.right - self.left)
    }
}

/// Upstream `SmoothNoise.smoothstep`.
#[must_use]
pub fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// The wind's own random source (xorshift64*). Upstream draws from
/// `java.util.Random`; a fixed seed keeps the harness deterministic (a
/// recorded deviation).
#[derive(Clone, Debug)]
pub struct WindRng(u64);

impl WindRng {
    /// A stream from `seed` (zero is remapped: xorshift cannot start at 0).
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self(if seed == 0 { 1 } else { seed })
    }

    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A float in `[0, 1)` from the top 24 bits.
    pub fn next_float(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    fn next_below(&mut self, bound: u64) -> u64 {
        self.next_u64() % bound
    }
}

/// Upstream `Wind.State`: the calm/windy/stormy strength distribution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindState {
    /// No weather: the gentlest distribution.
    Calm,
    /// Rain: a wide one.
    Windy,
    /// Thunder: the widest.
    Stormy,
}

impl WindState {
    /// One velocity sample from this state's triangular distribution
    /// (upstream's `(minSpeed, likelySpeed, maxSpeed)`).
    fn sample(self, rng: &mut WindRng) -> f32 {
        let (a, b, c) = match self {
            Self::Calm => (0.05, 0.2, 0.05),
            Self::Windy => (0.05, 0.7, 0.3),
            Self::Stormy => (0.05, 1.1, 0.6),
        };
        triangular(rng.next_float(), a, b, c)
    }
}

/// Upstream `TriangularDistribution.sample` for `u` in `[0, 1)`.
#[must_use]
pub fn triangular(u: f32, a: f32, b: f32, c: f32) -> f32 {
    let f = (c - a) / (b - a);
    if u < f {
        a + (u * (b - a) * (c - a)).sqrt()
    } else {
        b - ((1.0 - u) * (b - a) * (b - c)).sqrt()
    }
}

/// Upstream `Wind`: the smoothly varying wind vector, ticked once per client
/// tick from the current dimension and its weather.
#[derive(Clone, Debug)]
pub struct Wind {
    velocity: SmoothNoise,
    direction_trend: SmoothNoise,
    direction: SmoothNoise,
    state: WindState,
    original_state: Option<WindState>,
    state_duration: i32,
    was_raining: bool,
    was_thundering: bool,
    rng: WindRng,
    vector: [f32; 2],
}

impl Wind {
    /// A fresh wind: upstream `Wind.init` with a fixed seed.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut rng = WindRng::new(seed);
        let state = WindState::Calm;
        let velocity = SmoothNoise::new(VELOCITY_INTERVAL, 0.0, state.sample(&mut rng));
        let trend_left = rng.next_float() * WIND_TAU;
        let trend_right = rng.next_float() * WIND_TAU;
        let direction_trend = SmoothNoise::new(DIRECTION_TREND_INTERVAL, trend_left, trend_right);
        let direction_right = (2.0 * rng.next_float() - 1.0) * WIND_TAU / 8.0;
        let direction = SmoothNoise::new(DIRECTION_INTERVAL, 0.0, direction_right);
        Self {
            velocity,
            direction_trend,
            direction,
            state,
            original_state: None,
            state_duration: 0,
            was_raining: false,
            was_thundering: false,
            rng,
            vector: [0.0; 2],
        }
    }

    /// The last computed vector.
    #[must_use]
    pub fn vector(&self) -> [f32; 2] {
        self.vector
    }

    /// The current strength state.
    #[must_use]
    pub fn state(&self) -> WindState {
        self.state
    }

    /// One client tick: update the state from the weather, ease the noises and
    /// return the wind vector.
    pub fn tick(&mut self, config: &Config, dimension: &str, weather: (f32, f32)) -> [f32; 2] {
        let raining = weather.0 > 0.2;
        let thundering = weather.1 > 0.9;
        let windless = is_windless(config, dimension);
        self.tick_state(windless, raining, thundering);
        let state = self.state;
        let rng = &mut self.rng;
        self.velocity.tick(|_| state.sample(rng));
        let rng = &mut self.rng;
        self.direction_trend.tick(|_| rng.next_float() * WIND_TAU);
        let rng = &mut self.rng;
        self.direction
            .tick(|_| (2.0 * rng.next_float() - 1.0) * WIND_TAU / 8.0);
        let strength = self.velocity.noise();
        let direction = self.direction_trend.lerp() + self.direction.noise();
        // Upstream only overrides the state to CALM in a windless dimension;
        // the eased noise still yields a small nonzero vector there. The port
        // returns zero instead (recorded deviation): `windlessDimensions` and
        // `windEnabled = false` mean no wind. The noise keeps ticking, so
        // leaving the dimension resumes smoothly.
        self.vector = if windless {
            [0.0, 0.0]
        } else {
            [strength * direction.cos(), strength * direction.sin()]
        };
        self.vector
    }

    /// Upstream `tickState`: the dimension/weather gate and the 6-minute state.
    fn tick_state(&mut self, windless: bool, raining: bool, thundering: bool) {
        self.state_duration = self.state_duration.saturating_sub(1);
        if windless {
            self.original_state = Some(self.state);
            self.state = WindState::Calm;
            return;
        }
        if let Some(original) = self.original_state.take() {
            self.state = original;
        }
        let weather_changed = self.was_raining != raining || self.was_thundering != thundering;
        if weather_changed || self.state_duration <= 0 {
            self.state = if thundering {
                WindState::Stormy
            } else {
                let index = self.rng.next_below(2) as usize;
                if raining {
                    [WindState::Windy, WindState::Stormy][index]
                } else {
                    [WindState::Calm, WindState::Windy][index]
                }
            };
            self.state_duration = STATE_DURATION;
        }
        self.was_raining = raining;
        self.was_thundering = thundering;
    }
}

/// One horizontal velocity step toward the wind: upstream
/// `velocity += (wind - velocity) * coefficient / 60`.
#[must_use]
pub fn wind_step(velocity: f64, wind: f64, coefficient: f64) -> f64 {
    velocity + (wind - velocity) * coefficient / 60.0
}

/// A particle's wind coefficient: upstream `FallingLeafParticle` draws
/// `0.6f + random.nextFloat() * 0.4f` per particle, so one draw in `[0, 1)`
/// maps to `[0.6, 1.0)`.
#[must_use]
pub fn wind_coefficient(draw: f32) -> f64 {
    0.6 + f64::from(draw) * 0.4
}

/// A leaf kind's ambient spawn chance: upstream `getBaseLeafSpawnChance`
/// (rate / 10 / 75) of the kind's rate, 0 for a kind that sheds nothing.
#[must_use]
pub fn leaf_chance(config: &Config, kind: LeafKind) -> f32 {
    let rate = match kind {
        LeafKind::Regular => config.leaf_spawn_rate,
        LeafKind::Conifer => config.conifer_leaf_spawn_rate,
        LeafKind::None => return 0.0,
    };
    rate as f32 / 10.0 / 75.0
}

/// What one ambient pick would spawn: the particle kind and the spawn chance
/// after the block's per-block factor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeafPlan {
    /// The particle kind to spawn.
    pub kind: LeafKind,
    /// The spawn chance, `spawnRateFactor` times the kind's base chance.
    pub chance: f64,
}

/// The ambient plan for a picked block: a configured `leafSettings` entry
/// overrides the block's factor and kind (upstream `LeafSettingsEntry`);
/// without one the block's own defaults apply, and a listed `leafSpawners`
/// state or a block in the `#minecraft:leaves` tag joins the leaf routes.
#[must_use]
pub fn leaf_plan(config: &Config, block_id: &str, spawner: bool, tagged: bool) -> LeafPlan {
    if let Some(entry) = config.leaf_settings_entry(block_id) {
        let kind = if entry.is_conifer_block {
            LeafKind::Conifer
        } else {
            LeafKind::Regular
        };
        return LeafPlan {
            kind,
            chance: f64::from(leaf_chance(config, kind)) * entry.spawn_rate_factor,
        };
    }
    let kind = match leaf_kind(block_id) {
        // Upstream's `isLeafBlock(block, true)` counts a block in the leaves
        // tag, and its defaults give an id it does not know factor 1.0 with
        // the regular kind: both routes take the same default entry.
        LeafKind::None if spawner || tagged => spawner_kind(block_id),
        kind => kind,
    };
    LeafPlan {
        kind,
        chance: f64::from(leaf_chance(config, kind)),
    }
}

/// Whether a block is a leaf upstream counts for the decaying-leaf factor:
/// a `LeavesBlock` (the vanilla leaf ids) or any block in the
/// `#minecraft:leaves` tag. `tagged` is the level's answer for the block.
#[must_use]
pub fn is_leaf_block(block_id: &str, tagged: bool) -> bool {
    tagged || leaf_kind(block_id) != LeafKind::None || ZERO_FACTOR_LEAVES.contains(&block_id)
}

/// Upstream `getModifiedSpawnChance`'s decaying-leaf branch: the multiplier on
/// a leaf's spawn chance when the block ticks randomly (leaves do). 1.0 when
/// it does not apply - a non-leaf block, or the factor configured to exactly
/// 1.0, which upstream skips.
#[must_use]
pub fn decay_factor(config: &Config, leaf_block: bool) -> f64 {
    if leaf_block && config.decay_spawn_rate_factor != 1.0 {
        f64::from(config.decay_spawn_rate_factor)
    } else {
        1.0
    }
}

/// The spawn chance upstream actually rolls: the block plan's chance times the
/// decaying-leaf factor.
#[must_use]
pub fn modified_chance(config: &Config, chance: f64, leaf_block: bool) -> f64 {
    chance * decay_factor(config, leaf_block)
}

/// The `/fallingleaves chance` readout: the block, its base chance, the
/// decaying-leaf factor and the final chance.
#[must_use]
pub fn describe_chance(block: &str, base: f64, factor: f64, chance: f64) -> String {
    format!("fallingleaves chance {block} base={base:.6} factor={factor:.6} chance={chance:.6}")
}

/// The size a leaf particle is drawn at: the configured scale, multiplied by
/// 1.5 for the half of the particles upstream jitters (`FallingLeafParticle`
/// multiplies its `quadSize` by 1.5 half the time).
#[must_use]
pub fn leaf_size(leaf_scale: f32, jitter: bool) -> f32 {
    leaf_scale * if jitter { 1.5 } else { 1.0 }
}

// --- Particle motion (upstream `FallingLeafParticle`'s drift, frame, fade) ---

/// The last 16 ticks of a particle's life fade it out (upstream's fade).
pub const FADE_TICKS: i32 = 16;
/// The leaf sprite set's frame count (the jar's `falling_leaf.json` lists 5).
pub const LEAF_FRAMES: u32 = 5;
/// The conifer sprite set's frame count (the jar's
/// `falling_leaf_conifer.json` lists 3): a conifer particle must never draw a
/// frame past this set.
pub const CONIFER_FRAMES: u32 = 3;
/// How long one leaf frame is drawn before the next (upstream cycles the
/// sprite every 10 ticks).
pub const FRAME_TICKS: i32 = 10;
/// How much a leaf's fall speed grows each tick (upstream's gravity step).
pub const LEAF_GRAVITY: f64 = 0.004;
/// A leaf's terminal fall speed: the gravity step never passes it.
pub const LEAF_TERMINAL_FALL: f64 = 0.06;

/// The sprite frame a leaf draws at `age`: the set cycles every
/// [`FRAME_TICKS`] ticks and loops over its own `frames` count (the regular
/// set has five textures, the conifer set three; upstream cycles each particle
/// type's own list).
#[must_use]
pub fn leaf_frame(age: i32, frames: u32) -> u32 {
    (age.div_euclid(FRAME_TICKS) as u32) % frames.max(1)
}

/// The sprite frame count of a leaf kind's own set: the regular set has five
/// textures, the conifer set three (upstream cycles each type's own list);
/// a kind that sheds nothing has no set.
#[must_use]
pub fn leaf_frames(kind: LeafKind) -> u32 {
    match kind {
        LeafKind::Regular => LEAF_FRAMES,
        LeafKind::Conifer => CONIFER_FRAMES,
        LeafKind::None => 0,
    }
}

/// A particle's alpha at `age` of a `lifespan`-tick life: opaque until the
/// last [`FADE_TICKS`], then falling linearly to 0 at the lifespan (and never
/// negative after it).
#[must_use]
pub fn fade_alpha(age: i32, lifespan: i32) -> f32 {
    if age < lifespan - FADE_TICKS {
        return 1.0;
    }
    let left = (lifespan - age).max(0) as f32;
    (left / FADE_TICKS as f32).clamp(0.0, 1.0)
}

/// One gravity step of a leaf's fall speed: [`LEAF_GRAVITY`] faster, never
/// past [`LEAF_TERMINAL_FALL`].
#[must_use]
pub fn leaf_gravity_step(velocity_y: f64) -> f64 {
    (velocity_y - LEAF_GRAVITY).max(-LEAF_TERMINAL_FALL)
}

/// The snowflake spawn chance: upstream `getSnowflakeSpawnChance`
/// (`snowflakeSpawnRate / 10 / 75`).
#[must_use]
pub fn snowflake_chance(config: &Config) -> f64 {
    f64::from(config.snowflake_spawn_rate) / 10.0 / 75.0
}

/// Whether an ambient pick sheds a snowflake: upstream
/// `trySpawnSnowParticle` rolls `random.nextDouble() < getSnowflakeSpawnChance()`
/// only when that chance is not zero.
#[must_use]
pub fn should_spawn_snow(config: &Config, roll: f64) -> bool {
    let chance = snowflake_chance(config);
    chance != 0.0 && roll < chance
}

/// Whether a player-placed (`persistent`) leaf may shed:
/// `dropFromPlayerPlacedBlocks`, on by default as upstream has it.
#[must_use]
pub fn persistent_leaves_shed(config: &Config) -> bool {
    config.drop_from_player_placed_blocks
}

/// Whether a mined leaf bursts leaves: upstream needs `enabled` and
/// `leavesOnBlockHit`.
#[must_use]
pub fn hit_burst_enabled(config: &Config) -> bool {
    spawn_allowed(config) && config.leaves_on_block_hit
}

/// Whether a block's decay and hit bursts spawn leaves: upstream
/// `LeafSettingsEntry.spawnBreakingLeaves`, on by default, and never when the
/// mod is off (callers already gate on `enabled`).
#[must_use]
pub fn breaking_enabled(config: &Config, block_id: &str) -> bool {
    config
        .leaf_settings_entry(block_id)
        .is_none_or(|entry| entry.spawn_breaking_leaves)
}

/// The decay burst's binomial trials: `maxDecayLeaves`, or none when the mod
/// is off (upstream returns before the loop in both cases).
#[must_use]
pub fn decay_trials(config: &Config) -> u32 {
    if spawn_allowed(config) {
        config.max_decay_leaves.max(0) as u32
    } else {
        0
    }
}

/// The decay snow burst's binomial trials: upstream rolls
/// `2*maxDecayLeaves` coin flips in the client task its random-tick mixin
/// schedules, or none when the mod is off or the setting is 0 (the same
/// early return as the leaf burst).
#[must_use]
pub fn decay_snow_trials(config: &Config) -> u32 {
    decay_trials(config).saturating_mul(2)
}

/// The probe column's depth in blocks: `minimumFreeSpaceBelow`, at least 1
/// (upstream's validation clamps it up).
#[must_use]
pub fn probe_depth(config: &Config) -> f64 {
    f64::from(config.minimum_free_space_below.max(1))
}

/// The `/fallingleaves config` readout: every consumed key as the file
/// spells it, so a scenario parses the live values.
#[must_use]
pub fn describe(config: &Config) -> String {
    let mut line = String::new();
    kv(&mut line, "enabled", config.enabled);
    kv(&mut line, "leafSize", config.leaf_size);
    kv(&mut line, "leafSpawnRate", config.leaf_spawn_rate);
    kv(
        &mut line,
        "coniferLeafSpawnRate",
        config.conifer_leaf_spawn_rate,
    );
    kv(&mut line, "snowflakeSpawnRate", config.snowflake_spawn_rate);
    kv(
        &mut line,
        "dropFromPlayerPlacedBlocks",
        config.drop_from_player_placed_blocks,
    );
    kv(&mut line, "leavesOnBlockHit", config.leaves_on_block_hit);
    kv(
        &mut line,
        "minimumFreeSpaceBelow",
        config.minimum_free_space_below,
    );
    kv(
        &mut line,
        "startingSpawnRadius",
        config.starting_spawn_radius,
    );
    kv(&mut line, "maxDecayLeaves", config.max_decay_leaves);
    kv(
        &mut line,
        "decaySpawnRateFactor",
        config.decay_spawn_rate_factor,
    );
    kv(&mut line, "windEnabled", config.wind_enabled);
    kv(
        &mut line,
        "windlessDimensions",
        config.windless_dimensions.join(","),
    );
    kv(&mut line, "leafSpawners", config.leaf_spawners.join(","));
    kv(
        &mut line,
        "leafSettings",
        describe_leaf_settings(&config.leaf_settings),
    );
    kv(&mut line, "registerParticles", config.register_particles);
    line
}

/// The `leafSettings` readout: `id|factor|conifer|breaking` per entry,
/// comma-joined (the readout is a space-separated list of `key=value` pairs,
/// so an entry's fields use other separators).
fn describe_leaf_settings(entries: &[LeafSettingsEntry]) -> String {
    entries
        .iter()
        .map(|entry| {
            format!(
                "{}|{}|{}|{}",
                entry.id,
                entry.spawn_rate_factor,
                entry.is_conifer_block,
                entry.spawn_breaking_leaves
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn kv(line: &mut String, key: &str, value: impl std::fmt::Display) {
    if !line.is_empty() {
        line.push(' ');
    }
    let _ = write!(line, "{key}={value}");
}

/// Replace `key`'s line in `text` with `key = value`, keeping comments and
/// every other line; append it when the key is absent. The settings page edits
/// the config file this way so a hand-written comment survives.
#[must_use]
pub fn update_config_text(text: &str, key: &str, value: &str) -> String {
    let mut out = String::with_capacity(text.len() + key.len() + value.len() + 4);
    let mut replaced = false;
    for line in text.lines() {
        let bare = line.split('#').next().unwrap_or("").trim();
        let is_key = bare
            .split_once('=')
            .is_some_and(|(found, _)| found.trim() == key);
        if is_key && !replaced {
            let _ = writeln!(out, "{key} = {value}");
            replaced = true;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    if !replaced {
        let _ = writeln!(out, "{key} = {value}");
    }
    out
}

/// Upstream `LeafUtil.getMaximumDistance`: the Chebyshev distance between two
/// block positions (the largest axis difference).
#[must_use]
pub fn maximum_distance(a: [i32; 3], b: [i32; 3]) -> u32 {
    let dx = a[0].abs_diff(b[0]);
    let dy = a[1].abs_diff(b[1]);
    let dz = a[2].abs_diff(b[2]);
    dx.max(dy).max(dz)
}

/// Upstream `trySpawnLeafAndSnowParticle`'s first gate: nothing sheds while the
/// leaf block is inside `startingSpawnRadius` of the player's block position.
/// The distance is Chebyshev and the comparison strict (a block exactly
/// `radius` away sheds); 0 disables the gate, as upstream skips it.
#[must_use]
pub fn inside_spawn_radius(player_block: [i32; 3], leaf: [i32; 3], radius: i32) -> bool {
    radius > 0 && maximum_distance(player_block, leaf) < radius as u32
}

/// The probe column under a spawning leaf, as an AABB
/// `[min_x, min_y, min_z, max_x, max_y, max_z]`. Upstream builds
/// `new AABB(x-0.1, y, z-0.1, x+0.1, y - minimumFreeSpaceBelow*0.5, z+0.1)`
/// (an inverted box, normalised here): 0.2 wide and 0.5 deep at the default.
#[must_use]
pub fn probe_box(x: f64, y: f64, z: f64, minimum_free_space_below: f64) -> [f64; 6] {
    [
        x - 0.1,
        y - minimum_free_space_below * 0.5,
        z - 0.1,
        x + 0.1,
        y,
        z + 0.1,
    ]
}

/// Upstream `LeafUtil.hasRoomForLeafParticle`'s rule once the level has
/// answered: no leaf block may sit below, and no collision shape may share
/// volume with the probe.
#[must_use]
pub fn has_room(leaf_below: bool, collided: bool) -> bool {
    !(leaf_below || collided)
}

/// Whether a column's top block counts as snow upstream: a snow layer, a
/// snow block or powder snow (`spawnSnowParticles`' surface branch).
#[must_use]
pub fn is_snowy_top(block_id: &str) -> bool {
    matches!(
        block_id,
        "minecraft:snow" | "minecraft:snow_block" | "minecraft:powder_snow"
    )
}

/// Upstream `spawnSnowParticles`' gate once the level has answered: the SNOW
/// villager type's biome OR a snowy top block. Summer never happens at this
/// version (the Seasons compat is off), so the two sources are a plain OR.
#[must_use]
pub fn is_snowy(top_is_snow: bool, villager_biome_is_snowy: bool) -> bool {
    top_is_snow || villager_biome_is_snowy
}

/// Which custom particle a leaf block sheds, or none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeafKind {
    /// `fallingleaves:falling_leaf`.
    Regular,
    /// `fallingleaves:falling_leaf_conifer`.
    Conifer,
    /// No particles: not a leaf in this slice, or a zero-factor leaf
    /// (jungle/palm/shrubs upstream).
    None,
}

/// Classify a vanilla leaf block id the way upstream's defaults do.
///
/// Spruce is the one vanilla conifer in upstream's conifer list (its conifer
/// spawn rate defaults to 0, so it sheds nothing until configured). Jungle
/// leaves carry upstream's zero spawn-rate factor. Player-placed
/// (`persistent`) is a state gate, not part of the id, so it lives in
/// [`should_spawn`]. Unknown ids are `None` here: a modded block is a leaf
/// only through the `#minecraft:leaves` tag, which [`leaf_plan`] takes as its
/// own argument (upstream reads `isLeafBlock(block, true)` for the same set).
#[must_use]
pub fn leaf_kind(block_id: &str) -> LeafKind {
    match block_id {
        "minecraft:spruce_leaves" => LeafKind::Conifer,
        "minecraft:oak_leaves"
        | "minecraft:birch_leaves"
        | "minecraft:acacia_leaves"
        | "minecraft:dark_oak_leaves"
        | "minecraft:mangrove_leaves"
        | "minecraft:cherry_leaves"
        | "minecraft:pale_oak_leaves"
        | "minecraft:azalea_leaves"
        | "minecraft:flowering_azalea_leaves" => LeafKind::Regular,
        _ => LeafKind::None,
    }
}

/// Which submission readout a spawned leaf feeds: the two particle kinds are
/// counted apart, so a harness can tell a conifer shed from a regular one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnCounter {
    /// `/fallingleaves spawned`.
    Regular,
    /// `/fallingleaves spawned-conifer`.
    Conifer,
}

impl SpawnCounter {
    /// The readout line the harness parses for this counter.
    #[must_use]
    pub fn readout(self, count: u64) -> String {
        match self {
            Self::Regular => format!("fallingleaves spawned={count}"),
            Self::Conifer => format!("fallingleaves spawned-conifer={count}"),
        }
    }
}

/// The counter a spawned leaf of `kind` feeds; a kind that sheds nothing has
/// none.
#[must_use]
pub fn spawn_counter(kind: LeafKind) -> Option<SpawnCounter> {
    match kind {
        LeafKind::Regular => Some(SpawnCounter::Regular),
        LeafKind::Conifer => Some(SpawnCounter::Conifer),
        LeafKind::None => None,
    }
}

/// The ambient rule: one particle when the pick's roll falls below the
/// kind's chance, the mod is on, and a player-placed (`persistent`) leaf is
/// allowed to shed (`dropFromPlayerPlacedBlocks`).
#[must_use]
pub fn should_spawn(config: &Config, kind: LeafKind, persistent: bool, roll: f64) -> bool {
    if !spawn_allowed(config) {
        return false;
    }
    if persistent && !persistent_leaves_shed(config) {
        return false;
    }
    let chance = f64::from(leaf_chance(config, kind));
    chance > 0.0 && roll < chance
}

/// Whether a leaf block is about to decay: vanilla `LeavesBlock.randomTick`
/// removes a leaf at distance 7 that is not persistent, and upstream hangs
/// its decay burst on that removal.
#[must_use]
pub fn decay_burst(distance: i32, persistent: bool) -> bool {
    distance >= 7 && !persistent
}

/// A block state's identity as the host serializes it: the block id and its
/// `property=value` pairs, in text order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateKey {
    /// The block id, e.g. `minecraft:oak_slab`.
    pub name: String,
    /// The state's properties in the order the state text lists them.
    pub properties: Vec<(String, String)>,
}

/// Parse a canonical `id[property=value,...]` state string into a
/// [`StateKey`]; a bare id has no properties.
#[must_use]
pub fn parse_state_key(text: &str) -> StateKey {
    let (name, properties) = text.split_once('[').unwrap_or((text, ""));
    let properties = properties.strip_suffix(']').unwrap_or(properties);
    StateKey {
        name: name.to_owned(),
        properties: properties
            .split(',')
            .filter_map(|pair| pair.split_once('='))
            .map(|(key, value)| (key.trim().to_owned(), value.trim().to_owned()))
            .collect(),
    }
}

/// Whether a state matches one `leafSpawners` entry: the same block id and
/// every listed property equal, where a property the state does not carry is
/// skipped (upstream's `state.contains(property)` check).
#[must_use]
pub fn spawner_matches(state: &StateKey, spawner: &str) -> bool {
    let entry = parse_state_key(spawner);
    if entry.name != state.name {
        return false;
    }
    entry.properties.iter().all(|(key, value)| {
        state
            .properties
            .iter()
            .find(|(name, _)| name == key)
            .is_none_or(|(_, got)| got == value)
    })
}

/// Whether any configured `leafSpawners` entry matches the state.
#[must_use]
pub fn is_leaf_spawner(state: &StateKey, spawners: &[String]) -> bool {
    spawners
        .iter()
        .any(|spawner| spawner_matches(state, spawner))
}

/// Vanilla blocks whose upstream per-block spawn factor is 0
/// (`ConfigDefaults.spawnRateFactor`): jungle leaves, and nothing else in the
/// vanilla registry (the modded ids on upstream's list cannot exist here).
const ZERO_FACTOR_LEAVES: &[&str] = &["minecraft:jungle_leaves"];

/// The particle kind a block outside the vanilla id list gets from upstream's
/// defaults: its own leaf kind when it is a known leaf, regular for a block
/// that is not one, none for a leaf whose per-block factor is zero (the factor
/// still multiplies the chance). Shared by the `leafSpawners` route and the
/// `#minecraft:leaves` tag route in [`leaf_plan`].
#[must_use]
pub fn spawner_kind(block_id: &str) -> LeafKind {
    match leaf_kind(block_id) {
        LeafKind::None if ZERO_FACTOR_LEAVES.contains(&block_id) => LeafKind::None,
        LeafKind::None => LeafKind::Regular,
        kind => kind,
    }
}

/// Parse a TOML array of strings, as the config file writes
/// `leafSpawners = ["id", ...]`; anything malformed yields no entries.
#[must_use]
pub fn parse_string_list(value: &str) -> Vec<String> {
    let value = value.trim();
    if !value.starts_with('[') || !value.ends_with(']') {
        return Vec::new();
    }
    let inner = &value[1..value.len() - 1];
    let mut entries = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut escaped = false;
    for ch in inner.chars() {
        if !quoted {
            match ch {
                '"' => quoted = true,
                ',' | ' ' | '\t' => {}
                // Bare text between entries is not a string list.
                _ => return Vec::new(),
            }
        } else if escaped {
            current.push(ch);
            escaped = false;
        } else {
            match ch {
                '\\' => escaped = true,
                '"' => {
                    quoted = false;
                    entries.push(std::mem::take(&mut current));
                }
                _ => current.push(ch),
            }
        }
    }
    if quoted || escaped {
        return Vec::new();
    }
    entries
}

/// One `leafSettings` entry: the block id it applies to and upstream
/// `LeafSettingsEntry`'s three fields.
#[derive(Clone, Debug, PartialEq)]
pub struct LeafSettingsEntry {
    /// The block id, e.g. `minecraft:jungle_leaves`.
    pub id: String,
    /// `spawnRateFactor`: multiplies the kind's base spawn chance.
    pub spawn_rate_factor: f64,
    /// `isConiferBlock`: sheds the conifer particle and uses the conifer base
    /// chance.
    pub is_conifer_block: bool,
    /// `spawnBreakingLeaves`: the decay and hit bursts spawn leaves.
    pub spawn_breaking_leaves: bool,
}

/// Parse the `leafSettings` value: a TOML array of inline tables, each
/// `{ id = "...", spawnRateFactor = 1.0, isConiferBlock = false, spawnBreakingLeaves = true }`.
/// A field left out keeps upstream's default for that block; a malformed
/// array yields no entries, so the built-in defaults stay.
#[must_use]
pub fn parse_leaf_settings(value: &str) -> Vec<LeafSettingsEntry> {
    let value = value.trim();
    let Some(inner) = value
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    let mut rest = inner;
    while let Some(open) = rest.find('{') {
        if !only_separators(&rest[..open]) {
            return Vec::new();
        }
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            return Vec::new();
        };
        let Some(entry) = parse_leaf_settings_entry(&after[..close]) else {
            return Vec::new();
        };
        entries.push(entry);
        rest = &after[close + 1..];
    }
    if !only_separators(rest) {
        return Vec::new();
    }
    entries
}

/// Whether `text` is only array separators (commas and whitespace).
fn only_separators(text: &str) -> bool {
    text.chars().all(|ch| ch == ',' || ch.is_whitespace())
}

/// One inline table's body into an entry: `key = value` pairs. Unknown keys
/// are ignored; a missing id or an unparsable value refuses the entry.
fn parse_leaf_settings_entry(body: &str) -> Option<LeafSettingsEntry> {
    let mut id: Option<String> = None;
    let mut factor: Option<f64> = None;
    let mut conifer: Option<bool> = None;
    let mut breaking: Option<bool> = None;
    for pair in body.split(',') {
        let pair = pair.trim();
        if pair.is_empty() {
            continue;
        }
        let (key, value) = pair.split_once('=')?;
        let (key, value) = (key.trim(), value.trim());
        match key {
            "id" => id = Some(value.trim_matches('"').to_owned()),
            "spawnRateFactor" => factor = Some(value.parse().ok()?),
            "isConiferBlock" => conifer = Some(parse_bool(value)?),
            "spawnBreakingLeaves" => breaking = Some(parse_bool(value)?),
            _ => {}
        }
    }
    let id = id?;
    if id.is_empty() {
        return None;
    }
    Some(LeafSettingsEntry {
        spawn_rate_factor: factor.unwrap_or_else(|| default_spawn_rate_factor(&id)),
        is_conifer_block: conifer.unwrap_or_else(|| leaf_kind(&id) == LeafKind::Conifer),
        spawn_breaking_leaves: breaking.unwrap_or(true),
        id,
    })
}

/// Upstream `ConfigDefaults.spawnRateFactor` for a block the file does not
/// name: 0 for the recorded zero-factor leaves (jungle), 1 otherwise.
fn default_spawn_rate_factor(block_id: &str) -> f64 {
    if ZERO_FACTOR_LEAVES.contains(&block_id) {
        0.0
    } else {
        1.0
    }
}

fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Count successes in `draws`, capped at `trials` draws: upstream's binomial
/// bursts roll one boolean per trial.
#[must_use]
pub fn binomial_count(trials: u32, draws: &[bool]) -> u32 {
    draws
        .iter()
        .take(trials as usize)
        .filter(|draw| **draw)
        .count() as u32
}

/// The hit snow burst's trials: upstream's six while the hit burst is on and a
/// snowflake can spawn (the rate is not zero), none otherwise. Upstream checks
/// `getSnowflakeSpawnChance() != 0` before rolling its six trials.
#[must_use]
pub fn hit_snow_trials(config: &Config) -> u32 {
    if hit_burst_enabled(config) && snowflake_chance(config) != 0.0 {
        SNOW_HIT_TRIALS
    } else {
        0
    }
}

/// What one exact client break runs, in upstream's order: the leaf burst when
/// the block can shed a leaf and the hit gate is on; the snow burst when the
/// hit gate is on, the block is a tagged leaf and the snowflake chance is
/// nonzero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BreakBursts {
    /// The tinted leaf burst runs.
    pub leaf: bool,
    /// The hit snow burst runs.
    pub snow: bool,
}

// Wired into the exact break hook; the plan keeps the leaf and snow halves
// independent, as upstream's callback does.
#[must_use]
pub fn break_bursts(config: &Config, sheds_leaf: bool, tagged_leaf: bool) -> BreakBursts {
    BreakBursts {
        leaf: sheds_leaf && hit_burst_enabled(config),
        snow: tagged_leaf && hit_snow_trials(config) > 0,
    }
}

/// Upstream's hit snow burst (`AttackBlockCallback`): binomial over
/// [`SNOW_HIT_TRIALS`] (6) trials, spawned outside the block through the room
/// probe, and only when the broken leaf's position is snowy
/// ([`is_snowy`]).
#[must_use]
pub fn hit_snow_burst(snowy: bool, draws: &[bool]) -> u32 {
    if !snowy {
        return 0;
    }
    binomial_count(SNOW_HIT_TRIALS, draws)
}

/// Upstream's decay snow burst (`LeafTickMixin.randomTick` -> the client
/// task -> `spawnSnowParticles(snowCount, true, ...)`): binomial over
/// [`decay_snow_trials`], spawned inside the block (no room probe), and only
/// when the position is snowy ([`is_snowy`]).
#[must_use]
pub fn decay_snow_burst(snowy: bool, trials: u32, draws: &[bool]) -> u32 {
    if !snowy {
        return 0;
    }
    binomial_count(trials, draws)
}

/// Upstream's decay leaf burst (`LeafTickMixin.randomTick` -> the client
/// task -> `spawnLeafParticles(count, true, ...)`): binomial over
/// `maxDecayLeaves`, spawned inside the block, and only when the block's
/// entry allows breaking leaves.
#[must_use]
pub fn decay_leaf_burst(breaking: bool, trials: u32, draws: &[bool]) -> u32 {
    if !breaking {
        return 0;
    }
    binomial_count(trials, draws)
}

/// Upstream's hit leaf burst (`AttackBlockCallback` -> `spawnLeafParticles`):
/// the binomial over [`BREAK_TRIALS`], exactly as upstream rolls it - a mined
/// leaf may shed nothing when every trial misses.
#[must_use]
pub fn break_leaf_burst(draws: &[bool]) -> u32 {
    binomial_count(BREAK_TRIALS, draws)
}

/// The spawn point inside (or just below) a leaf block: `roll_x`/`roll_z` are
/// the in-block fractions upstream draws (`random.nextDouble()`), and an
/// occluding block starts its particles 0.1 below the block's base so they do
/// not render black inside it.
#[must_use]
pub fn spawn_position(pos: [i32; 3], roll_x: f64, roll_z: f64, occluding: bool) -> [f64; 3] {
    let y = f64::from(pos[1]) - if occluding { 0.1 } else { 0.0 };
    [f64::from(pos[0]) + roll_x, y, f64::from(pos[2]) + roll_z]
}

/// The spawn point inside a leaf block: `roll_x`/`roll_y`/`roll_z` are the
/// in-block fractions upstream draws, used by the bursts that spawn inside
/// the block (`spawnInsideBlock = true`, the decay snow burst).
#[must_use]
pub fn spawn_inside_block(pos: [i32; 3], roll_x: f64, roll_y: f64, roll_z: f64) -> [f64; 3] {
    [
        f64::from(pos[0]) + roll_x,
        f64::from(pos[1]) + roll_y,
        f64::from(pos[2]) + roll_z,
    ]
}

/// A leaf state's parsed identity and the two properties the rules read,
/// from the canonical `id[distance=7,persistent=false,...]` text the host
/// serializes (`block_state_string`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeafState {
    /// The block id, e.g. `minecraft:oak_leaves`.
    pub name: String,
    /// The `distance` property (0 when the state carries none).
    pub distance: i32,
    /// The `persistent` property (false when absent).
    pub persistent: bool,
}

/// Parse a canonical block-state string into a [`LeafState`].
#[must_use]
pub fn parse_leaf_state(text: &str) -> LeafState {
    let (name, properties) = text.split_once('[').unwrap_or((text, ""));
    let properties = properties.strip_suffix(']').unwrap_or(properties);
    let mut state = LeafState {
        name: name.to_owned(),
        distance: 0,
        persistent: false,
    };
    for pair in properties.split(',') {
        let Some((key, value)) = pair.split_once('=') else {
            continue;
        };
        match key {
            "distance" => state.distance = value.parse().unwrap_or(0),
            "persistent" => state.persistent = value == "true",
            _ => {}
        }
    }
    state
}

// --- Leaf colour (upstream `LeafUtil.averageColor` / `calculateLeafColor`) ---

/// The average colour of a sprite's pixels: each RGB channel's mean over the
/// pixels whose alpha is not zero, over 255 (upstream `LeafUtil.averageColor`
/// skips the clear pixels of a cut-out leaf texture). White when every pixel
/// is clear: upstream answers white for an image it cannot read, and a fully
/// clear average has no colour to name.
#[must_use]
pub fn average_texture_color(rgba: &[u8]) -> [f32; 3] {
    let (mut sums, mut count) = ([0u64; 3], 0u64);
    for pixel in rgba.as_chunks::<4>().0 {
        if pixel[3] == 0 {
            continue;
        }
        for (sum, channel) in sums.iter_mut().zip(pixel) {
            *sum += u64::from(*channel);
        }
        count += 1;
    }
    if count == 0 {
        return [1.0; 3];
    }
    sums.map(|sum| (sum as f64 / count as f64 / 255.0) as f32)
}

/// A texture average multiplied by a block tint `0xRRGGBB`, each channel over
/// 255 (upstream `calculateLeafColor`: a block with no tint keeps the average).
#[must_use]
pub fn tinted_color(texture: [f32; 3], tint: Option<u32>) -> [f32; 3] {
    let Some(rgb) = tint else {
        return texture;
    };
    let channel = |shift: u32| ((rgb >> shift) & 255) as f32 / 255.0;
    [
        texture[0] * channel(16),
        texture[1] * channel(8),
        texture[2] * channel(0),
    ]
}

/// The `/fallingleaves tint` readout: the block, its averaged texture colour,
/// the tint it is multiplied by (white when the block has none) and the
/// product.
#[must_use]
pub fn describe_tint(block: &str, average: [f32; 3], tint: Option<u32>) -> String {
    let color = tinted_color(average, tint);
    format!(
        "fallingleaves tint {block} avg={:.6},{:.6},{:.6} tint=0x{:06x} color={:.6},{:.6},{:.6}",
        average[0],
        average[1],
        average[2],
        tint.unwrap_or(0xFF_FF_FF),
        color[0],
        color[1],
        color[2]
    )
}

// --- The particle-motion window (the `/fallingleaves particle-motion` readout) ---

/// One leaf particle tick as its provider measured it from the particle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionSample {
    /// The particle kind the tick belonged to.
    pub kind: LeafKind,
    /// `ModParticle.age` on this tick.
    pub age: i32,
    /// `ModParticle.lifetime` on this tick.
    pub lifetime: i32,
    /// The one-tick vertical move (`position.y - previous.y`).
    pub dy: f64,
    /// The sprite index the tick drew.
    pub frame: u32,
    /// The alpha the tick left.
    pub alpha: f32,
}

/// Every leaf particle tick since the last readout, aggregated: the
/// `/fallingleaves particle-motion` command prints it and starts a new
/// window, so one readout is one window.
#[derive(Clone, Debug)]
pub struct MotionWindow {
    samples: u64,
    dy_min: f64,
    dy_max: f64,
    frames: u32,
    max_age: i32,
    pre_fade_alpha_min: f32,
    fade_alpha_min: f32,
    saw_regular: bool,
    saw_conifer: bool,
    last: Option<MotionSample>,
}

impl Default for MotionWindow {
    fn default() -> Self {
        Self {
            samples: 0,
            dy_min: 0.0,
            dy_max: 0.0,
            frames: 0,
            max_age: 0,
            // 1.0 means "no sample below one yet": the readout can only show
            // a fade the window actually saw.
            pre_fade_alpha_min: 1.0,
            fade_alpha_min: 1.0,
            saw_regular: false,
            saw_conifer: false,
            last: None,
        }
    }
}

impl MotionWindow {
    /// An empty window.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Fold one tick into the window: the dy range, the frames seen, the
    /// oldest age, the kinds seen, and the alpha range on each side of the
    /// fade.
    pub fn record(&mut self, sample: MotionSample) {
        if self.samples == 0 {
            self.dy_min = sample.dy;
            self.dy_max = sample.dy;
        } else {
            self.dy_min = self.dy_min.min(sample.dy);
            self.dy_max = self.dy_max.max(sample.dy);
        }
        self.samples += 1;
        match sample.kind {
            LeafKind::Regular => self.saw_regular = true,
            LeafKind::Conifer => self.saw_conifer = true,
            LeafKind::None => {}
        }
        if sample.frame < LEAF_FRAMES {
            self.frames |= 1 << sample.frame;
        }
        self.max_age = self.max_age.max(sample.age);
        if sample.age < sample.lifetime - FADE_TICKS {
            self.pre_fade_alpha_min = self.pre_fade_alpha_min.min(sample.alpha);
        } else {
            self.fade_alpha_min = self.fade_alpha_min.min(sample.alpha);
        }
        self.last = Some(sample);
    }

    /// The readout line: the kind(s) the window saw, the last sample's own
    /// fields, then the window's aggregates (dy range, the frames seen, the
    /// oldest age, and the alpha range before and inside the fade).
    #[must_use]
    pub fn describe(&self) -> String {
        let Some(last) = self.last else {
            return "fallingleaves particle-motion samples=0 kind=none".to_owned();
        };
        format!(
            "fallingleaves particle-motion kind={} dy={:.6} frame={} alpha={:.6} age={} \
             lifetime={} samples={} dy-min={:.6} dy-max={:.6} frames={} max-age={} \
             alpha-pre-fade-min={:.6} alpha-fade-min={:.6}",
            self.kind_label(),
            last.dy,
            last.frame,
            last.alpha,
            last.age,
            last.lifetime,
            self.samples,
            self.dy_min,
            self.dy_max,
            self.frame_list(),
            self.max_age,
            self.pre_fade_alpha_min,
            self.fade_alpha_min
        )
    }

    /// Which kind(s) the window's samples belonged to: one kind's name when
    /// they all match, `mixed` for both, `none` for an empty window.
    fn kind_label(&self) -> &'static str {
        match (self.saw_regular, self.saw_conifer) {
            (false, false) => "none",
            (true, false) => "regular",
            (false, true) => "conifer",
            (true, true) => "mixed",
        }
    }

    /// The frames the window drew, ascending and comma-joined (`0,1,2,3,4`
    /// when every frame appeared).
    fn frame_list(&self) -> String {
        let mut list = String::new();
        for frame in 0..LEAF_FRAMES {
            if self.frames & (1 << frame) == 0 {
                continue;
            }
            if !list.is_empty() {
                list.push(',');
            }
            let _ = write!(list, "{frame}");
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_leaves_spawn_at_their_config_chance() {
        assert_eq!(leaf_kind("minecraft:oak_leaves"), LeafKind::Regular);
        let config = Config::default();
        let chance = f64::from(leaf_chance(&config, LeafKind::Regular));
        assert!(should_spawn(
            &config,
            LeafKind::Regular,
            false,
            chance * 0.5
        ));
        assert!(!should_spawn(&config, LeafKind::Regular, false, chance));
        assert!(!should_spawn(&config, LeafKind::Regular, false, 0.5));
    }

    #[test]
    fn persistent_leaves_follow_the_drop_from_player_placed_blocks_option() {
        let config = Config::default();
        assert!(should_spawn(&config, LeafKind::Regular, true, 0.0));
        let excluded = parse_config("dropFromPlayerPlacedBlocks = false\n");
        assert!(!should_spawn(&excluded, LeafKind::Regular, true, 0.0));
    }

    #[test]
    fn spruce_is_a_conifer_with_zero_default_chance() {
        assert_eq!(leaf_kind("minecraft:spruce_leaves"), LeafKind::Conifer);
        assert_eq!(leaf_chance(&Config::default(), LeafKind::Conifer), 0.0);
        assert!(!should_spawn(
            &Config::default(),
            LeafKind::Conifer,
            false,
            0.0
        ));
    }

    #[test]
    fn each_leaf_kind_feeds_its_own_counter() {
        assert_eq!(
            spawn_counter(LeafKind::Regular),
            Some(SpawnCounter::Regular)
        );
        assert_eq!(
            spawn_counter(LeafKind::Conifer),
            Some(SpawnCounter::Conifer)
        );
        assert_eq!(spawn_counter(LeafKind::None), None);
    }

    #[test]
    fn the_counter_readouts_keep_the_harness_labels() {
        assert_eq!(SpawnCounter::Regular.readout(7), "fallingleaves spawned=7");
        assert_eq!(
            SpawnCounter::Conifer.readout(7),
            "fallingleaves spawned-conifer=7"
        );
    }

    #[test]
    fn jungle_and_non_leaves_never_spawn() {
        assert_eq!(leaf_kind("minecraft:jungle_leaves"), LeafKind::None);
        assert_eq!(leaf_kind("minecraft:stone"), LeafKind::None);
        assert_eq!(leaf_kind("minecraft:air"), LeafKind::None);
        assert!(!should_spawn(
            &Config::default(),
            LeafKind::None,
            false,
            0.0
        ));
    }

    #[test]
    fn decay_burst_only_at_distance_seven_and_not_persistent() {
        assert!(decay_burst(7, false));
        assert!(!decay_burst(7, true));
        assert!(!decay_burst(6, false));
        assert!(!decay_burst(1, false));
    }

    #[test]
    fn binomial_counts_only_the_draws_given() {
        assert_eq!(binomial_count(3, &[true, false, true]), 2);
        assert_eq!(binomial_count(3, &[false, false, false]), 0);
        assert_eq!(binomial_count(9, &[true; 9]), 9);
        assert_eq!(binomial_count(3, &[true]), 1);
        assert_eq!(binomial_count(0, &[true, true]), 0);
    }

    #[test]
    fn decay_snow_trials_is_twice_the_leaf_trials() {
        let mut config = parse_config(DEFAULT_CONFIG_TEXT);
        assert_eq!(decay_snow_trials(&config), 18, "2 x maxDecayLeaves(9)");
        config.max_decay_leaves = 4;
        assert_eq!(decay_snow_trials(&config), 8);
        config.max_decay_leaves = 0;
        assert_eq!(
            decay_snow_trials(&config),
            0,
            "no trials when the setting is 0"
        );
        config.max_decay_leaves = 9;
        config.enabled = false;
        assert_eq!(decay_snow_trials(&config), 0, "the mod is off");
    }

    #[test]
    fn the_decay_snow_burst_is_the_binomial_only_when_snowy() {
        assert_eq!(decay_snow_burst(true, 18, &[true; 18]), 18);
        assert_eq!(decay_snow_burst(true, 18, &[true, false, true]), 2);
        assert_eq!(
            decay_snow_burst(false, 18, &[true; 18]),
            0,
            "not snowy, no burst"
        );
    }

    #[test]
    fn the_decay_leaf_burst_is_the_binomial_only_when_breaking_is_enabled() {
        assert_eq!(decay_leaf_burst(true, 9, &[true; 9]), 9);
        assert_eq!(decay_leaf_burst(true, 9, &[true, false, true]), 2);
        assert_eq!(
            decay_leaf_burst(false, 9, &[true; 9]),
            0,
            "breaking leaves off, no burst"
        );
    }

    #[test]
    fn the_break_leaf_burst_is_the_upstream_binomial() {
        assert_eq!(
            break_leaf_burst(&[false, false, false]),
            0,
            "upstream's hit burst can roll zero leaves"
        );
        assert_eq!(break_leaf_burst(&[true, false, true]), 2, "2 successes");
        assert_eq!(
            break_leaf_burst(&[true; 5]),
            3,
            "capped at BREAK_TRIALS (3)"
        );
    }

    #[test]
    fn spawn_inside_block_takes_three_in_block_fractions() {
        assert_eq!(
            spawn_inside_block([10, 64, -3], 0.25, 0.5, 0.75),
            [10.25, 64.5, -2.25]
        );
    }

    #[test]
    fn spawn_position_starts_below_an_occluding_block() {
        let at = spawn_position([10, 64, -3], 0.25, 0.75, true);
        assert_eq!(at, [10.25, 63.9, -2.25]);
        let open = spawn_position([10, 64, -3], 0.25, 0.75, false);
        assert_eq!(open, [10.25, 64.0, -2.25]);
    }

    #[test]
    fn leaf_state_parses_name_distance_and_persistent() {
        let leaf =
            parse_leaf_state("minecraft:oak_leaves[distance=7,persistent=false,waterlogged=true]");
        assert_eq!(leaf.name, "minecraft:oak_leaves");
        assert_eq!(leaf.distance, 7);
        assert!(!leaf.persistent);

        let placed = parse_leaf_state(
            "minecraft:spruce_leaves[distance=1,persistent=true,waterlogged=false]",
        );
        assert_eq!(placed.distance, 1);
        assert!(placed.persistent);

        let bare = parse_leaf_state("minecraft:stone");
        assert_eq!(bare.name, "minecraft:stone");
        assert_eq!(bare.distance, 0);
        assert!(!bare.persistent);
    }

    #[test]
    fn upstream_defaults_are_the_documented_constants() {
        let config = Config::default();
        assert_eq!(config.leaf_lifespan, 200);
        assert_eq!(config.max_decay_leaves, 9);
        assert_eq!(BREAK_TRIALS, 3);
        assert!((config.leaf_scale() - 0.1).abs() < f32::EPSILON);
        assert!((probe_depth(&config) - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn probe_box_is_the_normalised_upstream_column() {
        let probe = probe_box(10.25, 63.9, -2.25, probe_depth(&Config::default()));
        let want = [10.15, 63.4, -2.35, 10.35, 63.9, -2.15];
        for (got, want) in probe.iter().zip(want) {
            assert!(
                (got - want).abs() < 1e-9,
                "probe {probe:?} differs from {want:?} at {got}"
            );
        }
        // A deeper configured free space grows the column downward.
        let deep = probe_box(0.0, 10.0, 0.0, 2.0);
        assert_eq!(deep, [-0.1, 9.0, -0.1, 0.1, 10.0, 0.1]);
    }

    #[test]
    fn a_leaf_below_or_a_collision_refuses_the_spawn() {
        assert!(has_room(false, false), "a free column sheds");
        assert!(!has_room(true, false), "a leaf below refuses the spawn");
        assert!(
            !has_room(false, true),
            "a collision in the probe refuses it"
        );
        assert!(!has_room(true, true));
    }

    #[test]
    fn spawn_radius_is_chebyshev_strict_and_off_at_zero() {
        let player = [0, 64, 0];
        assert!(inside_spawn_radius(player, [22, 64, 0], 23));
        assert!(
            inside_spawn_radius(player, [-22, 42, 22], 23),
            "the largest axis difference (22) is inside 23"
        );
        assert!(
            !inside_spawn_radius(player, [23, 64, 0], 23),
            "exactly the radius away sheds"
        );
        assert!(!inside_spawn_radius(player, [0, 87, 0], 23));
        assert!(
            !inside_spawn_radius(player, [0, 64, 0], 0),
            "0 disables the gate"
        );
        assert!(inside_spawn_radius(player, [0, 64, 0], 1));
        assert_eq!(maximum_distance([10, 20, -30], [-2, 20, -30]), 12);
    }

    #[test]
    fn the_readout_shows_the_starting_spawn_radius() {
        let defaults = describe(&Config::default());
        assert!(defaults.contains("startingSpawnRadius=0"));
        let configured = parse_config("startingSpawnRadius = 23\n");
        assert!(describe(&configured).contains("startingSpawnRadius=23"));
    }

    #[test]
    fn snowy_tops_are_snow_layer_snow_block_and_powder_snow() {
        assert!(is_snowy_top("minecraft:snow"));
        assert!(is_snowy_top("minecraft:snow_block"));
        assert!(is_snowy_top("minecraft:powder_snow"));
        assert!(!is_snowy_top("minecraft:oak_leaves"));
        assert!(!is_snowy_top("minecraft:stone"));
        assert!(!is_snowy_top("minecraft:air"));
    }

    #[test]
    fn a_snowy_villager_biome_or_a_snowy_top_makes_it_snow() {
        assert!(is_snowy(true, false));
        assert!(is_snowy(false, true));
        assert!(is_snowy(true, true));
        assert!(!is_snowy(false, false));
    }

    #[test]
    fn hit_snow_burst_is_six_trials_and_only_when_snowy() {
        assert_eq!(
            hit_snow_burst(true, &[true, false, true, false, true, false]),
            3
        );
        assert_eq!(hit_snow_burst(true, &[true; 6]), 6);
        assert_eq!(hit_snow_burst(true, &[true; 9]), 6, "capped at six trials");
        assert_eq!(hit_snow_burst(false, &[true; 6]), 0, "not snowy, no burst");
    }

    #[test]
    fn the_hit_snow_trials_need_the_hit_gate_and_a_nonzero_rate() {
        let mut config = Config::upstream_defaults();
        assert_eq!(hit_snow_trials(&config), SNOW_HIT_TRIALS);
        config.leaves_on_block_hit = false;
        assert_eq!(hit_snow_trials(&config), 0, "the hit gate is off");
        config.leaves_on_block_hit = true;
        config.snowflake_spawn_rate = 0;
        assert_eq!(hit_snow_trials(&config), 0, "no snowflake can spawn");
        config.snowflake_spawn_rate = 15;
        config.enabled = false;
        assert_eq!(hit_snow_trials(&config), 0, "the mod is off");
    }

    #[test]
    fn one_exact_break_plans_the_leaf_and_snow_bursts_independently() {
        let config = Config::upstream_defaults();
        let both = break_bursts(&config, true, true);
        assert!(both.leaf, "a leaf whose entry breaks leaves bursts leaves");
        assert!(
            both.snow,
            "a tagged leaf with a nonzero snow chance bursts snow"
        );
        let gated = break_bursts(&config, false, true);
        assert!(!gated.leaf, "a block that sheds no leaf bursts none");
        assert!(gated.snow, "a tagged block keeps the snow burst");
        let untagged = break_bursts(&config, true, false);
        assert!(untagged.leaf, "a non-tagged block still bursts leaves");
        assert!(!untagged.snow, "a non-tagged block bursts no snow");
        let mut zero_snow = Config::upstream_defaults();
        zero_snow.snowflake_spawn_rate = 0;
        let dry = break_bursts(&zero_snow, true, true);
        assert!(dry.leaf, "snowflakeSpawnRate=0 keeps the leaf burst");
        assert!(!dry.snow, "snowflakeSpawnRate=0 silences the snow burst");
        let mut no_hit = Config::upstream_defaults();
        no_hit.leaves_on_block_hit = false;
        let off = break_bursts(&no_hit, true, true);
        assert!(!off.leaf, "leavesOnBlockHit=false silences the leaf burst");
        assert!(!off.snow, "leavesOnBlockHit=false silences the snow burst");
    }

    #[test]
    fn the_default_config_text_carries_upstreams_defaults() {
        let config = parse_config(DEFAULT_CONFIG_TEXT);
        assert!(config.enabled);
        assert_eq!(config.leaf_size, 5);
        assert_eq!(config.leaf_lifespan, 200);
        assert_eq!(config.leaf_spawn_rate, 10);
        assert_eq!(config.conifer_leaf_spawn_rate, 0);
        assert_eq!(config.snowflake_spawn_rate, 15);
        assert!(config.drop_from_player_placed_blocks);
        assert!(config.leaves_on_block_hit);
        assert_eq!(config.minimum_free_space_below, 1);
        assert_eq!(config.max_decay_leaves, 9);
    }

    #[test]
    fn malformed_and_unknown_lines_keep_the_defaults() {
        let text = "snowflakeSpawnRate = banana\nunknownKey = 3\nleafSpawnRate =\n";
        let config = parse_config(text);
        assert_eq!(config.snowflake_spawn_rate, 15);
        assert_eq!(config.leaf_spawn_rate, 10);
        assert_eq!(config, Config::default());
    }

    #[test]
    fn snowflake_rate_zero_sheds_nothing_and_thirty_sheds_at_four_percent() {
        let off = parse_config("snowflakeSpawnRate = 0\n");
        assert_eq!(snowflake_chance(&off), 0.0);
        assert!(!should_spawn_snow(&off, 0.0));
        let on = parse_config("snowflakeSpawnRate = 30\n");
        assert!((snowflake_chance(&on) - 0.04).abs() < 1e-12);
        assert!(should_spawn_snow(&on, 0.039));
        assert!(!should_spawn_snow(&on, 0.04));
    }

    #[test]
    fn leaf_chances_are_the_rate_over_ten_over_seventy_five() {
        let config = parse_config("leafSpawnRate = 10\nconiferLeafSpawnRate = 5\n");
        let regular = f64::from(leaf_chance(&config, LeafKind::Regular));
        assert!((regular - 1.0 / 75.0).abs() < 1e-7);
        let conifer = f64::from(leaf_chance(&config, LeafKind::Conifer));
        assert!((conifer - 0.5 / 75.0).abs() < 1e-7);
        assert_eq!(leaf_chance(&config, LeafKind::None), 0.0);
    }

    #[test]
    fn a_leaf_block_is_a_known_leaf_id_or_a_tagged_block() {
        assert!(
            is_leaf_block("minecraft:oak_leaves", false),
            "a vanilla leaf id"
        );
        assert!(
            is_leaf_block("minecraft:jungle_leaves", false),
            "a zero-factor leaf is still a leaf"
        );
        assert!(
            is_leaf_block("some_mod:custom_leaves", true),
            "the leaves tag"
        );
        assert!(!is_leaf_block("minecraft:stone", false));
        assert!(!is_leaf_block("minecraft:oak_slab", false));
    }

    #[test]
    fn decay_factor_multiplies_only_decaying_leaves() {
        let config = Config::default();
        assert!((decay_factor(&config, true) - 2.6).abs() < 1e-6);
        assert_eq!(decay_factor(&config, false), 1.0, "no decay for stone");
        let off = parse_config("decaySpawnRateFactor = 1.0\n");
        assert_eq!(decay_factor(&off, true), 1.0, "1.0 is skipped");
        let raised = parse_config("decaySpawnRateFactor = 5.0\n");
        assert!((decay_factor(&raised, true) - 5.0).abs() < 1e-6);
    }

    #[test]
    fn a_decaying_leaf_chance_is_the_factor_times_its_base() {
        let config = Config::default();
        let plan = leaf_plan(&config, "minecraft:oak_leaves", false, false);
        let base = plan.chance;
        let plain = f64::from(leaf_chance(&config, LeafKind::Regular));
        assert!((base - plain).abs() < 1e-12);
        let decayed = modified_chance(&config, base, true);
        // The factor is a Java float widened to double: 2.6f is not exactly 2.6.
        assert!((decayed - 2.6 * base).abs() < 1e-8, "chance {decayed}");
        assert!(
            (modified_chance(&config, base, false) - base).abs() < 1e-12,
            "a non-leaf keeps its chance"
        );
    }

    #[test]
    fn the_chance_readout_shows_base_factor_and_final() {
        assert_eq!(
            describe_chance("minecraft:oak_leaves", 0.013333, 2.6, 0.034667),
            "fallingleaves chance minecraft:oak_leaves base=0.013333 factor=2.600000 chance=0.034667"
        );
    }

    #[test]
    fn player_placed_leaves_shed_unless_the_config_excludes_them() {
        assert!(persistent_leaves_shed(&Config::default()));
        let excluded = parse_config("dropFromPlayerPlacedBlocks = false\n");
        assert!(!persistent_leaves_shed(&excluded));
    }

    #[test]
    fn the_hit_burst_is_on_by_default_and_off_when_configured() {
        assert!(hit_burst_enabled(&Config::default()));
        let off = parse_config("leavesOnBlockHit = false\n");
        assert!(!hit_burst_enabled(&off));
    }

    #[test]
    fn max_decay_leaves_zero_disables_the_decay_burst() {
        assert_eq!(decay_trials(&Config::default()), 9);
        let zero = parse_config("maxDecayLeaves = 0\n");
        assert_eq!(decay_trials(&zero), 0);
        let four = parse_config("maxDecayLeaves = 4\n");
        assert_eq!(decay_trials(&four), 4);
    }

    #[test]
    fn minimum_free_space_below_deepens_the_probe() {
        assert_eq!(probe_depth(&Config::default()), 1.0);
        let deep = parse_config("minimumFreeSpaceBelow = 2\n");
        assert_eq!(probe_depth(&deep), 2.0);
    }

    #[test]
    fn the_enabled_gate_stops_every_route() {
        assert!(is_enabled(&Config::default()));
        assert!(!is_enabled(&parse_config("enabled = false\n")));
    }

    #[test]
    fn the_registration_gate_stops_every_route() {
        let config = parse_config("registerParticles = false\n");
        assert_eq!(
            decay_trials(&config),
            0,
            "a decay burst must not spawn while the particle types are unregistered"
        );
        assert_eq!(
            decay_snow_trials(&config),
            0,
            "the decay snow burst must not spawn either"
        );
        assert_eq!(
            hit_snow_trials(&config),
            0,
            "the hit snow burst must not spawn either"
        );
        assert!(
            !hit_burst_enabled(&config),
            "the hit leaf burst must not spawn"
        );
        assert!(
            !should_spawn(&config, LeafKind::Regular, false, 0.0),
            "the ambient leaf rule must refuse every roll"
        );
    }

    #[test]
    fn a_targeted_edit_keeps_comments_and_other_keys() {
        let text = "# mine\nenabled = true\nleafSpawnRate = 10 # old\nconiferLeafSpawnRate = 0\n";
        let edited = update_config_text(text, "leafSpawnRate", "30");
        assert!(edited.contains("# mine\n"));
        assert!(edited.contains("leafSpawnRate = 30\n"));
        assert!(edited.contains("coniferLeafSpawnRate = 0\n"));
        let added = update_config_text("enabled = true\n", "snowflakeSpawnRate", "0");
        assert!(added.ends_with("snowflakeSpawnRate = 0\n"));
    }

    #[test]
    fn the_readout_names_every_consumed_key() {
        let line = describe(&Config::default());
        assert!(line.starts_with("enabled=true "));
        assert!(line.contains("snowflakeSpawnRate=15"));
        assert!(line.contains("maxDecayLeaves=9"));
    }

    #[test]
    fn leaf_spawners_parse_from_the_config_array() {
        let config = parse_config(
            "leafSpawners = [\"minecraft:bamboo[leaves=large]\", \"minecraft:stone\"]\n",
        );
        assert_eq!(
            config.leaf_spawners,
            ["minecraft:bamboo[leaves=large]", "minecraft:stone"]
        );
        assert!(parse_config("leafSpawners = []\n").leaf_spawners.is_empty());
        assert!(Config::default().leaf_spawners.is_empty());
        assert!(
            parse_config("leafSpawners = [oops\n")
                .leaf_spawners
                .is_empty(),
            "a malformed array changes nothing"
        );
    }

    #[test]
    fn a_spawner_matches_the_state_id_and_listed_properties() {
        let state = parse_state_key("minecraft:oak_slab[type=top]");
        assert_eq!(state.name, "minecraft:oak_slab");
        assert!(spawner_matches(&state, "minecraft:oak_slab[type=top]"));
        assert!(spawner_matches(&state, "minecraft:oak_slab"));
        assert!(!spawner_matches(&state, "minecraft:oak_slab[type=bottom]"));
        assert!(!spawner_matches(&state, "minecraft:stone_slab[type=top]"));
        // A listed property the state does not carry is skipped, as upstream.
        assert!(spawner_matches(
            &state,
            "minecraft:oak_slab[shape=straight]"
        ));
        let stone = "minecraft:stone".to_owned();
        let top = "minecraft:oak_slab[type=top]".to_owned();
        assert!(is_leaf_spawner(&state, &[stone, top]));
        assert!(!is_leaf_spawner(&state, &[]));
        let bottom = "minecraft:oak_slab[type=bottom]".to_owned();
        assert!(!is_leaf_spawner(&state, &[bottom]));
    }

    #[test]
    fn a_spawner_keeps_the_blocks_own_leaf_factor() {
        assert_eq!(spawner_kind("minecraft:oak_slab"), LeafKind::Regular);
        assert_eq!(spawner_kind("minecraft:stone"), LeafKind::Regular);
        assert_eq!(spawner_kind("minecraft:spruce_leaves"), LeafKind::Conifer);
        assert_eq!(
            spawner_kind("minecraft:jungle_leaves"),
            LeafKind::None,
            "upstream's zero per-block factor still multiplies the spawner chance"
        );
    }

    #[test]
    fn the_readout_shows_the_leaf_spawners() {
        assert!(describe(&Config::default()).contains("leafSpawners="));
        let config = parse_config("leafSpawners = [\"minecraft:stone\"]\n");
        assert!(describe(&config).contains("leafSpawners=minecraft:stone"));
    }

    #[test]
    fn leaf_settings_parse_from_the_config_array() {
        let config = parse_config(
            "leafSettings = [{ id = \"minecraft:jungle_leaves\", spawnRateFactor = 1.0, isConiferBlock = false, spawnBreakingLeaves = true }]\n",
        );
        assert_eq!(config.leaf_settings.len(), 1);
        let entry = &config.leaf_settings[0];
        assert_eq!(entry.id, "minecraft:jungle_leaves");
        assert_eq!(entry.spawn_rate_factor, 1.0);
        assert!(!entry.is_conifer_block);
        assert!(entry.spawn_breaking_leaves);
        // A field left out keeps upstream's default for the id.
        let partial = parse_config(
            "leafSettings = [{ id = \"minecraft:jungle_leaves\", spawnRateFactor = 2.0 }]\n",
        );
        assert_eq!(partial.leaf_settings[0].spawn_rate_factor, 2.0);
        assert!(!partial.leaf_settings[0].is_conifer_block);
        assert!(partial.leaf_settings[0].spawn_breaking_leaves);
        let bare_text = "leafSettings = [ { id = \"minecraft:jungle_leaves\" } ]\n";
        let bare = parse_config(bare_text);
        assert_eq!(
            bare.leaf_settings[0].spawn_rate_factor, 0.0,
            "upstream's default factor for jungle is zero"
        );
        assert!(parse_config("leafSettings = []\n").leaf_settings.is_empty());
        assert!(Config::default().leaf_settings.is_empty());
        assert!(
            parse_config("leafSettings = [oops\n")
                .leaf_settings
                .is_empty(),
            "a malformed array changes nothing"
        );
    }

    #[test]
    fn a_leaf_settings_entry_overrides_the_block_factor() {
        let mut config = Config::default();
        let plain = leaf_plan(&config, "minecraft:jungle_leaves", false, false);
        assert_eq!(plain.kind, LeafKind::None);
        assert_eq!(plain.chance, 0.0);
        config.leaf_settings = parse_leaf_settings(
            "[{ id = \"minecraft:jungle_leaves\", spawnRateFactor = 1.0, isConiferBlock = false, spawnBreakingLeaves = true }]",
        );
        let plan = leaf_plan(&config, "minecraft:jungle_leaves", false, false);
        assert_eq!(plan.kind, LeafKind::Regular);
        let base = f64::from(leaf_chance(&config, LeafKind::Regular));
        assert!((plan.chance - base).abs() < 1e-12, "plan {}", plan.chance);
        config.leaf_settings[0].spawn_rate_factor = 2.5;
        let doubled = leaf_plan(&config, "minecraft:jungle_leaves", true, false);
        assert_eq!(
            doubled.kind,
            LeafKind::Regular,
            "a listed spawner keeps the entry kind"
        );
        assert!((doubled.chance - base * 2.5).abs() < 1e-12);
    }

    #[test]
    fn a_tagged_block_gets_the_default_leaf_plan() {
        let config = Config::default();
        let tagged = leaf_plan(&config, "some_mod:custom_leaves", false, true);
        assert_eq!(tagged.kind, LeafKind::Regular, "the tag makes it a leaf");
        let base = f64::from(leaf_chance(&config, LeafKind::Regular));
        assert!(
            (tagged.chance - base).abs() < 1e-12,
            "plan {}",
            tagged.chance
        );
        let untagged = leaf_plan(&config, "some_mod:custom_leaves", false, false);
        assert_eq!(
            untagged.kind,
            LeafKind::None,
            "outside the tag it is no leaf"
        );
        assert_eq!(untagged.chance, 0.0);
        // A zero-factor leaf is in the tag too and still never sheds.
        assert_eq!(
            leaf_plan(&config, "minecraft:jungle_leaves", false, true).kind,
            LeafKind::None
        );
        // A known leaf keeps its own kind; the tag only fills the unknown case.
        assert_eq!(
            leaf_plan(&config, "minecraft:spruce_leaves", false, true).kind,
            LeafKind::Conifer
        );
        // A configured entry still wins over the tag read.
        let configured = Config {
            leaf_settings: parse_leaf_settings(
                "[{ id = \"some_mod:custom_leaves\", spawnRateFactor = 2.5, isConiferBlock = true, spawnBreakingLeaves = true }]",
            ),
            ..Config::default()
        };
        let entry = leaf_plan(&configured, "some_mod:custom_leaves", false, true);
        assert_eq!(entry.kind, LeafKind::Conifer, "the entry kind wins");
    }

    #[test]
    fn the_entry_kind_selects_the_conifer_base_chance() {
        let config = Config {
            conifer_leaf_spawn_rate: 20,
            leaf_settings: parse_leaf_settings(
                "[{ id = \"minecraft:oak_leaves\", spawnRateFactor = 1.0, isConiferBlock = true, spawnBreakingLeaves = true }]",
            ),
            ..Config::default()
        };
        let plan = leaf_plan(&config, "minecraft:oak_leaves", false, false);
        assert_eq!(plan.kind, LeafKind::Conifer);
        let base = f64::from(leaf_chance(&config, LeafKind::Conifer));
        assert!((plan.chance - base).abs() < 1e-12);
    }

    #[test]
    fn spawn_breaking_leaves_gates_the_bursts() {
        let mut config = Config::default();
        assert!(breaking_enabled(&config, "minecraft:oak_leaves"));
        config.leaf_settings = parse_leaf_settings(
            "[{ id = \"minecraft:oak_leaves\", spawnRateFactor = 1.0, isConiferBlock = false, spawnBreakingLeaves = false }]",
        );
        assert!(!breaking_enabled(&config, "minecraft:oak_leaves"));
        assert!(breaking_enabled(&config, "minecraft:spruce_leaves"));
    }

    #[test]
    fn the_readout_shows_the_leaf_settings() {
        assert!(describe(&Config::default()).contains("leafSettings="));
        let config = parse_config(
            "leafSettings = [{ id = \"minecraft:jungle_leaves\", spawnRateFactor = 1.0, isConiferBlock = false, spawnBreakingLeaves = true }]\n",
        );
        assert!(
            describe(&config).contains("leafSettings=minecraft:jungle_leaves|1|false|true"),
            "readout: {}",
            describe(&config)
        );
    }

    #[test]
    fn smooth_noise_eases_between_samples_and_rolls_over() {
        let mut noise = SmoothNoise::new(4, 0.0, 1.0);
        noise.tick(|_| 1.0);
        let lerp = noise.lerp();
        assert!((lerp - 0.25).abs() < 1e-6, "lerp {lerp}");
        noise.tick(|_| 1.0);
        assert!((noise.lerp() - 0.5).abs() < 1e-6);
        assert!((noise.noise() - 0.5).abs() < 1e-6, "halfway");
        noise.tick(|_| 1.0);
        noise.tick(|_| 1.0);
        assert!(
            (noise.lerp() - 1.0).abs() < 1e-6,
            "after the interval the right sample becomes left"
        );
    }

    #[test]
    fn the_triangular_distribution_spans_its_range_and_peaks_at_the_likely_value() {
        assert!((triangular(0.0, 0.05, 0.2, 0.05) - 0.05).abs() < 1e-6);
        assert!((triangular(1.0, 0.05, 0.2, 0.05) - 0.2).abs() < 1e-6);
        let peak = (0.3 - 0.05) / (0.7 - 0.05);
        assert!((triangular(peak, 0.05, 0.7, 0.3) - 0.3).abs() < 1e-5);
    }

    #[test]
    fn wind_is_zero_in_windless_dimensions_and_when_disabled() {
        let config = Config::default();
        let mut wind = Wind::new(7);
        for _ in 0..200 {
            let vector = wind.tick(&config, "minecraft:the_end", (0.0, 0.0));
            assert_eq!(vector, [0.0, 0.0]);
        }
        let mut wind = Wind::new(7);
        let off = Config {
            wind_enabled: false,
            ..Config::default()
        };
        for _ in 0..200 {
            let vector = wind.tick(&off, "minecraft:overworld", (0.0, 0.0));
            assert_eq!(vector, [0.0, 0.0]);
        }
    }

    #[test]
    fn overworld_wind_is_a_changing_nonzero_vector() {
        let config = Config::default();
        let mut wind = Wind::new(7);
        let samples: Vec<[f32; 2]> = (0..200)
            .map(|_| wind.tick(&config, "minecraft:overworld", (0.0, 0.0)))
            .collect();
        assert!(
            samples
                .iter()
                .any(|vector| vector[0] != 0.0 || vector[1] != 0.0),
            "200 windy ticks never left the origin"
        );
        assert!(
            samples.windows(2).any(|pair| pair[0] != pair[1]),
            "the wind vector never changed"
        );
    }

    #[test]
    fn thunder_is_stormy_rain_is_at_least_windy_and_the_end_is_calm() {
        let config = Config::default();
        let mut wind = Wind::new(7);
        wind.tick(&config, "minecraft:overworld", (0.0, 1.0));
        assert_eq!(wind.state(), WindState::Stormy);
        let mut wind = Wind::new(7);
        wind.tick(&config, "minecraft:overworld", (1.0, 0.0));
        let state = wind.state();
        assert!(matches!(state, WindState::Windy | WindState::Stormy));
        let mut wind = Wind::new(7);
        wind.tick(&config, "minecraft:the_end", (1.0, 1.0));
        assert_eq!(wind.state(), WindState::Calm);
    }

    #[test]
    fn wind_pushes_a_particles_velocity_toward_the_vector() {
        let moved = wind_step(0.0, 0.6, 1.0);
        assert!(
            (moved - 0.01).abs() < 1e-6,
            "one step is a sixtieth of the gap: {moved}"
        );
        let again = wind_step(moved, 0.6, 1.0);
        assert!(
            again > moved,
            "a second step keeps closing the gap: {again}"
        );
        assert!(again < 0.02, "it never overshoots the wind speed: {again}");
        assert_eq!(wind_step(0.3, 0.3, 1.0), 0.3, "already at the wind speed");
    }

    #[test]
    fn the_wind_coefficient_maps_a_draw_into_upstreams_range() {
        assert_eq!(wind_coefficient(0.0), 0.6, "the smallest draw is 0.6");
        // Draws that are exact in f32, so the expected f64 value is exact.
        for (draw, expected) in [(0.5, 0.8), (0.75, 0.9), (0.25, 0.7)] {
            let coefficient = wind_coefficient(draw);
            assert!(
                (coefficient - expected).abs() < 1e-9,
                "draw {draw} gave {coefficient}, want {expected}"
            );
        }
    }

    #[test]
    fn the_wind_coefficient_varies_per_particle_within_the_range() {
        let draws = [0.0, 0.125, 0.25, 0.5, 0.875, 0.999_999];
        let coefficients: Vec<f64> = draws.iter().map(|draw| wind_coefficient(*draw)).collect();
        assert!(
            coefficients.iter().all(|value| (0.6..1.0).contains(value)),
            "a coefficient left upstream's 0.6..1.0 range: {coefficients:?}"
        );
        assert!(
            coefficients.windows(2).any(|pair| pair[0] != pair[1]),
            "every draw gave one coefficient: {coefficients:?}"
        );
    }

    #[test]
    fn windless_dimensions_parse_and_default_to_the_nether_and_the_end() {
        let config = parse_config(DEFAULT_CONFIG_TEXT);
        assert_eq!(
            config.windless_dimensions,
            ["minecraft:the_nether", "minecraft:the_end"]
        );
        let custom = parse_config("windlessDimensions = [\"minecraft:overworld\"]\n");
        assert_eq!(custom.windless_dimensions, ["minecraft:overworld"]);
        assert!(is_windless(&custom, "minecraft:overworld"));
        assert!(!is_windless(&custom, "minecraft:the_end"));
        let off = Config {
            wind_enabled: false,
            ..Config::default()
        };
        assert!(is_windless(&off, "minecraft:overworld"));
        let line = describe(&config);
        assert!(line.contains("windEnabled=true"));
        assert!(line.contains("windlessDimensions=minecraft:the_nether"));
        assert!(line.contains("minecraft:the_end"));
    }

    #[test]
    fn the_average_skips_clear_pixels_and_reads_each_channel() {
        let rgba = [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 0];
        let average = average_texture_color(&rgba);
        assert!((average[0] - 0.5).abs() < 1e-6, "red {average:?}");
        assert!((average[1] - 0.5).abs() < 1e-6, "green {average:?}");
        assert_eq!(average[2], 0.0, "the clear blue pixel is skipped");
        assert_eq!(average_texture_color(&[0, 0, 0, 0]), [1.0, 1.0, 1.0]);
    }

    #[test]
    fn a_tint_multiplies_each_channel_of_the_average() {
        let tinted = tinted_color([1.0, 1.0, 1.0], Some(0x80_40_20));
        let want: [f32; 3] = [128.0 / 255.0, 64.0 / 255.0, 32.0 / 255.0];
        for (got, want) in tinted.iter().zip(want) {
            assert!((got - want).abs() < 1e-6, "tinted {tinted:?}");
        }
        assert_eq!(tinted_color([0.25, 0.5, 0.75], None), [0.25, 0.5, 0.75]);
    }

    #[test]
    fn the_tint_readout_names_the_average_tint_and_product() {
        let line = describe_tint("minecraft:oak_leaves", [1.0, 0.5, 0.25], Some(0x80_40_20));
        assert!(
            line.starts_with(
                "fallingleaves tint minecraft:oak_leaves avg=1.000000,0.500000,0.250000"
            ),
            "{line}"
        );
        assert!(line.contains("tint=0x804020"), "{line}");
        let color: Vec<f32> = line
            .split("color=")
            .nth(1)
            .expect("a color field")
            .split(',')
            .map(|channel| channel.parse().expect("a number"))
            .collect();
        let want: [f32; 3] = [0.501_960_8, 0.125_490_2, 0.031_372_55];
        for (got, want) in color.iter().zip(want) {
            assert!((got - want).abs() < 1e-6, "color {color:?}");
        }
        let plain = describe_tint("minecraft:stone", [0.5, 0.25, 0.125], None);
        assert!(plain.contains("tint=0xffffff"), "{plain}");
    }

    #[test]
    fn leaf_size_jitters_the_scale_by_half() {
        assert!((leaf_size(0.1, false) - 0.1).abs() < 1e-6, "base size");
        assert!(
            (leaf_size(0.1, true) - 0.15).abs() < 1e-6,
            "a jittered particle is half again as large"
        );
        assert!((leaf_size(0.2, false) - 0.2).abs() < 1e-6);
        assert!((leaf_size(0.2, true) - 0.3).abs() < 1e-6);
    }

    #[test]
    fn the_readout_shows_the_leaf_size() {
        assert!(describe(&Config::default()).contains("leafSize=5"));
        let large = parse_config("leafSize = 10\n");
        assert!(describe(&large).contains("leafSize=10"));
    }

    #[test]
    fn the_leaf_frame_cycles_every_ten_ticks() {
        assert_eq!(leaf_frame(1, LEAF_FRAMES), 0);
        assert_eq!(leaf_frame(9, LEAF_FRAMES), 0);
        assert_eq!(leaf_frame(10, LEAF_FRAMES), 1);
        assert_eq!(leaf_frame(19, LEAF_FRAMES), 1);
        assert_eq!(leaf_frame(40, LEAF_FRAMES), 4);
        assert_eq!(leaf_frame(49, LEAF_FRAMES), 4);
        assert_eq!(leaf_frame(50, LEAF_FRAMES), 0, "the five-frame set loops");
        let frames: Vec<u32> = (1..=200).map(|age| leaf_frame(age, LEAF_FRAMES)).collect();
        assert_eq!(
            (0..LEAF_FRAMES)
                .filter(|frame| frames.contains(frame))
                .count(),
            5,
            "every frame appears in one life"
        );
        assert_eq!(frames.iter().copied().max(), Some(LEAF_FRAMES - 1));
    }

    #[test]
    fn a_conifer_cycles_only_its_three_frames() {
        assert_eq!(leaf_frames(LeafKind::Regular), LEAF_FRAMES);
        assert_eq!(leaf_frames(LeafKind::Conifer), CONIFER_FRAMES);
        assert_eq!(leaf_frames(LeafKind::None), 0, "nothing to draw");
        assert_eq!(leaf_frame(1, CONIFER_FRAMES), 0);
        assert_eq!(leaf_frame(10, CONIFER_FRAMES), 1);
        assert_eq!(leaf_frame(20, CONIFER_FRAMES), 2);
        assert_eq!(
            leaf_frame(30, CONIFER_FRAMES),
            0,
            "the three-frame set loops"
        );
        let frames: Vec<u32> = (1..=200)
            .map(|age| leaf_frame(age, CONIFER_FRAMES))
            .collect();
        assert_eq!(
            frames.iter().copied().max(),
            Some(CONIFER_FRAMES - 1),
            "a conifer never draws past its three textures: {frames:?}"
        );
        assert_eq!(
            (0..CONIFER_FRAMES)
                .filter(|frame| frames.contains(frame))
                .count(),
            3,
            "every conifer frame appears in one life"
        );
    }

    #[test]
    fn the_motion_window_names_the_kind_it_saw() {
        let sample = |kind| MotionSample {
            kind,
            age: 1,
            lifetime: 200,
            dy: -0.004,
            frame: 0,
            alpha: 1.0,
        };
        assert!(
            MotionWindow::new().describe().contains("kind=none"),
            "an empty window saw no kind"
        );
        let mut conifer = MotionWindow::new();
        conifer.record(sample(LeafKind::Conifer));
        assert!(conifer.describe().contains("kind=conifer"));
        let mut regular = MotionWindow::new();
        regular.record(sample(LeafKind::Regular));
        assert!(regular.describe().contains("kind=regular"));
        regular.record(sample(LeafKind::Conifer));
        assert!(
            regular.describe().contains("kind=mixed"),
            "both kinds in one window are named mixed"
        );
    }

    #[test]
    fn the_alpha_holds_at_one_then_fades_over_the_last_sixteen_ticks() {
        assert_eq!(fade_alpha(1, 200), 1.0);
        assert_eq!(
            fade_alpha(183, 200),
            1.0,
            "the tick before the fade is opaque"
        );
        assert_eq!(fade_alpha(184, 200), 1.0, "the fade starts at 16/16");
        assert!((fade_alpha(192, 200) - 0.5).abs() < 1e-6);
        assert!((fade_alpha(199, 200) - 1.0 / 16.0).abs() < 1e-6);
        assert_eq!(fade_alpha(200, 200), 0.0);
        assert_eq!(fade_alpha(240, 200), 0.0, "never negative after the life");
        assert_eq!(
            fade_alpha(83, 100),
            1.0,
            "a shorter life fades at its own end"
        );
        assert!((fade_alpha(92, 100) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn the_gravity_step_gathers_down_and_floors() {
        assert!((leaf_gravity_step(0.0) + LEAF_GRAVITY).abs() < 1e-12);
        assert!((leaf_gravity_step(-LEAF_GRAVITY) + 2.0 * LEAF_GRAVITY).abs() < 1e-12);
        assert_eq!(leaf_gravity_step(-LEAF_TERMINAL_FALL), -LEAF_TERMINAL_FALL);
        assert_eq!(
            leaf_gravity_step(-1.0),
            -LEAF_TERMINAL_FALL,
            "the floor is the terminal fall"
        );
        let mut velocity = 0.0;
        let mut steps = Vec::new();
        for _ in 0..40 {
            velocity = leaf_gravity_step(velocity);
            steps.push(velocity);
        }
        assert!(steps.iter().all(|v| *v < 0.0), "every step pulls down");
        assert!(
            steps.windows(2).all(|pair| pair[1] <= pair[0]),
            "never rises"
        );
    }

    #[test]
    fn the_motion_window_aggregates_every_sample() {
        let mut window = MotionWindow::new();
        window.record(MotionSample {
            kind: LeafKind::Regular,
            age: 1,
            lifetime: 200,
            dy: -0.004,
            frame: 0,
            alpha: 1.0,
        });
        window.record(MotionSample {
            kind: LeafKind::Regular,
            age: 40,
            lifetime: 200,
            dy: -0.02,
            frame: 4,
            alpha: 1.0,
        });
        window.record(MotionSample {
            kind: LeafKind::Regular,
            age: 192,
            lifetime: 200,
            dy: -0.06,
            frame: 3,
            alpha: 0.5,
        });
        let line = window.describe();
        assert!(line.contains("samples=3"), "{line}");
        assert!(line.contains("dy-min=-0.060000"), "{line}");
        assert!(line.contains("dy-max=-0.004000"), "{line}");
        assert!(line.contains("frames=0,3,4"), "{line}");
        assert!(line.contains("max-age=192"), "{line}");
        assert!(line.contains("alpha-pre-fade-min=1.000000"), "{line}");
        assert!(line.contains("alpha-fade-min=0.500000"), "{line}");
        assert!(line.contains("dy=-0.060000"), "{line}");
        assert!(line.contains("frame=3"), "{line}");
        assert!(line.contains("alpha=0.500000"), "{line}");
    }

    #[test]
    fn an_empty_motion_window_names_no_sample() {
        let line = MotionWindow::new().describe();
        assert_eq!(line, "fallingleaves particle-motion samples=0 kind=none");
    }
}
