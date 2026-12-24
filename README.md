# Falling Leaves (Horizon port, slices 1-22)

A clean-room Rust port of Falling Leaves 1.17.1+1.21.1
(Fourmisain/fallingleaves, MIT) to Horizon 26.3 at pin `c666da0`.
Client-side falling-leaf and snowflake particles shed by leaf blocks:
ambient display-tick shed with upstream default chances (regular leaf
rate 10 -> 0.01333/pick, spruce conifer 0, jungle 0; player-placed
persistent leaves shed unless `dropFromPlayerPlacedBlocks` is false), a
decay burst when a distance-7 leaf decays, and a burst when a leaf is mined.
A spawn needs upstream's free column below it (`hasRoomForLeafParticle`):
no leaf block below and no collision shape in the 0.2-wide probe. Particles
drift down with sway and fade over 200 ticks.

Snowflakes are shed independently of the leaf settings at upstream's
default snowflake chance (rate 15 -> 0.02) when the position is snowy: a snowy biome
(upstream's SNOW villager type, approximated by the
`#minecraft:spawns_snow_foxes` biome tag) or a snow layer, snow block or
powder snow at the column top. A mined leaf also bursts snow on the
client (binomial over 6 trials, each flake through the same room probe,
from the exact client predicted-break hook) when its position is
snowy. A decaying leaf's bursts run where upstream schedules them - on
the client: the server random tick hands the leaf position and state to
the client tick, which rolls `2*maxDecayLeaves` snowflakes (independent of
the snowflake chance) inside the block when the position is snowy, and
`maxDecayLeaves` leaves (when the block's entry allows breaking leaves),
each spawned inside the block and coloured with the block's tinted
texture colour.

Settings live in `config/fallingleaves-common.toml`, with upstream
1.17.1's keys and defaults (spawn rates, burst sizes, probe depth, and
the master switch); the game writes the file when it is missing and
reloads edits within a second. The same settings appear on the mod's
page in Options > Mods, and a change there is written back to the
file.

`startingSpawnRadius` (default 0) suppresses the ambient shed while a
leaf block is within that Chebyshev distance of the player's block
position, exactly as upstream's `getMaximumDistance` compares it; a
block exactly at the radius still sheds.

`leafSpawners` lists extra block states that shed like leaves even
when they are not leaf blocks, each written as `id` or
`id[property=value,...]` (for example `minecraft:bamboo[leaves=large]`).
A listed state matches on its block id and on every property the entry
names; a property the state does not carry is skipped, as upstream's
mixin does. The block keeps its own per-block spawn factor, so a leaf
with a zero factor (jungle) still sheds nothing, while an ordinary block
gets the regular leaf chance.

A block in the `#minecraft:leaves` tag is a leaf even when its id is not one of
the vanilla leaf ids: it sheds the regular leaf particle at the regular base
chance, as upstream's `isLeafBlock(block, true)` and its default factor 1.0
give a modded block. A zero-factor leaf (jungle) still never sheds, and a
`leafSettings` entry still overrides the tag.

`leafSettings` overrides those per-block defaults, as upstream's
`LeafSettingsEntry` map does. Each entry names a block id and may set
`spawnRateFactor` (multiplies the base chance), `isConiferBlock` (sheds
the conifer particle and uses the conifer base chance) and
`spawnBreakingLeaves` (whether the decay and hit bursts spawn leaves):

```toml
leafSettings = [{ id = "minecraft:jungle_leaves", spawnRateFactor = 1.0, isConiferBlock = false, spawnBreakingLeaves = true }]
```

A field left out keeps upstream's default for that block (factor 1.0,
except jungle 0.0; the block's own kind; breaking leaves on), and a
block with no entry behaves exactly as before.

A leaf block's ambient spawn chance is multiplied by
`decaySpawnRateFactor` (default 2.6), upstream's
`LeafUtil.getModifiedSpawnChance`: decaying leaves tick randomly, so they
shed sooner. The factor is skipped when it is exactly 1.0, and it never
applies to a block that is not a leaf (a `leafSpawners` entry on stone
keeps its plain chance).

`registerParticles` (default true) is the particle-type registration
switch: upstream registers its falling-leaf and snowflake types only when
it is true, so with it false nothing can appear. The providers register
before the config loads in Horizon, so the port refuses every spawn route
(leaf and snowflake) while it is false instead.

The wind runs on the client tick and follows the dimension and its
weather: the vector is `0,0` in a `windlessDimensions` entry (The
Nether and The End by default) and when `windEnabled` is false, and
otherwise eases into a smoothly varying x/z vector that pulls every
particle's horizontal velocity toward it. Each leaf particle draws its
own coefficient (`0.6 + nextFloat() * 0.4`, as upstream's
`FallingLeafParticle` does) and keeps it for its life, so the wind pulls
different particles differently. Wind moves particles; it never gates
their spawn.

Leaf particles are coloured the way upstream colours them: the average
colour of the leaf texture's opaque pixels, multiplied by the block's
tint colour at the particle's position (foliage tint for leaves). A
particle from an oak canopy in The End therefore carries the oak
texture average times the End foliage tint. The tint is computed on the
client for the ambient shed, for the decay burst and for the break bursts:
the exact client predicted-break hook (`client_player_destroyed_block`)
runs them where the render reads exist.

Each leaf particle is drawn at the `leafSize` scale (the setting over 50),
multiplied by 1.5 for half of them, as upstream's `FallingLeafParticle`
jitters its `quadSize`. The draw is per particle and kept for its life.

Each leaf kind cycles its own sprite set, as upstream's two particle types
do: five frames for the regular kind and three for the conifer kind (its
carried set has three textures), so a conifer particle never draws frame 3
or 4.

Readout (harness aid, not upstream): `/fallingleaves spawned`,
`/fallingleaves spawned-conifer`, `/fallingleaves spawned-snow`,
`/fallingleaves config`,
`/fallingleaves wind`, `/fallingleaves wind-coefficient`,
`/fallingleaves particle-color`,
`/fallingleaves particle-color-reset` (sets the stored colour back to
white; a harness aid),
`/fallingleaves particle-size` and `/fallingleaves particle-motion` report
how many particles the mod has submitted, the live config, the live wind
vector, the last drawn wind coefficient, the colour and the size the last
leaf particle carried, and the
motion window: each leaf tick's own vertical move, frame and alpha plus the
window's dy range, frames seen, oldest age and alpha range before and inside
the fade (a read starts a new window). `/fallingleaves last-break` reports the
last exact client break's state and the bursts it planned (the read clears
it). The leaf counters are kind-tagged:
`spawned` counts regular-kind leaves and `spawned-conifer` the conifer kind
(spruce, the `fallingleaves:falling_leaf_conifer` particle), so a spruce
canopy at `coniferLeafSpawnRate` 20 grows only the conifer readout.
`/fallingleaves tint <block-id>` (a
client command) prints a block's averaged texture colour, the tint it is
multiplied by at the player's position, and the product, and
`/fallingleaves chance <block-id>` prints a block's base spawn chance, the
decaying-leaf factor and the final chance.

Not yet ported: cherry petal rate and seasons. See `notes.md`
for the full gate record, coverage table and deviations.

Licence: MIT (see `LICENSE`). The particle textures are the upstream
mod's, carried under its MIT licence (1,444 jar-derived bytes; see
`notes.md`).
