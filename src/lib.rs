//! Falling Leaves — falling-leaf and snowflake particles shed by leaf blocks,
//! driven by the mod's config file and its native settings page.
//!
//! One flat SDK package (mod API 0.2), client-behaviour mod in a `both`
//! package so integrated single-player runs both halves. The pure rules
//! (which leaves, what chance, burst counts, spawn points, the config parse,
//! the texture average and its tint) live in [`runtime`]; this file is the
//! glue: the config file (`register_configs` +
//! `config_loading`/`config_reloading`), the Options > Mods settings that edit
//! it (`setting_changed` writes the file back through `config_files`), the
//! client's ambient display-tick picks (`block_animate_tick`, each leaf
//! particle coloured by its texture average times the block tint),
//! the wind tick (`client_tick_pre`, published for the particle providers),
//! a leaf block part for the server decay burst (`random_tick` at distance
//! 7), the break bursts on the exact client predicted-break hook
//! (`client_player_destroyed_block` runs the leaf and the hit snow bursts
//! with the tinted colour), the
//! particle providers that drift and fade each leaf and snowflake,
//! submission counters incremented where each route's spawn call is
//! accepted (tagged by leaf kind: `/fallingleaves spawned` for regular
//! leaves, `/fallingleaves spawned-conifer` for conifer ones, whose particle
//! type is `fallingleaves:falling_leaf_conifer`), the
//! `/fallingleaves tint <block-id>` client command (the
//! averaged texture colour, tint and product of a block), and the
//! `/fallingleaves spawned`, `/fallingleaves spawned-conifer`,
//! `/fallingleaves spawned-snow`, `/fallingleaves
//! config`, `/fallingleaves wind`, `/fallingleaves particle-color`,
//! `/fallingleaves particle-size` and `/fallingleaves particle-motion`
//! readout commands (harness aids upstream does not have; they expose the
//! counters, the live config parsed, the wind vector, the colour and size the
//! last leaf particle carried, and the motion window - each leaf tick's dy,
//! frame and alpha aggregated until the next read).
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use mod_api::{
    self, BlockAnimateTickEvent, BlockPart, BlockSprites, BlockState, ClientHost,
    ClientPlayerDestroyedBlockEvent, ClientTickPreEvent, Command, CommandEvent, ConfigFile,
    ConfigKind, ConfigLoadingEvent, ConfigPath, ConfigReloadingEvent, Flow, Heightmap, Hooks, Host,
    HostSide, LevelRef, LevelWriteHost, ModParticle, ParticleKey, ParticleOptions,
    ParticleProvider, RandomSource, RandomTickEvent, RegisterCommandsEvent, RegisterConfigsEvent,
    Registrar, RegistrationContext, RunModCommandEvent, ServerHost, SettingChangedEvent,
    SettingSpec, SpriteRef, Text,
};

pub mod runtime;

use runtime::{Config as LeavesConfig, LeafKind, LeafState, SpawnCounter, Wind};

/// The custom particle types, resolved once at registration.
struct Keys {
    regular: ParticleKey,
    conifer: ParticleKey,
    snow: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();
/// The config in force: the registered file's text, parsed; upstream's
/// defaults until the game loads it.
static CONFIG: OnceLock<Mutex<LeavesConfig>> = OnceLock::new();
/// Leaf particles our routes have submitted since launch (accepted calls),
/// regular kind only: conifer-kind leaves count in [`SPAWNED_CONIFER`].
static SPAWNED: AtomicU64 = AtomicU64::new(0);
/// Conifer-kind leaf particles our routes have submitted (accepted calls):
/// the `/fallingleaves spawned-conifer` readout.
static SPAWNED_CONIFER: AtomicU64 = AtomicU64::new(0);
/// Snowflakes the snow routes (ambient and break burst) have submitted
/// (accepted calls).
static SPAWNED_SNOW: AtomicU64 = AtomicU64::new(0);
/// The wind's running state, ticked by the client tick hook only.
static WIND: OnceLock<Mutex<Wind>> = OnceLock::new();
/// The last wind vector, as bit-cast floats so a particle tick and the
/// readout command read it without a lock.
static WIND_X: AtomicU32 = AtomicU32::new(0);
static WIND_Z: AtomicU32 = AtomicU32::new(0);
/// The last leaf particle's own colour, as its provider read it from the
/// particle on the spawn tick (bit-cast floats, no lock): the readout proves
/// the spawned particle carries the texture-average tint.
static LEAF_RED: AtomicU32 = AtomicU32::new(0);
static LEAF_GREEN: AtomicU32 = AtomicU32::new(0);
static LEAF_BLUE: AtomicU32 = AtomicU32::new(0);
/// The last leaf particle's drawn size, bit-cast: the
/// `/fallingleaves particle-size` readout.
static LAST_LEAF_SIZE: AtomicU32 = AtomicU32::new(0);
/// The leaf-size jitter stream: upstream multiplies a new particle's quad size
/// by 1.5 for half the particles; a particle tick holds no level random, so a
/// process-wide xorshift64* decides it on each particle's first tick (recorded
/// deviation: the level's random is not reachable from a particle tick).
static JITTER_SEED: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);
/// The per-particle wind-coefficient stream: upstream draws each particle's
/// coefficient (`0.6 + nextFloat() * 0.4`) from the level random, which a
/// particle tick cannot reach either, so the same xorshift64* shape decides it
/// on each particle's first tick (the same recorded deviation as the jitter).
static COEFFICIENT_SEED: AtomicU64 = AtomicU64::new(0xC2B2_AE3D_27D4_EB4F);
/// The last leaf particle's drawn wind coefficient, as f64 bits: the
/// `/fallingleaves wind-coefficient` readout.
static LAST_WIND_COEFFICIENT: AtomicU64 = AtomicU64::new(0);
/// The particle-motion window: every leaf particle tick since the last
/// `/fallingleaves particle-motion` read, which prints it and clears it.
static MOTION: OnceLock<Mutex<runtime::MotionWindow>> = OnceLock::new();
/// One queued leaf (a decay): its position and canonical
/// state text.
type QueuedLeaf = ([i32; 3], String);

/// Decaying leaf positions a server random tick queued for the client's decay
/// snow burst: upstream schedules the burst on the client task queue with the
/// client world, so the position crosses the thread here and the client tick
/// runs it.
static DECAY_SNOW_QUEUE: OnceLock<Mutex<Vec<[i32; 3]>>> = OnceLock::new();
/// Decaying leaf positions and their canonical state text a server random tick
/// queued for the client's decay leaf burst: upstream schedules both bursts in
/// the same client task, so the leaf crosses the thread the same way and the
/// client tick spawns it inside the block with the state's tinted colour.
static DECAY_LEAF_QUEUE: OnceLock<Mutex<Vec<QueuedLeaf>>> = OnceLock::new();
/// The last exact client break the hook heard: its canonical state text and
/// the bursts it planned. `/fallingleaves last-break` prints it and clears it
/// (harness aid; upstream has no command).
type LastBreak = Option<(String, runtime::BreakBursts)>;
static LAST_BREAK: OnceLock<Mutex<LastBreak>> = OnceLock::new();

/// A block's resolved leaf colour and whether the averaged face is tinted.
#[derive(Clone, Copy, Debug, PartialEq)]
struct LeafColor {
    average: [f32; 3],
    tinted: bool,
}

/// The leaf colour cache: the client resource version its entries belong to
/// and each block state string's resolved colour.
type LeafColorCache = (u64, Vec<(String, LeafColor)>);

/// A colour a freshly spawned leaf particle was given, waiting for its first
/// tick: the particle's exact spawn position and the RGB.
type SpawnColor = ([f64; 3], [f32; 3]);

/// The colours of newly spawned leaf particles by exact spawn position. The
/// pin's mod-particle spawn path starts every provider particle white and never
/// applies `ParticleOptions::color` (`ParticleEngine::make` sets `rgba` to white
/// for a mod type, and `horizon:behaviour` has no colour field), and the
/// provider tick has no host to read the block itself. The spawn hook and the
/// particle tick both run on the client thread, so the first tick finds its own
/// entry by the position the spawn gave it.
static SPAWN_COLORS: Mutex<Vec<SpawnColor>> = Mutex::new(Vec::new());

/// Remember a spawned particle's colour for its first tick; the queue is kept
/// short because a particle the engine drops (spawn limits) never claims its
/// entry.
fn remember_spawn_color(at: [f64; 3], rgb: [f32; 3]) {
    let mut colors = SPAWN_COLORS
        .lock()
        .expect("the fallingleaves spawn colour queue is held for one short push");
    if colors.len() >= 4096 {
        colors.drain(..1024);
    }
    colors.push((at, rgb));
}

/// The colour the particle at `position` was spawned with, if any, removed
/// from the queue.
fn take_spawn_color(position: [f64; 3]) -> Option<[f32; 3]> {
    let mut colors = SPAWN_COLORS
        .lock()
        .expect("the fallingleaves spawn colour queue is held for one short pop");
    let index = colors.iter().position(|(at, _)| *at == position)?;
    let (_, rgb) = colors.swap_remove(index);
    Some(rgb)
}

/// The leaf colours resolved so far and the client resource version they
/// belong to: `sprite_pixels` uncompresses the whole texture atlas per call,
/// so a state is averaged once per resource load (upstream caches per sprite
/// too).
static LEAF_COLORS: OnceLock<Mutex<LeafColorCache>> = OnceLock::new();

const MOD_ID: &str = "fallingleaves";
const SPAWNED_USAGE: &str = "fallingleaves spawned";
const SPAWNED_CONIFER_USAGE: &str = "fallingleaves spawned-conifer";
const SPAWNED_SNOW_USAGE: &str = "fallingleaves spawned-snow";
const CONFIG_USAGE: &str = "fallingleaves config";
const WIND_USAGE: &str = "fallingleaves wind";
const WIND_COEFFICIENT_USAGE: &str = "fallingleaves wind-coefficient";
const PARTICLE_COLOR_USAGE: &str = "fallingleaves particle-color";
const PARTICLE_COLOR_RESET_USAGE: &str = "fallingleaves particle-color-reset";
const PARTICLE_SIZE_USAGE: &str = "fallingleaves particle-size";
const PARTICLE_MOTION_USAGE: &str = "fallingleaves particle-motion";
const LAST_BREAK_USAGE: &str = "fallingleaves last-break";
const SPAWNED_LEVEL: u8 = 2;
/// The wind's fixed seed: upstream seeds its random from the clock, a constant
/// here keeps the harness deterministic (recorded deviation).
const WIND_SEED: u64 = 0x9E37_79B9_7F4A_7C15;
const LEAVES_TAG: &str = "minecraft:leaves";
/// The vanilla biome tag standing in for `VillagerType.byBiome(...) ==
/// VillagerType.SNOW`, which the pin cannot read: it covers the snowy
/// surface biomes (snowy plains/taiga/beach/slopes, ice spikes, frozen
/// peaks, jagged peaks, grove, frozen ocean/river) and misses only
/// deep_frozen_ocean, which has no surface to shed from.
const SNOWY_BIOME_TAG: &str = "minecraft:spawns_snow_foxes";

fn config() -> MutexGuard<'static, LeavesConfig> {
    CONFIG
        .get_or_init(|| Mutex::new(LeavesConfig::default()))
        .lock()
        .expect("the fallingleaves config lock is held for one short update")
}

fn wind_state() -> MutexGuard<'static, Wind> {
    WIND.get_or_init(|| Mutex::new(Wind::new(WIND_SEED)))
        .lock()
        .expect("the fallingleaves wind lock is held for one short tick")
}

fn motion_window() -> MutexGuard<'static, runtime::MotionWindow> {
    MOTION
        .get_or_init(|| Mutex::new(runtime::MotionWindow::new()))
        .lock()
        .expect("the fallingleaves motion window is held for one short record")
}

/// The published wind vector: two bit-cast floats, no lock.
fn wind_vector() -> [f32; 2] {
    [
        f32::from_bits(WIND_X.load(Ordering::Relaxed)),
        f32::from_bits(WIND_Z.load(Ordering::Relaxed)),
    ]
}

fn publish_wind(vector: [f32; 2]) {
    WIND_X.store(vector[0].to_bits(), Ordering::Relaxed);
    WIND_Z.store(vector[1].to_bits(), Ordering::Relaxed);
}

fn keys() -> Option<&'static Keys> {
    KEYS.get()
}

fn options_for(kind: LeafKind) -> Option<ParticleOptions> {
    let keys = keys()?;
    let key = match kind {
        LeafKind::Regular => keys.regular,
        LeafKind::Conifer => keys.conifer,
        LeafKind::None => return None,
    };
    Some(ParticleOptions::simple(key))
}

/// The kind for a server-side leaf: a configured `leafSettings` entry's kind
/// first, else the vanilla conifer rule (spruce); the tag, not this, decides
/// leaf-ness on the server paths.
fn server_kind(config: &LeavesConfig, name: &str) -> LeafKind {
    if let Some(entry) = config.leaf_settings_entry(name) {
        return if entry.is_conifer_block {
            LeafKind::Conifer
        } else {
            LeafKind::Regular
        };
    }
    if runtime::leaf_kind(name) == LeafKind::Conifer {
        LeafKind::Conifer
    } else {
        LeafKind::Regular
    }
}

/// Count a route's accepted leaf submissions under their kind's readout:
/// regular leaves feed `/fallingleaves spawned`, conifer leaves
/// `/fallingleaves spawned-conifer`. The two kinds are counted apart so a
/// harness can tell a spruce shed from an oak one.
fn count_leaf_spawn(kind: LeafKind, count: u64) {
    match runtime::spawn_counter(kind) {
        Some(runtime::SpawnCounter::Regular) => {
            SPAWNED.fetch_add(count, Ordering::Relaxed);
        }
        Some(runtime::SpawnCounter::Conifer) => {
            SPAWNED_CONIFER.fetch_add(count, Ordering::Relaxed);
        }
        None => {}
    }
}

/// Parse a canonical state string the host gives for a block state.
fn leaf_state(text: Option<String>) -> Option<LeafState> {
    text.as_deref().map(runtime::parse_leaf_state)
}

/// Upstream's wind approach for a leaf: its horizontal velocity closes on the
/// published wind vector by the particle's own coefficient / 60 each tick.
fn apply_wind(velocity: &mut [f64; 3], coefficient: f64) {
    let wind = wind_vector();
    velocity[0] = runtime::wind_step(velocity[0], f64::from(wind[0]), coefficient);
    velocity[2] = runtime::wind_step(velocity[2], f64::from(wind[1]), coefficient);
}

/// One xorshift64* draw from a process-wide stream, advancing it: a particle
/// tick holds no level random, so the per-particle draws (size jitter, wind
/// coefficient) come from here (recorded deviation).
fn next_draw(seed: &AtomicU64) -> u64 {
    let mut state = seed.load(Ordering::Relaxed);
    state ^= state >> 12;
    state ^= state << 25;
    state ^= state >> 27;
    let next = state.wrapping_mul(0x2545_F491_4F6C_DD1D);
    seed.store(next, Ordering::Relaxed);
    next
}

fn leaf_colors() -> MutexGuard<'static, LeafColorCache> {
    LEAF_COLORS
        .get_or_init(|| Mutex::new((u64::MAX, Vec::new())))
        .lock()
        .expect("the fallingleaves leaf colour cache is held for one short lookup")
}

/// The decaying-leaf positions waiting for the client's decay snow burst.
fn decay_snow_queue() -> MutexGuard<'static, Vec<[i32; 3]>> {
    DECAY_SNOW_QUEUE
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("the fallingleaves decay snow queue is held for one short push or drain")
}

/// Queue a decaying leaf for the client's snow burst, capped so a run with no
/// client (a dedicated server) cannot grow it without bound.
fn queue_decay_snow(pos: [i32; 3]) {
    const QUEUE_CAP: usize = 64;
    let mut queue = decay_snow_queue();
    if queue.len() >= QUEUE_CAP {
        queue.remove(0);
    }
    queue.push(pos);
}

/// The decaying leaves (position and canonical state text) waiting for the
/// client's decay leaf burst.
fn decay_leaf_queue() -> MutexGuard<'static, Vec<QueuedLeaf>> {
    DECAY_LEAF_QUEUE
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .expect("the fallingleaves decay leaf queue is held for one short push or drain")
}

/// Queue a decaying leaf for the client's leaf burst, capped like the snow
/// queue. The state crosses the thread as its canonical text (the client
/// resolves it again with `block_state_id`).
fn queue_decay_leaf(pos: [i32; 3], state: String) {
    const QUEUE_CAP: usize = 64;
    let mut queue = decay_leaf_queue();
    if queue.len() >= QUEUE_CAP {
        queue.remove(0);
    }
    queue.push((pos, state));
}

/// The last exact break record, printed and cleared by the readout.
fn last_break() -> MutexGuard<'static, LastBreak> {
    LAST_BREAK
        .get_or_init(|| Mutex::new(None))
        .lock()
        .expect("the fallingleaves last-break cell is held for one short write or read")
}

/// Keep the exact break the hook just heard for the `/fallingleaves last-break`
/// readout.
fn record_last_break(text: &str, bursts: runtime::BreakBursts) {
    *last_break() = Some((text.to_owned(), bursts));
}

/// The sprite upstream averages for a block's leaf colour and whether it is
/// tinted: the first face on its down side (`Direction::ALL` starts with
/// down, as upstream reads `Direction.DOWN`'s first quad), else the model's
/// particle sprite (upstream's breaking-particle fallback), which always
/// takes the tint.
fn leaf_face(sprites: &BlockSprites) -> Option<(SpriteRef, bool)> {
    const DOWN: usize = 0;
    match sprites.sides[DOWN].first() {
        Some(face) => Some((face.sprite, face.tint_index != -1)),
        None => sprites.particle.map(|sprite| (sprite, true)),
    }
}

/// A block state's average texture colour and tinted flag, averaged once per
/// client resource generation and cached by state string.
fn leaf_color(host: &mut dyn ClientHost, state: BlockState) -> Option<LeafColor> {
    let version = host.block_sprites_version();
    let key = host.block_state_string(state)?;
    {
        let cache = leaf_colors();
        if cache.0 == version
            && let Some((_, found)) = cache.1.iter().find(|(name, _)| *name == key)
        {
            return Some(*found);
        }
    }
    let sprites = host.block_sprites(&[state]).into_iter().next().flatten()?;
    let (sprite, tinted) = leaf_face(&sprites)?;
    let pixels = host
        .sprite_pixels(&[sprite])
        .ok()?
        .into_iter()
        .next()
        .flatten()?;
    let color = LeafColor {
        average: runtime::average_texture_color(&pixels),
        tinted,
    };
    let mut cache = leaf_colors();
    if cache.0 != version {
        *cache = (version, Vec::new());
    }
    cache.1.push((key, color));
    Some(color)
}

/// The tint a leaf face is multiplied by at `pos`: none for an untinted face
/// (upstream's `quad.hasColor()`), else the block's colour at tint index 0
/// (upstream's fixed index).
fn leaf_tint(
    host: &dyn ClientHost,
    state: BlockState,
    color: LeafColor,
    pos: [i32; 3],
) -> Option<u32> {
    if !color.tinted {
        return None;
    }
    host.block_tint_color(state, 0, pos)
}

/// The `/fallingleaves particle-color` line: the last leaf colour a provider
/// stored (the reset command prints the same line after setting it white).
fn leaf_color_line() -> String {
    let rgb = [
        f32::from_bits(LEAF_RED.load(Ordering::Relaxed)),
        f32::from_bits(LEAF_GREEN.load(Ordering::Relaxed)),
        f32::from_bits(LEAF_BLUE.load(Ordering::Relaxed)),
    ];
    format!(
        "fallingleaves particle-color={:.6},{:.6},{:.6}",
        rgb[0], rgb[1], rgb[2]
    )
}

/// The player's block position, `[0, 0, 0]` when no player is readable (the
/// tint readout runs in the world, where one always is).
fn player_block(host: &dyn ClientHost) -> [i32; 3] {
    host.local_player()
        .and_then(|player| player.entity().position(host))
        .map(|at| {
            [
                at[0].floor() as i32,
                at[1].floor() as i32,
                at[2].floor() as i32,
            ]
        })
        .unwrap_or([0, 0, 0])
}

/// Provider motion: upstream's fall — gravity gathers speed (`yd -= 0.04 *
/// gravity`, gravity 0.08..0.12 per leaf, so about 0.004 a tick) with a
/// gentle sway, one sprite step every 10 ticks cycling the set, and a fade
/// over the last 16 ticks of the 200-tick life. Per-particle speed rides in
/// `velocity[1]`, seeded by the declared behaviour at spawn. Each particle
/// type has its own provider instance carrying its kind: the sprite cycle is
/// that kind's own set length (5 regular, 3 conifer).
struct FallingLeaf {
    kind: LeafKind,
}

impl ParticleProvider for FallingLeaf {
    fn tick(&self, particle: &mut ModParticle) {
        if particle.age == 1 {
            if let Some(rgb) = take_spawn_color(particle.position) {
                particle.rgba[0] = rgb[0];
                particle.rgba[1] = rgb[1];
                particle.rgba[2] = rgb[2];
            }
            LEAF_RED.store(particle.rgba[0].to_bits(), Ordering::Relaxed);
            LEAF_GREEN.store(particle.rgba[1].to_bits(), Ordering::Relaxed);
            LEAF_BLUE.store(particle.rgba[2].to_bits(), Ordering::Relaxed);
            // Upstream jitters half the particles' quad size by 1.5 and draws
            // the wind coefficient per particle when it builds them; both
            // draws are kept in the particle's own state for its whole life
            // (a tick holds no level random).
            let next = next_draw(&JITTER_SEED);
            particle.state[0] = if (next >> 63) == 0 { 1.0 } else { -1.0 };
            let draw = next_draw(&COEFFICIENT_SEED);
            let unit = (draw >> 40) as f32 / (1u64 << 24) as f32;
            let coefficient = runtime::wind_coefficient(unit);
            particle.state[1] = coefficient;
            LAST_WIND_COEFFICIENT.store(coefficient.to_bits(), Ordering::Relaxed);
        }
        let leaves = config().clone();
        let lifespan = leaves.leaf_lifespan.max(1);
        let age = particle.age;
        particle.lifetime = lifespan;
        particle.size = runtime::leaf_size(leaves.leaf_scale(), particle.state[0] > 0.0);
        if age == 1 {
            LAST_LEAF_SIZE.store(particle.size.to_bits(), Ordering::Relaxed);
        }
        particle.velocity[1] = runtime::leaf_gravity_step(particle.velocity[1]);
        apply_wind(&mut particle.velocity, particle.state[1]);
        let sway = (f64::from(age) * 0.11).sin() * 0.0015;
        particle.previous = particle.position;
        particle.position[0] += particle.velocity[0] + sway;
        particle.position[1] += particle.velocity[1];
        particle.position[2] += particle.velocity[2] + sway * 0.7;
        particle.frame = runtime::leaf_frame(age, runtime::leaf_frames(self.kind));
        particle.rgba[3] = runtime::fade_alpha(age, lifespan);
        // Record the tick from the particle itself: the one-tick vertical
        // move (previous is where it was), the frame it drew and the alpha it
        // left. `/fallingleaves particle-motion` prints the window.
        motion_window().record(runtime::MotionSample {
            kind: self.kind,
            age,
            lifetime: particle.lifetime,
            dy: particle.position[1] - particle.previous[1],
            frame: particle.frame,
            alpha: particle.rgba[3],
        });
    }
}

/// Snow motion: upstream's snow gravity is a quarter of a leaf's
/// (0.0125..0.025), so a snowflake sinks slower and sways less; one sprite,
/// the same 200-tick life and 16-tick fade.
struct FallingSnow;

impl ParticleProvider for FallingSnow {
    fn tick(&self, particle: &mut ModParticle) {
        let leaves = config().clone();
        let lifespan = leaves.leaf_lifespan.max(1);
        let age = particle.age;
        particle.lifetime = lifespan;
        particle.size = leaves.leaf_scale();
        particle.velocity[1] = (particle.velocity[1] - 0.001).max(-0.02);
        let sway = (f64::from(age) * 0.07).sin() * 0.001;
        particle.previous = particle.position;
        particle.position[0] += particle.velocity[0] + sway;
        particle.position[1] += particle.velocity[1];
        particle.position[2] += particle.velocity[2] + sway * 0.7;
        particle.rgba[3] = runtime::fade_alpha(age, lifespan);
    }
}

/// The decay-burst part, attached to every block in `#minecraft:leaves`.
struct LeafPart;

#[mod_api::horizon_part]
impl BlockPart for LeafPart {
    /// Upstream hangs the decay bursts on `LeavesBlock.randomTick` removing
    /// the block; this hook is asked just before that tick, so a leaf the
    /// rules say is about to decay (distance 7, not persistent) queues the
    /// position for the client, which runs the leaf burst (binomial,
    /// in-block, tinted) and the snow burst, and the vanilla tick proceeds.
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let leaves = config().clone();
        let trials = runtime::decay_trials(&leaves);
        if trials == 0 {
            return Flow::Continue;
        }
        let Some(text) = level.state_string(event.state) else {
            return Flow::Continue;
        };
        let leaf = runtime::parse_leaf_state(&text);
        if !runtime::decay_burst(leaf.distance, leaf.persistent) {
            return Flow::Continue;
        }
        let pos = event.pos;
        if runtime::decay_snow_trials(&leaves) > 0 {
            // Upstream schedules the snow burst on the client with this
            // position; the client tick drains the queue and runs it there.
            queue_decay_snow([pos.x, pos.y, pos.z]);
        }
        // Upstream schedules the leaf burst in the same client task
        // (`spawnLeafParticles(count, true, ...)`): the client tick drains
        // this queue, reads the block colour and spawns inside the block.
        queue_decay_leaf([pos.x, pos.y, pos.z], text);
        Flow::Continue
    }
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, context: &RegistrationContext) {
        let _ = KEYS.set(Keys {
            regular: registrar.particle_key("fallingleaves:falling_leaf"),
            conifer: registrar.particle_key("fallingleaves:falling_leaf_conifer"),
            snow: registrar.particle_key("fallingleaves:falling_snow"),
        });
        registrar.block_part_tag(LEAVES_TAG, LeafPart);
        declare_settings(registrar, context);
    }

    /// The port's one config file: upstream's `fallingleaves.json`, as TOML in
    /// `config/fallingleaves-common.toml`. Common, not Client: the break and
    /// decay halves run on the server and read the same rates.
    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(mod_api::Config::new(
            MOD_ID,
            ConfigKind::Common,
            runtime::DEFAULT_CONFIG_TEXT,
        ));
    }

    /// The config file was read: parse it into the shared cell.
    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        apply_config(event.config);
    }

    /// The file changed on disk: adopt the new text live, as upstream's
    /// Cloth Config reload does.
    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        apply_config(event.config);
    }

    /// The falling motion for both custom types (one provider instance each).
    fn register_particle_providers(
        &self,
        _context: &RegistrationContext,
        event: &mut mod_api::RegisterParticleProvidersEvent<'_>,
    ) {
        let regular = FallingLeaf {
            kind: LeafKind::Regular,
        };
        let conifer = FallingLeaf {
            kind: LeafKind::Conifer,
        };
        event
            .providers
            .register("fallingleaves:falling_leaf".into(), Arc::new(regular));
        event.providers.register(
            "fallingleaves:falling_leaf_conifer".into(),
            Arc::new(conifer),
        );
        event
            .providers
            .register("fallingleaves:falling_snow".into(), Arc::new(FallingSnow));
    }

    /// Ambient shed: the client picked this block for a display tick. Upstream's
    /// radius gate runs first (nothing sheds within `startingSpawnRadius` of the
    /// player), then the leaf route (upstream's `animateTick` order), then the
    /// independent snowflake route. A state listed in `leafSpawners` joins the
    /// routes like a leaf (upstream's separate `BlockMixin`).
    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        if inside_spawn_radius(&*host, event.pos) {
            return;
        }
        let id = event.state.block().id(&*host);
        let spawner = is_spawner_state(&*host, event);
        ambient_leaf(host, event, &id, spawner);
        ambient_snow(host, event, &id, spawner);
    }

    /// `/fallingleaves tint <block-id>`: a block's average texture colour, the
    /// tint it is multiplied by at the player's position and the product, and
    /// `/fallingleaves chance <block-id>`: its ambient spawn chance before and
    /// after the decaying-leaf factor, both harness aids (upstream has no
    /// command). They run on the client, where
    /// `block_sprites`/`sprite_pixels`/`block_tint_color` are readable; the
    /// line is cancelled so the server's `fallingleaves` command never sees it.
    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        let line = event.command.trim();
        if let Some(block) = line.strip_prefix("fallingleaves tint ") {
            let block = block.trim();
            let reply = match host.block_state_id(block) {
                None => format!("fallingleaves tint {block} unknown"),
                Some(state) => match leaf_color(host, state) {
                    None => format!("fallingleaves tint {block} no-sprite"),
                    Some(color) => {
                        let pos = player_block(host);
                        let tint = leaf_tint(host, state, color, pos);
                        runtime::describe_tint(block, color.average, tint)
                    }
                },
            };
            let _ = host.chat_line(Text::literal(reply));
            return Flow::Cancel;
        }
        let Some(block) = line.strip_prefix("fallingleaves chance ") else {
            return Flow::Continue;
        };
        let block = block.trim();
        let leaves = config().clone();
        let reply = match host.block_state_id(block) {
            None => format!("fallingleaves chance {block} unknown"),
            Some(state) => {
                let id = state.block().id(&*host);
                let tagged = host
                    .block_in_tag(state.block(), LEAVES_TAG)
                    .unwrap_or(false);
                let base = runtime::leaf_plan(&leaves, &id, false, tagged).chance;
                let leafy = runtime::is_leaf_block(&id, tagged);
                let factor = runtime::decay_factor(&leaves, leafy);
                let chance = runtime::modified_chance(&leaves, base, leafy);
                runtime::describe_chance(&id, base, factor, chance)
            }
        };
        let _ = host.chat_line(Text::literal(reply));
        Flow::Cancel
    }

    /// The local player's predicted break removed the block `event.state` from
    /// `event.pos` on this client (`Block.destroy` right after the predicted
    /// removal): upstream's `AttackBlockCallback` hit bursts run here, on the
    /// breaking client, where the render and level reads they need exist. This
    /// is the exact moment; the block-state-change hook also hears server
    /// writes and placements.
    fn client_player_destroyed_block(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientPlayerDestroyedBlockEvent,
    ) {
        let leaves = config().clone();
        let Some(text) = host.block_state_string(event.state) else {
            return;
        };
        let name = event.state.block().id(&*host);
        let tagged = host
            .block_key(&name)
            .and_then(|key| host.block_in_tag(key, LEAVES_TAG))
            .unwrap_or(false);
        let leaf =
            runtime::is_leaf_block(&name, tagged) || leaves.leaf_settings_entry(&name).is_some();
        let sheds = leaf && runtime::breaking_enabled(&leaves, &name);
        let bursts = runtime::break_bursts(&leaves, sheds, tagged);
        if bursts.leaf {
            break_leaf(host, &leaves, event.pos, event.state);
        }
        if bursts.snow {
            break_snow(host, &leaves, event.pos);
        }
        record_last_break(&text, bursts);
    }

    /// Wind: once per client tick, read the current dimension and its weather
    /// and ease the wind vector, as upstream's `ParticleManager.tick` does.
    fn client_tick_pre(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPreEvent) {
        let leaves = config().clone();
        let dimension = host.dimension();
        let weather = host
            .level(dimension)
            .and_then(|level| level.weather(&*host))
            .unwrap_or((0.0, 0.0));
        let mut wind = wind_state();
        let vector = wind.tick(&leaves, dimension, weather);
        publish_wind(vector);
        decay_leaf_tick(host);
        decay_snow_tick(host);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event
            .commands
            .push(Command::op(SPAWNED_USAGE, SPAWNED_LEVEL));
        event
            .commands
            .push(Command::op(SPAWNED_CONIFER_USAGE, SPAWNED_LEVEL));
        event
            .commands
            .push(Command::op(SPAWNED_SNOW_USAGE, SPAWNED_LEVEL));
        event
            .commands
            .push(Command::op(CONFIG_USAGE, SPAWNED_LEVEL));
        event.commands.push(Command::op(WIND_USAGE, SPAWNED_LEVEL));
        event
            .commands
            .push(Command::op(WIND_COEFFICIENT_USAGE, SPAWNED_LEVEL));
        event
            .commands
            .push(Command::op(PARTICLE_COLOR_USAGE, SPAWNED_LEVEL));
        event
            .commands
            .push(Command::op(PARTICLE_COLOR_RESET_USAGE, SPAWNED_LEVEL));
        event
            .commands
            .push(Command::op(PARTICLE_SIZE_USAGE, SPAWNED_LEVEL));
        event
            .commands
            .push(Command::op(PARTICLE_MOTION_USAGE, SPAWNED_LEVEL));
        event
            .commands
            .push(Command::op(LAST_BREAK_USAGE, SPAWNED_LEVEL));
    }

    /// `/fallingleaves spawned`, `/fallingleaves spawned-conifer`,
    /// `/fallingleaves spawned-snow`, `/fallingleaves config`,
    /// `/fallingleaves wind` and `/fallingleaves wind-coefficient`: the parsed
    /// client-visible spawn counts, the live config, the wind vector and the
    /// last coefficient a leaf particle drew.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let literals: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        match literals.as_slice() {
            ["fallingleaves", "spawned"] => {
                let count = SPAWNED.load(Ordering::Relaxed);
                let _ = host
                    .commands()
                    .feedback(Text::literal(SpawnCounter::Regular.readout(count)));
                Flow::Cancel
            }
            ["fallingleaves", "spawned-conifer"] => {
                let count = SPAWNED_CONIFER.load(Ordering::Relaxed);
                let _ = host
                    .commands()
                    .feedback(Text::literal(SpawnCounter::Conifer.readout(count)));
                Flow::Cancel
            }
            ["fallingleaves", "spawned-snow"] => {
                let count = SPAWNED_SNOW.load(Ordering::Relaxed);
                let _ = host
                    .commands()
                    .feedback(Text::literal(format!("fallingleaves spawned-snow={count}")));
                Flow::Cancel
            }
            ["fallingleaves", "config"] => {
                let leaves = config().clone();
                let line = runtime::describe(&leaves);
                let _ = host
                    .commands()
                    .feedback(Text::literal(format!("fallingleaves config {line}")));
                Flow::Cancel
            }
            ["fallingleaves", "wind"] => {
                let wind = wind_vector();
                let line = format!("fallingleaves wind x={:.6} z={:.6}", wind[0], wind[1]);
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
            ["fallingleaves", "wind-coefficient"] => {
                let coefficient = f64::from_bits(LAST_WIND_COEFFICIENT.load(Ordering::Relaxed));
                let line = format!("fallingleaves wind-coefficient={coefficient:.6}");
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
            ["fallingleaves", "particle-color"] => {
                let line = leaf_color_line();
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
            // The colour legs need a known previous value, and every in-game
            // leaf route now carries a tinted colour: this harness aid sets the
            // stored colour back to white and prints it like the readout.
            ["fallingleaves", "particle-color-reset"] => {
                LEAF_RED.store(1.0f32.to_bits(), Ordering::Relaxed);
                LEAF_GREEN.store(1.0f32.to_bits(), Ordering::Relaxed);
                LEAF_BLUE.store(1.0f32.to_bits(), Ordering::Relaxed);
                let line = leaf_color_line();
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
            ["fallingleaves", "particle-size"] => {
                let size = f32::from_bits(LAST_LEAF_SIZE.load(Ordering::Relaxed));
                let line = format!("fallingleaves particle-size={size:.6}");
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
            // The last leaf particle tick's own dy/frame/alpha plus the
            // window's aggregates; the read starts a new window.
            ["fallingleaves", "particle-motion"] => {
                let line = {
                    let mut window = motion_window();
                    let line = window.describe();
                    *window = runtime::MotionWindow::new();
                    line
                };
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
            // The last exact break the hook heard: its state and planned
            // bursts; the read clears it.
            ["fallingleaves", "last-break"] => {
                let line = match last_break().take() {
                    Some((text, bursts)) => format!(
                        "fallingleaves last-break state={text} leaf={} snow={}",
                        u8::from(bursts.leaf),
                        u8::from(bursts.snow)
                    ),
                    None => "fallingleaves last-break none".to_owned(),
                };
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }

    /// The Options > Mods page edits the config file: the changed setting is
    /// kept by the game already, so read it, apply it to the shared cell and
    /// write the key back into the file (`config_files`), as upstream's Cloth
    /// Config screen saves its JSON. The file's reload poll then re-reads it.
    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        let Some(key) = config_key(event.key) else {
            return;
        };
        let Some(value) = read_setting(host, event.key) else {
            return;
        };
        let mut leaves = config().clone();
        runtime::set_config_value(&mut leaves, key, &value);
        *config() = leaves;
        persist_config(host, key, &value);
    }
}

/// The config file key a setting edits.
fn config_key(setting: &str) -> Option<&'static str> {
    Some(match setting {
        "enabled" => "enabled",
        "leaf_spawn_rate" => "leafSpawnRate",
        "conifer_leaf_spawn_rate" => "coniferLeafSpawnRate",
        "snowflake_spawn_rate" => "snowflakeSpawnRate",
        "drop_from_player_placed_blocks" => "dropFromPlayerPlacedBlocks",
        "leaves_on_block_hit" => "leavesOnBlockHit",
        "minimum_free_space_below" => "minimumFreeSpaceBelow",
        "max_decay_leaves" => "maxDecayLeaves",
        _ => return None,
    })
}

/// One setting's stored value, spelled as the config file spells it.
fn read_setting(host: &dyn ClientHost, key: &str) -> Option<String> {
    if let Some(value) = host.setting_f64(key) {
        return Some((value as i32).to_string());
    }
    host.setting_bool(key).map(|value| value.to_string())
}

/// Write one key into the config file through the mod's own file service.
/// A refused read or write leaves the file as it was; the in-memory config
/// already took the value, and the readout shows it.
fn persist_config(host: &mut dyn ClientHost, key: &str, value: &str) {
    let Ok(file) = ConfigPath::new(runtime::CONFIG_FILE) else {
        return;
    };
    let files = host.config_files();
    let Ok(text) = files.read(&file) else {
        return;
    };
    let Ok(text) = String::from_utf8(text) else {
        return;
    };
    let edited = runtime::update_config_text(&text, key, value);
    let _ = files.write(&file, edited.as_bytes());
}

/// The config text the game handed over, parsed into the shared cell.
fn apply_config(file: &ConfigFile) {
    if file.mod_id != MOD_ID {
        return;
    }
    *config() = runtime::parse_config(&file.text);
}

/// Register the Options > Mods settings: a toggle or a range per config key,
/// in upstream's bounds.
fn declare_settings(registrar: &mut dyn Registrar, context: &RegistrationContext) {
    let specs = [
        SettingSpec::toggle("enabled", "fallingleaves.config.enabled", true),
        SettingSpec::range(
            "leaf_spawn_rate",
            "fallingleaves.config.leaf_spawn_rate",
            0.0,
            20.0,
            1.0,
            10.0,
        ),
        SettingSpec::range(
            "conifer_leaf_spawn_rate",
            "fallingleaves.config.conifer_leaf_spawn_rate",
            0.0,
            20.0,
            1.0,
            0.0,
        ),
        SettingSpec::range(
            "snowflake_spawn_rate",
            "fallingleaves.config.snowflake_spawn_rate",
            0.0,
            40.0,
            1.0,
            15.0,
        ),
        SettingSpec::toggle(
            "drop_from_player_placed_blocks",
            "fallingleaves.config.drop_from_player_placed_blocks",
            true,
        ),
        SettingSpec::toggle(
            "leaves_on_block_hit",
            "fallingleaves.config.leaves_on_block_hit",
            true,
        ),
        SettingSpec::range(
            "minimum_free_space_below",
            "fallingleaves.config.minimum_free_space_below",
            1.0,
            20.0,
            1.0,
            1.0,
        ),
        SettingSpec::range(
            "max_decay_leaves",
            "fallingleaves.config.max_decay_leaves",
            0.0,
            30.0,
            1.0,
            9.0,
        ),
    ];
    for spec in specs {
        if let Err(error) = registrar.register_setting(spec) {
            context.refuse(&error.to_string());
        }
    }
}

/// Upstream `trySpawnLeafAndSnowParticle`'s radius gate: while the leaf block is
/// within `startingSpawnRadius` (Chebyshev, strict) of the player's block
/// position, neither leaves nor snowflakes shed. The local player and its
/// position are client reads; with no player the gate stays open, as upstream
/// only calls it from a player's display tick.
fn inside_spawn_radius(host: &dyn ClientHost, pos: [i32; 3]) -> bool {
    let leaves = config().clone();
    if leaves.starting_spawn_radius <= 0 {
        return false;
    }
    let Some(player) = host.local_player() else {
        return false;
    };
    let Some(at) = player.entity().position(host) else {
        return false;
    };
    let block = [
        at[0].floor() as i32,
        at[1].floor() as i32,
        at[2].floor() as i32,
    ];
    runtime::inside_spawn_radius(block, pos, leaves.starting_spawn_radius)
}

/// Whether the picked state is one of the configured `leafSpawners` entries
/// (`id[property=value,...]`). The state string is only read when the list is
/// not empty, so the default path pays nothing.
fn is_spawner_state(host: &dyn ClientHost, event: &BlockAnimateTickEvent<'_>) -> bool {
    let spawners = config().leaf_spawners.clone();
    if spawners.is_empty() {
        return false;
    }
    host.block_state_string(event.state)
        .is_some_and(|text| runtime::is_leaf_spawner(&runtime::parse_state_key(&text), &spawners))
}

/// The ambient leaf shed: fast exit for non-leaves (asked up to ~1,334 times
/// a tick); the persistent gate and the chance come from the pure rules. A
/// matched `leafSpawners` entry or a block in the `#minecraft:leaves` tag
/// lends a non-leaf block the kind its default entry gives it.
fn ambient_leaf(
    host: &mut dyn ClientHost,
    event: &mut BlockAnimateTickEvent<'_>,
    id: &str,
    spawner: bool,
) {
    let leaves = config().clone();
    if !runtime::spawn_allowed(&leaves) {
        return;
    }
    let tagged = host
        .block_key(id)
        .and_then(|key| host.block_in_tag(key, LEAVES_TAG))
        .unwrap_or(false);
    let plan = runtime::leaf_plan(&leaves, id, spawner, tagged);
    let kind = plan.kind;
    // Upstream multiplies a leaf's chance by `decaySpawnRateFactor` when the
    // block ticks randomly (`getModifiedSpawnChance`); every leaf block does.
    let leafy = runtime::is_leaf_block(id, tagged);
    let chance = runtime::modified_chance(&leaves, plan.chance, leafy);
    if kind == LeafKind::None || chance == 0.0 {
        return;
    }
    let persistent =
        leaf_state(host.block_state_string(event.state)).is_some_and(|leaf| leaf.persistent);
    if persistent && !runtime::persistent_leaves_shed(&leaves) {
        return;
    }
    if event.random.next_double() >= chance {
        return;
    }
    let pos = event.pos;
    let rx = f64::from(event.random.next_float());
    let rz = f64::from(event.random.next_float());
    let spawn_y = f64::from(pos[1]) - 0.1;
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    if !room_below(
        &*host,
        level,
        pos,
        f64::from(pos[0]) + rx,
        spawn_y,
        f64::from(pos[2]) + rz,
    ) {
        return;
    }
    let at = runtime::spawn_position(pos, rx, rz, true);
    if let Some(mut options) = options_for(kind) {
        // Upstream colours every leaf particle with its texture average times
        // the block tint at the particle's position (the spawn y-0.1 floors to
        // the block below, as upstream's BlockPos.ofFloored does).
        if let Some(color) = leaf_color(host, event.state) {
            let at_block = [
                at[0].floor() as i32,
                at[1].floor() as i32,
                at[2].floor() as i32,
            ];
            let tint = leaf_tint(host, event.state, color, at_block);
            let rgb = runtime::tinted_color(color.average, tint);
            options.color = [rgb[0], rgb[1], rgb[2], 1.0];
            remember_spawn_color(at, rgb);
        }
        if host.add_particle(&options, at, [0.0, 0.0, 0.0]) {
            count_leaf_spawn(kind, 1);
        }
    }
}

/// Whether a leaf position counts as snowy for a snow burst: a SNOW
/// villager-type biome (approximated by [`SNOWY_BIOME_TAG`]) or a snowy column
/// top (upstream's two sources; the summer override is absent at this version
/// because the Seasons compat is off).
fn snowy_at(host: &mut dyn ClientHost, pos: [i32; 3]) -> bool {
    let villager_snow = match host.level(host.dimension()) {
        Some(level) => match level.client_biome(&*host, pos) {
            Some(biome) => level.biome_in_tag(&*host, &biome, SNOWY_BIOME_TAG) == Some(true),
            None => false,
        },
        None => false,
    };
    let top_is_snow = !villager_snow && top_block_is_snow(host, pos);
    runtime::is_snowy(top_is_snow, villager_snow)
}

/// The ambient snowflake shed: upstream runs it on every leaf display tick,
/// independent of the leaf settings, rolls the snowflake chance, and only
/// spawns when the position is snowy. It shares the leaves' room probe, and a
/// matched `leafSpawners` entry qualifies too (upstream's snow route is inside
/// the shared spawn call).
fn ambient_snow(
    host: &mut dyn ClientHost,
    event: &mut BlockAnimateTickEvent<'_>,
    id: &str,
    spawner: bool,
) {
    let leaves = config().clone();
    if !runtime::spawn_allowed(&leaves) {
        return;
    }
    let tagged_leaf = host
        .block_key(id)
        .and_then(|key| host.block_in_tag(key, LEAVES_TAG))
        .unwrap_or(false);
    if !spawner
        && runtime::leaf_kind(id) == LeafKind::None
        && !tagged_leaf
        && leaves.leaf_settings_entry(id).is_none()
    {
        return;
    }
    if runtime::snowflake_chance(&leaves) == 0.0 {
        return;
    }
    if !runtime::should_spawn_snow(&leaves, event.random.next_double()) {
        return;
    }
    let pos = event.pos;
    if !snowy_at(host, pos) {
        return;
    }
    let rx = f64::from(event.random.next_float());
    let rz = f64::from(event.random.next_float());
    let spawn_y = f64::from(pos[1]) - 0.1;
    let (x, z) = (f64::from(pos[0]) + rx, f64::from(pos[2]) + rz);
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    if !room_below(&*host, level, pos, x, spawn_y, z) {
        return;
    }
    let Some(key) = keys().map(|keys| keys.snow) else {
        return;
    };
    if host.add_particle(
        &ParticleOptions::simple(key),
        [x, spawn_y, z],
        [0.0, 0.0, 0.0],
    ) {
        SPAWNED_SNOW.fetch_add(1, Ordering::Relaxed);
    }
}

/// The client half of upstream's decay leaf burst: drain the leaves a server
/// random tick queued and spawn upstream's binomial burst on the client level,
/// inside the block and carrying the state's texture-average tint. Upstream's
/// `LeafTickMixin.randomTick` schedules the same client task and
/// `spawnLeafParticles(count, true, ...)` draws three in-block fractions per
/// hit, while the particle factory resolves the colour at the spawn position.
fn decay_leaf_tick(host: &mut dyn ClientHost) {
    let queued: Vec<QueuedLeaf> = std::mem::take(&mut *decay_leaf_queue());
    if queued.is_empty() {
        return;
    }
    let leaves = config().clone();
    let trials = runtime::decay_trials(&leaves);
    if trials == 0 {
        return;
    }
    for (pos, text) in queued {
        let Some(state) = host.block_state_id(&text) else {
            continue;
        };
        let name = state.block().id(&*host);
        if !runtime::breaking_enabled(&leaves, &name) {
            continue;
        }
        let kind = server_kind(&leaves, &name);
        let Some(mut options) = options_for(kind) else {
            continue;
        };
        // Upstream's factory colours each particle with the block's average
        // texture colour times the tint at the block position.
        let mut colour = None;
        if let Some(resolved) = leaf_color(host, state) {
            let tint = leaf_tint(host, state, resolved, pos);
            colour = Some(runtime::tinted_color(resolved.average, tint));
        }
        if let Some(rgb) = colour {
            options.color = [rgb[0], rgb[1], rgb[2], 1.0];
        }
        // No host random is held across the hook: a position-seeded
        // xorshift64* stream supplies the coin flips and the in-block
        // fractions (the same shape as the snow burst).
        let mut seed = (pos[0] as u64).wrapping_mul(0x9E37_79B9)
            ^ (pos[1] as u64).wrapping_mul(0x85EB_CA6B)
            ^ (pos[2] as u64).wrapping_mul(0xC2B2_AE35)
            ^ SPAWNED.load(Ordering::Relaxed);
        let mut draw = || {
            seed ^= seed >> 12;
            seed ^= seed << 25;
            seed ^= seed >> 27;
            seed.wrapping_mul(0x2545_F491_4F6C_DD1D)
        };
        let draws: Vec<bool> = (0..trials).map(|_| (draw() >> 63) == 0).collect();
        let count = runtime::decay_leaf_burst(true, trials, &draws);
        for _ in 0..count {
            let fraction = |bits: u64| (bits >> 11) as f64 / (1u64 << 53) as f64;
            let rx = fraction(draw());
            let ry = fraction(draw());
            let rz = fraction(draw());
            let at = runtime::spawn_inside_block(pos, rx, ry, rz);
            if let Some(rgb) = colour {
                remember_spawn_color(at, rgb);
            }
            if host.add_particle(&options, at, [0.0, 0.0, 0.0]) {
                count_leaf_spawn(kind, 1);
            }
        }
    }
}

/// Upstream's hit leaf burst on the client: the binomial just below the
/// destroyed block, carrying the state's texture-average tint. Upstream's
/// `AttackBlockCallback` spawns it on the client with
/// `spawnLeafParticles(count, false, ...)`, whose factory resolves the colour
/// at the spawn position; the exact destroyed-block hook is that client moment.
fn break_leaf(host: &mut dyn ClientHost, leaves: &LeavesConfig, pos: [i32; 3], state: BlockState) {
    let name = state.block().id(&*host);
    let kind = server_kind(leaves, &name);
    let Some(mut options) = options_for(kind) else {
        return;
    };
    // Upstream's factory colours each particle with the block's average
    // texture colour times the tint at the block position.
    let mut colour = None;
    if let Some(resolved) = leaf_color(host, state) {
        let tint = leaf_tint(host, state, resolved, pos);
        colour = Some(runtime::tinted_color(resolved.average, tint));
    }
    if let Some(rgb) = colour {
        options.color = [rgb[0], rgb[1], rgb[2], 1.0];
    }
    // No host random is held across the hook: a position-seeded
    // xorshift64* stream supplies the coin flips and the in-block
    // fractions (the same shape as the decay burst).
    let mut seed = (pos[0] as u64).wrapping_mul(0x9E37_79B9)
        ^ (pos[1] as u64).wrapping_mul(0x85EB_CA6B)
        ^ (pos[2] as u64).wrapping_mul(0xC2B2_AE35)
        ^ SPAWNED.load(Ordering::Relaxed);
    let mut draw = || {
        seed ^= seed >> 12;
        seed ^= seed << 25;
        seed ^= seed >> 27;
        seed.wrapping_mul(0x2545_F491_4F6C_DD1D)
    };
    let draws: Vec<bool> = (0..runtime::BREAK_TRIALS)
        .map(|_| (draw() >> 63) == 0)
        .collect();
    let count = runtime::break_leaf_burst(&draws);
    for _ in 0..count {
        let fraction = |bits: u64| (bits >> 11) as f64 / (1u64 << 53) as f64;
        let rx = fraction(draw());
        let rz = fraction(draw());
        let at = runtime::spawn_position(pos, rx, rz, true);
        if let Some(rgb) = colour {
            remember_spawn_color(at, rgb);
        }
        if host.add_particle(&options, at, [0.0, 0.0, 0.0]) {
            count_leaf_spawn(kind, 1);
        }
    }
}

/// The client half of upstream's decay snow burst: drain the positions a
/// server random tick queued and spawn the in-block snowflakes on the client
/// level. Upstream's `LeafTickMixin.randomTick` schedules
/// `MinecraftClient.execute` from `LeavesBlock.randomTick`, reads the client
/// world's surface top and biome, rolls `2*maxDecayLeaves` coin flips and
/// spawns every hit inside the block (no room probe).
fn decay_snow_tick(host: &mut dyn ClientHost) {
    let queued: Vec<[i32; 3]> = std::mem::take(&mut *decay_snow_queue());
    if queued.is_empty() {
        return;
    }
    let leaves = config().clone();
    let trials = runtime::decay_snow_trials(&leaves);
    if trials == 0 {
        return;
    }
    let Some(key) = keys().map(|keys| keys.snow) else {
        return;
    };
    for pos in queued {
        let snowy = snowy_at(host, pos);
        // No host random is held across the hook: a position-seeded
        // xorshift64* stream supplies the coin flips and the in-block
        // fractions (the same shape as the leaf decay burst).
        let mut seed = (pos[0] as u64).wrapping_mul(0x9E37_79B9)
            ^ (pos[1] as u64).wrapping_mul(0x85EB_CA6B)
            ^ (pos[2] as u64).wrapping_mul(0xC2B2_AE35)
            ^ SPAWNED_SNOW.load(Ordering::Relaxed);
        let mut draw = || {
            seed ^= seed >> 12;
            seed ^= seed << 25;
            seed ^= seed >> 27;
            seed.wrapping_mul(0x2545_F491_4F6C_DD1D)
        };
        let draws: Vec<bool> = (0..trials).map(|_| (draw() >> 63) == 0).collect();
        let count = runtime::decay_snow_burst(snowy, trials, &draws);
        for _ in 0..count {
            let fraction = |bits: u64| (bits >> 11) as f64 / (1u64 << 53) as f64;
            let rx = fraction(draw());
            let ry = fraction(draw());
            let rz = fraction(draw());
            let at = runtime::spawn_inside_block(pos, rx, ry, rz);
            if host.add_particle(&ParticleOptions::simple(key), at, [0.0, 0.0, 0.0]) {
                SPAWNED_SNOW.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
}

/// Upstream's `hasRoomForLeafParticle` on the pin's client reads: no leaf
/// below (`LevelRef::block` + `block_in_tag`) and an empty probe column
/// (`LevelRef::has_collisions`, the same world-space walk as upstream's
/// `getBlockCollisions`).
fn room_below(host: &dyn Host, level: LevelRef, pos: [i32; 3], x: f64, y: f64, z: f64) -> bool {
    let below = [pos[0], pos[1] - 1, pos[2]];
    let leaf_below = level
        .block(host, below)
        .and_then(|block| host.block_in_tag(block, LEAVES_TAG))
        .unwrap_or(false);
    let leaves = config().clone();
    let probe = runtime::probe_box(x, y, z, runtime::probe_depth(&leaves));
    // An unreadable level/box refuses the spawn, as upstream has room only
    // when the walk finds no collision.
    let collided = level.has_collisions(host, probe).unwrap_or(true);
    runtime::has_room(leaf_below, collided)
}

/// Whether the column's top block is snow: the WORLD_SURFACE heightmap's
/// first free Y minus one, as `SurfaceColumn` gives it (upstream's
/// `getHeightmapPos(Heightmap.Types.WORLD_SURFACE, pos).below()`).
fn top_block_is_snow(host: &mut dyn ClientHost, pos: [i32; 3]) -> bool {
    let Ok(columns) = host.client_surface_columns(&[(pos[0], pos[2])], Heightmap::WorldSurface)
    else {
        return false;
    };
    let Some(Some(column)) = columns.into_iter().next() else {
        return false;
    };
    runtime::is_snowy_top(&column.block.block().id(&*host))
}

/// Upstream's hit snow burst on the client: six-trial binomial snowflakes just
/// below the destroyed block, outside it through the room probe, only when the
/// position is snowy. Upstream's `AttackBlockCallback` runs on the client,
/// where the surface and biome reads exist; the exact destroyed-block hook is
/// that client moment.
fn break_snow(host: &mut dyn ClientHost, leaves: &LeavesConfig, pos: [i32; 3]) {
    let trials = runtime::hit_snow_trials(leaves);
    if trials == 0 {
        return;
    }
    let Some(key) = keys().map(|keys| keys.snow) else {
        return;
    };
    let options = ParticleOptions::simple(key);
    let snowy = snowy_at(host, pos);
    // No host random is held across the hook: a position-seeded
    // xorshift64* stream supplies the trials and the spawn fractions (the
    // same shape as the decay snow burst).
    let mut seed = (pos[0] as u64).wrapping_mul(0x9E37_79B9)
        ^ (pos[1] as u64).wrapping_mul(0x85EB_CA6B)
        ^ (pos[2] as u64).wrapping_mul(0xC2B2_AE35)
        ^ SPAWNED_SNOW.load(Ordering::Relaxed);
    let mut draw = || {
        seed ^= seed >> 12;
        seed ^= seed << 25;
        seed ^= seed >> 27;
        seed.wrapping_mul(0x2545_F491_4F6C_DD1D)
    };
    let draws: Vec<bool> = (0..trials).map(|_| (draw() >> 63) == 0).collect();
    let count = runtime::hit_snow_burst(snowy, &draws);
    for _ in 0..count {
        let rx = (draw() >> 11) as f64 / (1u64 << 53) as f64;
        let rz = (draw() >> 11) as f64 / (1u64 << 53) as f64;
        let at = runtime::spawn_position(pos, rx, rz, true);
        let room = match host.level(host.dimension()) {
            Some(level) => room_below(&*host, level, pos, at[0], at[1], at[2]),
            None => false,
        };
        if !room {
            continue;
        }
        if host.add_particle(&options, at, [0.0, 0.0, 0.0]) {
            SPAWNED_SNOW.fetch_add(1, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_readout_is_operator_only() {
        assert_eq!(SPAWNED_LEVEL, 2);
    }

    #[test]
    fn conifer_default_is_fast_exited() {
        let leaves = LeavesConfig::default();
        assert_eq!(runtime::leaf_chance(&leaves, LeafKind::Conifer), 0.0);
        assert!(runtime::leaf_chance(&leaves, LeafKind::Regular) > 0.0);
    }

    #[test]
    fn the_server_kind_follows_a_leaf_settings_entry() {
        let mut leaves = LeavesConfig::default();
        assert_eq!(
            server_kind(&leaves, "minecraft:spruce_leaves"),
            LeafKind::Conifer
        );
        assert_eq!(
            server_kind(&leaves, "minecraft:oak_leaves"),
            LeafKind::Regular
        );
        leaves.leaf_settings = runtime::parse_leaf_settings(
            "[{ id = \"minecraft:oak_leaves\", isConiferBlock = true }]",
        );
        assert_eq!(
            server_kind(&leaves, "minecraft:oak_leaves"),
            LeafKind::Conifer,
            "an entry can mark any block conifer"
        );
        leaves.leaf_settings = runtime::parse_leaf_settings(
            "[{ id = \"minecraft:spruce_leaves\", isConiferBlock = false }]",
        );
        assert_eq!(
            server_kind(&leaves, "minecraft:spruce_leaves"),
            LeafKind::Regular,
            "an entry can un-mark the vanilla conifer"
        );
    }

    #[test]
    fn the_averaged_face_is_the_down_side_first_then_the_particle_sprite() {
        let sprite = SpriteRef {
            array: 0,
            layer: 3,
            animated: false,
            cutout: true,
        };
        let face = mod_api::FaceSprite {
            sprite,
            texture: "block/oak_leaves".to_owned(),
            rect: [0.0, 0.0, 1.0, 1.0],
            inset: 0.0,
            uv: [0.0, 0.0, 1.0, 0.0, 0.0, 1.0],
            tint: None,
            tint_index: 0,
            translucent: true,
        };
        let mut sprites = BlockSprites {
            sides: std::array::from_fn(|_| Vec::new()),
            particle: Some(sprite),
            cube: false,
        };
        sprites.sides[0].push(face);
        assert_eq!(leaf_face(&sprites), Some((sprite, true)));
        sprites.sides[0][0].tint_index = -1;
        assert_eq!(leaf_face(&sprites), Some((sprite, false)));
        sprites.sides[0].clear();
        assert_eq!(
            leaf_face(&sprites),
            Some((sprite, true)),
            "the particle fallback always takes the tint"
        );
        sprites.particle = None;
        assert_eq!(leaf_face(&sprites), None);
    }
}
