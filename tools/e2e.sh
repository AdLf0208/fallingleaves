#!/usr/bin/env bash
# In-game check for Falling Leaves slices 1-20 (flat SDK package, pin ee172b7):
# leaf blocks shed falling-leaf and snow particles, the config file and
# settings page drive every rate, the wind vector follows the dimension
# and its weather, and each leaf particle carries the texture-average
# colour multiplied by the block tint.
#
# Evidence form (gate-stated): parsed, not pixels. The mod counts its own
# particles in the client `client_particle_added` hook; the readout command
# `/fallingleaves spawned` (player chat, because native commands bypass
# `ctl command`) reports that count, and every assertion below parses it.
# A screenshot is taken inside the same run after the ambient leg and
# read-opened by the agent; it is corroboration only, never the assertion.
#
# Legs (The End, offscreen creative, seeded scratch world):
#   0. baseline: no leaves anywhere near the player; count C0.
#   1. differential: a stone canopy overhead sheds nothing (count stays C0).
#   2. ambient: an oak-leaf canopy overhead (persistent=false) sheds
#      particles (count grows). Screenshot taken here.
#   2b. room: a solid stone floor directly under the canopy fills the probe
#      column, so no particle may shed (count unchanged; upstream
#      hasRoomForLeafParticle). The old collision approximation compared
#      block-local boxes with a world y and never blocked above y=1.
#   2c. snow: a snow block on top of the canopy makes the column's surface
#      snow, so the snowflake roll sheds (snow count grows). Screenshot here.
#   2d. snow differential: without the snow block the same canopy sheds no
#      snowflakes (snow count unchanged; the End biome is not a SNOW villager
#      biome either).
#   2e. snow break: a snow block over a mined oak leaf makes the column top
#      snowy, so the hit snow burst (binomial over 6) grows the snow count.
#      Both hit bursts run on the client from the predicted break's queue.
#   2e2. queue differential: a server write removes the same snow-topped leaf
#      without a predicted player break, so the snow count stays flat - the
#      burst follows the queue, not the leaf's disappearance.
#   2f. snow-break differential: the same mined leaf with no snow above sheds
#      no snowflakes (snow count unchanged).
#   2g. config: snowflakeSpawnRate = 0 (written into the registered config
#      file and reloaded live) keeps the snow count flat under the snow-topped
#      canopy; 2h. snowflakeSpawnRate = 30 makes the same window grow it;
#      2i. enabled = false keeps both routes flat, enabled = true restores it.
#      2t. registerParticles = false refuses every spawn route: the leaf and
#      the snow counters stay flat under the same canopy; 2u. restoring true
#      makes both grow again. Random ticks are frozen over both windows.
#   2j. radius: startingSpawnRadius = 23 (with a high leafSpawnRate) keeps the
#      canopy over the player flat; 2k. the player tp'd 30 blocks away makes
#      the same canopy shed again (Chebyshev distance >= 23). Both are
#      restored afterwards.
#   2l. leafSpawners: a stone canopy listed in leafSpawners sheds (upstream's
#      BlockMixin treats a listed state as a leaf spawner even when it is not
#      a leaf block); 2m. the listed properties select the state (an
#      oak_slab[type=top] canopy listed as type=top sheds); 2n. a property
#      mismatch refuses it (the same canopy listed as type=bottom stays flat);
#      2o. a zero-factor leaf stays silent (jungle listed as a spawner stays
#      flat: upstream's per-block factor still multiplies the chance). The
#      list is cleared afterwards.
#   2p. conifer: a spruce canopy at coniferLeafSpawnRate = 20 grows
#      /fallingleaves spawned-conifer while /fallingleaves spawned stays
#      flat (the kind-tagged counters are apart); 2q. the same canopy at
#      coniferLeafSpawnRate = 0 grows neither.
#   2r. leafSettings: a per-block entry for jungle at factor 1.0 makes the
#      zero-factor canopy shed (the readout prints the entry); 2r2. without
#      the entry the same canopy stays flat again; 2s. an entry marking oak
#      conifer grows /fallingleaves spawned-conifer at coniferLeafSpawnRate
#      20 while the regular count stays flat.
#   3. decay: one isolated oak_leaves[distance=7,persistent=false] decays
#      under a fast random tick; the block is gone and the count grew.
#   3b. decay snow: a snow-topped decaying leaf bursts snowflakes into the snow
#      count (the client runs upstream's 2*maxDecayLeaves binomial against the
#      client world's surface top; snowflakeSpawnRate = 0 isolates it from the
#      ambient roll); 3c. the same leaf with no snow above stays flat.
#   3d. decay leaf tint: with the ambient leaf roll off (leafSpawnRate = 0, so
#      only the burst can spawn a leaf particle) a mined leaf sets the previous
#      colour white (its break burst is still server-sent without a colour);
#      a distance-7 leaf that decays under a fast random tick turns it into the
#      oak texture average times the End foliage tint (0.250656,0.370200,
#      0.170801, the constant leg 8d asserts), spawned inside the block; the
#      same leaf with random ticks frozen keeps the previous colour.
#   4. break: the player mines an oak_leaves block; the count grew. 4b. an
#      entry with spawnBreakingLeaves = false keeps the same mine flat, and
#      the cleared entry bursts it (differential). 4c. the mined leaf's burst
#      carries the tinted texture colour (it runs on the client now, where the
#      render reads exist); 4c2. a placed leaf that is not mined keeps the
#      previous colour (differential). 4d. break binomial: 40 mined persistent
#      oak leaves in the isolation above; upstream's hit burst is a plain
#      binomial over 3 trials, so at least one break sheds nothing (the zero
#      roll) while every break sheds at most 3 and the window total stays in
#      0..=120.
#   5. persistent excluded: dropFromPlayerPlacedBlocks = false keeps a
#      persistent canopy flat; 5b. the default true makes it shed.
#   6. Options > Mods: the native settings page lists the config's settings;
#      toggling enabled writes both the settings file and the config file
#      back (config_files) and the config readout follows.
#   7. wind: The End (a default windlessDimensions entry) reads x=0 z=0 over
#      200 ticks while its canopy keeps shedding; 7b. windEnabled = false
#      reads zero in the Overworld while its canopy keeps shedding; 7c.
#      windEnabled = true makes the Overworld vector nonzero and changing
#      over 200 ticks. The canopy count grows in all three: wind moves
#      particles, it does not gate them. 7d. the per-particle wind
#      coefficient: 30 samples over the windy shed window all lie within
#      upstream's 0.6..1.0 draw range and at least two distinct values appear
#      (each particle draws its own, not the old constant 0.8).
#   8a. tint: /fallingleaves tint minecraft:oak_leaves reads the oak
#      texture's opaque-pixel average, the End foliage tint and their
#      product (exact constants computed from the vanilla texture and
#      colormap); 8b. minecraft:stone reads the neutral white tint and its
#      average as the colour; 8c. an unknown id prints "unknown"; 8d. the
#      oak canopy's spawned particle carries that tinted colour, read back
#      from the particle itself.
#   8e/8f. chance: /fallingleaves chance <block-id> prints a block's base
#      chance, the decaying-leaf factor and the final chance: at
#      decaySpawnRateFactor = 1.0 the final equals the base, at 2.6 it is
#      exactly 2.6 x base; the canopy still sheds at both values.
#   9a. size: over the shed window /fallingleaves particle-size reports the
#      size each new leaf particle carried: half the particles draw the
#      configured scale (0.100000 at leafSize 5) and half 1.5x it
#      (0.150000); 9b. leafSize = 10 scales both to 0.200000/0.300000.
#   11. modded leaf ids: a scratch content dev-mod declares two blocks on the
#      oak_leaves template, only one in #minecraft:leaves. The tagged block's
#      canopy sheds (it is on no vanilla leaf list; the tag is what makes it a
#      leaf) while its untagged twin of the same shape stays flat, and the
#      chance readout shows the tagged plan's regular base against the twin's
#      zero. (Content loads once per launch at this pin, so the untagged twin
#      stands in for removing the block from the tag; a relaunch would prove
#      the same negative.)
#   10a. motion: /fallingleaves particle-motion prints the leaf particle
#      ticks since the previous read (each tick's own dy, frame and alpha,
#      plus the window's dy range, frames seen, oldest age and the alpha
#      range before/inside the fade): over a 210-tick window every dy is
#      negative (gravity), the frames cover 0..4 ((age / 10) % 5), the kind is
#      regular, the alpha is 1 before the fade and below it inside, and no age
#      passes the lifetime; 10b. with the canopy cleared, a later 220-tick
#      window records nothing (every particle expired at its lifetime); 10c.
#      a spruce-only canopy (conifer rate 20, regular 0) over a 210-tick
#      window reports kind=conifer and frames only from the three-texture set
#      (0,1,2 - never 3 or 4).
# SELFTEST=1 inverts legs 2, 2b, 2c, 2d, 2e, 2f, 2g, 2h, 2i, 2j, 2k, 2l, 2m,
# 2n, 2o, 2p, 2q, 2r, 2r2, 2s, 2t, 2u, 3b, 3c, 3d (and its differential), 4c (and its differential), 4d (the zero roll), the two wind zero reads (7, 7b), the wind coefficient range
# (7d), the two tint reads (8b, 8d), the two chance reads (8e),
# the two size reads (9a, 9b), the two motion reads (10a: dy negative, alpha
# faded, the regular frames complete), the conifer frame read (10c: no frame
# past its set) and leg 11's four reads (the tagged/twin chance and shed/flat)
# (the count must NOT have grown where the default grows it and MUST have
# grown where it stays flat; a zero wind read must have been nonzero; the
# stone tint must have been a colour): every inversion is expected to fail on
# this package, is counted, and the run exits 1.
#
# GAME must be a launcher native build carrying this package (template
# native-build recipe); CTL defaults to the shared pin pair's ctl.
set -uo pipefail
trap 'echo "EXIT:$?"' EXIT

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
CTL=${CTL:-$CLONE/ports/_shared/bin/horizon-ee172b7/horizon-ctl}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.4.1}}
SOCK=${SOCK:-/tmp/opencode/fallingleaves-e2e.sock}
SELFTEST=${SELFTEST:-0}
INVERSIONS=0
SHOT_DIR=${SHOT_DIR:-/tmp/opencode/fallingleaves-shots}
WORLD=FallingLeavesE2E

fail() { echo "FAIL: $*" >&2; exit 1; }
say() { echo "== $* =="; }

command -v jq >/dev/null || fail "missing jq (every assertion parses a ctl reply)"
[ -x "$CTL" ] || fail "missing horizon-ctl: $CTL"
[ -n "$GAME" ] && [ -x "$GAME" ] || fail "set GAME to a native build carrying ports/fallingleaves"
[ -d "$RES/assets" ] || fail "missing prepared resources: $RES"

SCRATCH=$(mktemp -d "${E2E_TMP:-/tmp/opencode}"/fallingleaves-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$SCRATCH/game" "$(dirname "$SOCK")" "$SHOT_DIR"
rm -f "$SOCK"
cd "$SCRATCH"

# A scratch content dev-mod for the modded-leaf legs: two blocks on the vanilla
# oak_leaves template, only one of them added to #minecraft:leaves, so the tag
# is the only difference between the two canopies (and their ids are on no
# vanilla leaf list).
CONTENT=$SCRATCH/content
mkdir -p "$CONTENT/data/flprobe/horizon/block" "$CONTENT/data/minecraft/tags/block"
cat > "$CONTENT/horizon-mod.toml" <<'EOF'
id = "flprobe"
name = "Falling Leaves probe blocks"
version = "0.1.0"
description = "A tagged and an untagged leaf for the fallingleaves e2e"
authors = ["fallingleaves e2e"]
license = "MIT"
api = "0.2"
side = "both"
capabilities = ["registries"]
EOF
for probe in tagged_leaves plain_leaves; do
    cat > "$CONTENT/data/flprobe/horizon/block/$probe.json" <<'EOF'
{ "template": "minecraft:oak_leaves", "item": false }
EOF
done
cat > "$CONTENT/data/minecraft/tags/block/leaves.json" <<'EOF'
{ "values": ["flprobe:tagged_leaves"] }
EOF

ctl() { "$CTL" --socket "$SOCK" "$@"; }

say "launch offscreen creative seeded world"
ctl launch --game "$GAME" --world "$WORLD" --seed 20261105 --creative --offscreen --wait \
    --resources "$RES" --dev-mod "$CONTENT" >/dev/null || fail "launch failed"
ctl state | tee /dev/stderr >&2 | head -c 400 >&2; echo >&2

# Run the scenario in The End: it has no wild leaf blocks at all, so no
# ambient pick within 32 blocks can shed except ours (the Overworld spawn
# kept leaking wild-canopy spawns into the differentials).
ctl command "execute in minecraft:the_end run tp 100.5 72 0.5" >/dev/null
ctl wait 20 >/dev/null
DIM=$(ctl state | jq -r '.dimension')
echo "dimension after tp: $DIM"
PX=100
PZ=0
PY=$(ctl state | jq -r '.player.position[1] | floor')
say "player at $PX $PY $PZ in $DIM"
FY=$((PY - 1))

# Flat end-stone floor 25x25 under the player, then stand on it.
ctl command "fill $((PX-12)) $FY $((PZ-12)) $((PX+12)) $FY $((PZ+12)) minecraft:end_stone" >/dev/null
ctl tp "$PX.5" "$((FY+1)).0" "$PZ.5" >/dev/null
ctl wait 10 >/dev/null

spawned() {
  ctl chat "/fallingleaves spawned" >/dev/null
  ctl wait 3 >/dev/null
  # The chat buffer is newest-first: the first match is the newest readout.
  ctl messages 8 | jq -r '.chat[]' | grep -m1 -oE 'fallingleaves spawned=[0-9]+' | grep -oE '[0-9]+$' || echo ""
}

spawned_snow() {
  ctl chat "/fallingleaves spawned-snow" >/dev/null
  ctl wait 3 >/dev/null
  ctl messages 8 | jq -r '.chat[]' | grep -m1 -oE 'fallingleaves spawned-snow=[0-9]+' | grep -oE '[0-9]+$' || echo ""
}

# The conifer-kind leaf count: /fallingleaves spawned-conifer (newest line).
spawned_conifer() {
  ctl chat "/fallingleaves spawned-conifer" >/dev/null
  ctl wait 3 >/dev/null
  ctl messages 8 | jq -r '.chat[]' | grep -m1 -oE 'fallingleaves spawned-conifer=[0-9]+' | grep -oE '[0-9]+$' || echo ""
}

# The live wind vector as /fallingleaves wind prints it (newest chat line):
# "x=<f32> z=<f32>", six decimals.
wind_readout() {
  ctl chat "/fallingleaves wind" >/dev/null
  ctl wait 3 >/dev/null
  ctl messages 8 | jq -r '.chat[]' | grep -m1 -oE 'fallingleaves wind x=-?[0-9]+\.[0-9]+ z=-?[0-9]+\.[0-9]+' | sed 's/^fallingleaves wind //' || echo ""
}

# The wind coefficient the last leaf particle drew, as
# /fallingleaves wind-coefficient prints it (newest chat line): one float.
wind_coefficient_readout() {
  ctl chat "/fallingleaves wind-coefficient" >/dev/null
  ctl wait 3 >/dev/null
  ctl messages 8 | jq -r '.chat[]' | grep -m1 -oE 'fallingleaves wind-coefficient=[0-9]+\.[0-9]+' | cut -d= -f2 || echo ""
}

# The live /fallingleaves tint readout for a block id (newest chat line):
# "fallingleaves tint <id> avg=r,g,b tint=0xrrggbb color=r,g,b" or
# "... <id> unknown" for an id the game does not know.
tint_readout() { # block-id
  ctl chat "/fallingleaves tint $1" >/dev/null
  ctl wait 3 >/dev/null
  ctl messages 8 | jq -r '.chat[]' | grep -m1 -oE "fallingleaves tint $1 .*" || true
}

# The live /fallingleaves chance readout for a block id (newest chat line):
# "fallingleaves chance <id> base=<f> factor=<f> chance=<f>" or
# "... <id> unknown" for an id the game does not know.
chance_readout() { # block-id
  ctl chat "/fallingleaves chance $1" >/dev/null
  ctl wait 3 >/dev/null
  ctl messages 8 | jq -r '.chat[]' | grep -m1 -oE "fallingleaves chance $1 .*" || true
}

# The colour the last spawn-tick leaf particle carried, as its provider read it
# from the particle itself: "r,g,b", six decimals. The raw line is logged too.
particle_color_readout() {
  ctl chat "/fallingleaves particle-color" >/dev/null
  ctl wait 3 >/dev/null
  local line
  line=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 'fallingleaves particle-color' || true)
  echo "$line" >&2
  sed -n 's/^.*fallingleaves particle-color=\([0-9.]*,[0-9.]*,[0-9.]*\).*$/\1/p' <<<"$line"
}

# Set the stored last colour back to white (a harness aid): every colour leg
# needs a known previous value, and every in-game leaf route now carries a
# tinted colour, so a mined leaf can no longer serve as the white setter.
particle_color_reset() {
  ctl chat "/fallingleaves particle-color-reset" >/dev/null
  ctl wait 3 >/dev/null
  local line
  line=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 'fallingleaves particle-color' || true)
  echo "$line" >&2
  sed -n 's/^.*fallingleaves particle-color=\([0-9.]*,[0-9.]*,[0-9.]*\).*$/\1/p' <<<"$line"
}

# The last exact client break the hook heard, as /fallingleaves last-break
# prints it ("state=<state> leaf=<0|1> snow=<0|1>", or "none"): the read clears it.
last_break_readout() {
  ctl chat "/fallingleaves last-break" >/dev/null
  ctl wait 3 >/dev/null
  local line
  line=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 'fallingleaves last-break' || true)
  echo "$line" >&2
  sed -n 's/^.*fallingleaves last-break //p' <<<"$line"
}

# The size the last spawned leaf particle carried: one decimal number, six
# decimals. The raw line is logged too.
particle_size_readout() {
  ctl chat "/fallingleaves particle-size" >/dev/null
  ctl wait 3 >/dev/null
  local line
  line=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 'fallingleaves particle-size' || true)
  echo "$line" >&2
  sed -n 's/^.*fallingleaves particle-size=\([0-9.]*\).*$/\1/p' <<<"$line"
}

# The motion window since the previous read, as /fallingleaves
# particle-motion prints it: the last leaf tick's dy/frame/alpha/age/lifetime
# then samples/dy-min/dy-max/frames/max-age/alpha-pre-fade-min/alpha-fade-min.
# Every call starts a new window.
particle_motion_readout() {
  ctl chat "/fallingleaves particle-motion" >/dev/null
  ctl wait 3 >/dev/null
  local line
  line=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 'fallingleaves particle-motion' || true)
  echo "$line" >&2
  printf '%s\n' "$line"
}

# field <line> <name>: the value after " <name>=" up to the next space.
field() { sed -n "s/.*[ ]$2=\([^ ]*\).*/\1/p" <<<"$1"; }

# close <got> <want> <tolerance>: one number within tolerance.
close() { awk -v g="$1" -v w="$2" -v t="$3" 'BEGIN { d = g - w; if (d < 0) d = -d; exit !(d <= t) }'; }

# below <number> <bound>: one number strictly below a bound.
below() { awk -v v="$1" -v b="$2" 'BEGIN { exit !(v < b) }'; }

# close_rgb <r,g,b> <r,g,b> <tolerance>: three numbers each within tolerance.
close_rgb() {
  local gr gg gb wr wg wb
  IFS=, read -r gr gg gb <<<"$1"
  IFS=, read -r wr wg wb <<<"$2"
  close "$gr" "$wr" "$3" && close "$gg" "$wg" "$3" && close "$gb" "$wb" "$3"
}

canopy() { # blockstate y -> clear the air box, then fill 11x11 at y
  local block=$1 cy=$2
  ctl command "fill $((PX-7)) $((FY+2)) $((PZ-7)) $((PX+7)) $((FY+7)) $((PZ+7)) minecraft:air" >/dev/null
  ctl command "fill $((PX-5)) $cy $((PZ-5)) $((PX+5)) $cy $((PZ+5)) $block" >/dev/null
  ctl wait 5 >/dev/null
  local got
  got=$(ctl block $PX $cy $PZ | jq -r '.state // .block // "unknown"')
  echo "canopy centre reads back: $got"
  local stem; stem=$(printf %s "$block" | cut -d'[' -f1)
  case "$got" in *"$stem"*) : ;; *) fail "canopy placement failed: want $block got $got" ;; esac
}

# The registered config file: wherever the game folder put it under SCRATCH.
config_file() { find "$SCRATCH" -name 'fallingleaves-common.toml' -type f -print -quit 2>/dev/null; }

# The live config as /fallingleaves config prints it (newest chat line).
config_readout() {
  ctl chat "/fallingleaves config" >/dev/null
  ctl wait 3 >/dev/null
  ctl messages 8 | jq -r '.chat[]' | grep -m1 -oE 'fallingleaves config .*' || true
}

set_config() { # key value
  local file; file=$(config_file)
  [ -n "$file" ] || fail "no fallingleaves-common.toml under $SCRATCH (register_configs did not fire)"
  if grep -qE "^$1 = " "$file"; then
    sed -i "s|^$1 = .*|$1 = $2|" "$file"
  else
    printf '%s = %s\n' "$1" "$2" >> "$file"
  fi
  echo "config $1 = $2 ($file)"
}

# Block until the live readout shows key=expected (the file reloads within a second).
wait_config() { # key expected
  local i line
  for i in $(seq 1 60); do
    line=$(config_readout)
    if printf '%s' "$line" | grep -qE "(^| )$1=$2( |$)"; then
      echo "config reloaded: $1=$2"
      return 0
    fi
    sleep 0.5
  done
  fail "config $1 did not reload to $2 (newest readout: ${line:-none})"
}

# Block until the live readout contains needle (the file reloads within a second).
wait_config_has() { # needle
  local i line
  for i in $(seq 1 60); do
    line=$(config_readout)
    if printf '%s' "$line" | grep -qF -- "$1"; then
      echo "config reloaded with: $1"
      return 0
    fi
    sleep 0.5
  done
  fail "config did not reload with $1 (newest readout: ${line:-none})"
}

# Block until the live readout shows an empty leafSpawners list.
wait_config_spawners_empty() {
  local i line
  for i in $(seq 1 60); do
    line=$(config_readout)
    if printf '%s' "$line" | grep -qE 'leafSpawners=($| )'; then
      echo "config reloaded: leafSpawners empty"
      return 0
    fi
    sleep 0.5
  done
  fail "leafSpawners did not reload to empty (newest readout: ${line:-none})"
}

# Block until the live readout shows an empty leafSettings list.
wait_config_settings_empty() {
  local i line
  for i in $(seq 1 60); do
    line=$(config_readout)
    if printf '%s' "$line" | grep -qE 'leafSettings=($| )'; then
      echo "config reloaded: leafSettings empty"
      return 0
    fi
    sleep 0.5
  done
  fail "leafSettings did not reload to empty (newest readout: ${line:-none})"
}

say "leg 0 baseline (no leaves near player)"
ctl wait 200 >/dev/null
C0=$(spawned); echo "C0=$C0"
[ -n "$C0" ] || fail "readout command gave no parsed count at baseline (log: $(ctl messages 8 | jq -r '.chat[]' | tr '\n' '|'))"

say "leg 1 differential: stone canopy sheds nothing"
canopy minecraft:stone $((FY+4))
ctl wait 200 >/dev/null
C1=$(spawned); echo "C1=$C1 stone-canopy"
[ "$C1" = "$C0" ] || fail "stone canopy changed the particle count: C0=$C0 C1=$C1 (expected unchanged)"

say "leg 2 ambient: oak-leaf canopy sheds particles"
canopy 'minecraft:oak_leaves[persistent=false,distance=1,waterlogged=false]' $((FY+4))
ctl look 0 -35 >/dev/null
ctl wait 400 >/dev/null
C2=$(spawned); echo "C2=$C2 oak-canopy"
# Side view for the screenshot: stand south of the canopy and look at its
# edge so falling particles cross the dark sky gap below it.
ctl tp "$PX.5" "$((FY+1)).0" "$((PZ+9)).5" >/dev/null
ctl look-at-block $PX $((FY+4)) $((PZ+5)) >/dev/null
ctl wait 60 >/dev/null
mkdir -p "$SHOT_DIR"
ctl screenshot "$SHOT_DIR/ambient.png" >/dev/null || say "screenshot unavailable"
ls -l "$SHOT_DIR/ambient.png" 2>/dev/null || true
if [ "$SELFTEST" = 1 ]; then
  if [ "$C2" -gt "$C1" ]; then
    echo "SELFTEST-INVERTED: oak canopy spawned particles (C1=$C1 C2=$C2); the inverted assertion expected no growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$C2" -gt "$C1" ] || fail "oak canopy spawned no falling-leaf particles: C1=$C1 C2=$C2"
fi

say "leg 2j radius: startingSpawnRadius = 23 keeps the canopy overhead flat"
ctl tp "$PX.5" "$((FY+1)).0" "$PZ.5" >/dev/null
ctl wait 10 >/dev/null
# No random ticks during the radius windows: a distance-7 canopy leaf decaying
# would burst particles and pollute both deltas (animate ticks keep running).
ctl command "gamerule random_tick_speed 0" >/dev/null
# Leave the spawn rate high for the radius legs: the flat leg then proves the
# radius gate (not the low chance) is what stops the shed, and the far leg
# reaches a growth with a wide margin.
set_config leafSpawnRate 20
wait_config leafSpawnRate 20
set_config startingSpawnRadius 23
wait_config startingSpawnRadius 23
CR0=$(spawned); echo "CR0=$CR0 radius-on"
ctl wait 200 >/dev/null
CR1=$(spawned); echo "CR1=$CR1 radius-on"
[ -n "$CR0" ] && [ -n "$CR1" ] || fail "readout gave no parsed count in the radius leg (CR0=$CR0 CR1=$CR1)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$CR1" = "$CR0" ]; then
    echo "SELFTEST-INVERTED: startingSpawnRadius=23 kept the canopy flat (CR0=$CR0 CR1=$CR1); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$CR1" = "$CR0" ] || fail "startingSpawnRadius=23 still shed under the canopy: before=$CR0 after=$CR1"
fi

say "leg 2k radius far: 30 blocks away the same canopy sheds again"
ctl command "fill $((PX+28)) $FY $((PZ-2)) $((PX+32)) $FY $((PZ+2)) minecraft:end_stone" >/dev/null
ctl tp "$((PX+30)).5" "$((FY+1)).0" "$PZ.5" >/dev/null
ctl wait 10 >/dev/null
CR2=$(spawned); echo "CR2=$CR2 pre-far"
ctl wait 600 >/dev/null
CR3=$(spawned); echo "CR3=$CR3 far"
[ -n "$CR2" ] && [ -n "$CR3" ] || fail "readout gave no parsed count in the far-radius leg (CR2=$CR2 CR3=$CR3)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$CR3" -gt "$CR2" ]; then
    echo "SELFTEST-INVERTED: 30 blocks away the canopy shed again (CR2=$CR2 CR3=$CR3); the inverted assertion expected no growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$CR3" -gt "$CR2" ] || fail "the canopy 30 blocks away shed nothing with startingSpawnRadius=23: before=$CR2 after=$CR3"
fi
ctl tp "$PX.5" "$((FY+1)).0" "$PZ.5" >/dev/null
ctl wait 10 >/dev/null
ctl command "gamerule random_tick_speed 3" >/dev/null
set_config startingSpawnRadius 0
wait_config startingSpawnRadius 0
set_config leafSpawnRate 10
wait_config leafSpawnRate 10

say "leg 2l leafSpawners: a listed stone canopy sheds"
# No random ticks during the spawner windows: a canopy leaf turning
# distance 7 would decay and burst particles into the ambient deltas
# (animate ticks keep running).
ctl command "gamerule random_tick_speed 0" >/dev/null
# Upstream's BlockMixin treats a listed state as a leaf spawner even when it
# is not a leaf block; stone's per-block factor is the default 1.0, so the
# stone canopy that sheds nothing by default now sheds.
set_config leafSpawners '["minecraft:stone"]'
wait_config_has 'minecraft:stone'
canopy minecraft:stone $((FY+4))
LS0=$(spawned); echo "LS0=$LS0 pre-spawner-stone"
ctl wait 200 >/dev/null
LS1=$(spawned); echo "LS1=$LS1 spawner-stone"
[ -n "$LS0" ] && [ -n "$LS1" ] || fail "readout gave no parsed count (LS0=$LS0 LS1=$LS1)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$LS1" -gt "$LS0" ]; then
    echo "SELFTEST-INVERTED: a listed stone canopy shed (LS0=$LS0 LS1=$LS1); the inverted assertion expected no growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$LS1" -gt "$LS0" ] || fail "a stone canopy listed in leafSpawners shed nothing: before=$LS0 after=$LS1"
fi

say "leg 2m leafSpawners: the listed properties select the state"
set_config leafSpawners '["minecraft:oak_slab[type=top]"]'
wait_config_has 'minecraft:oak_slab[type=top]'
canopy 'minecraft:oak_slab[type=top,waterlogged=false]' $((FY+4))
LSM0=$(spawned); echo "LSM0=$LSM0 pre-spawner-slab-match"
ctl wait 200 >/dev/null
LSM1=$(spawned); echo "LSM1=$LSM1 spawner-slab-match"
[ -n "$LSM0" ] && [ -n "$LSM1" ] || fail "readout gave no parsed count (LSM0=$LSM0 LSM1=$LSM1)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$LSM1" -gt "$LSM0" ]; then
    echo "SELFTEST-INVERTED: a matching slab spawner shed (LSM0=$LSM0 LSM1=$LSM1); the inverted assertion expected no growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$LSM1" -gt "$LSM0" ] || fail "an oak_slab[type=top] canopy listed with its own state shed nothing: before=$LSM0 after=$LSM1"
fi

say "leg 2n leafSpawners: a property mismatch refuses the spawn"
# The canopy stays oak_slab[type=top]; the entry now names type=bottom.
set_config leafSpawners '["minecraft:oak_slab[type=bottom]"]'
wait_config_has 'minecraft:oak_slab[type=bottom]'
LSN0=$(spawned); echo "LSN0=$LSN0 pre-spawner-slab-mismatch"
ctl wait 200 >/dev/null
LSN1=$(spawned); echo "LSN1=$LSN1 spawner-slab-mismatch"
[ -n "$LSN0" ] && [ -n "$LSN1" ] || fail "readout gave no parsed count (LSN0=$LSN0 LSN1=$LSN1)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$LSN1" = "$LSN0" ]; then
    echo "SELFTEST-INVERTED: a mismatched slab spawner stayed flat (LSN0=$LSN0 LSN1=$LSN1); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$LSN1" = "$LSN0" ] || fail "a slab canopy shed though the spawner entry names another property value: before=$LSN0 after=$LSN1"
fi

say "leg 2o leafSpawners: a zero-factor leaf stays silent (jungle)"
# Upstream's per-block factor (ConfigDefaults.spawnRateFactor) still
# multiplies the spawner chance, and jungle's is 0: listing it changes
# nothing. A port that let the list override the factor would grow here.
# The entry is the bare id so the match does not depend on the distance
# property the game rewrites, and the canopy is persistent so it never
# decays into a burst.
set_config leafSpawners '["minecraft:jungle_leaves"]'
wait_config_has 'minecraft:jungle_leaves'
canopy 'minecraft:jungle_leaves[persistent=true,distance=1,waterlogged=false]' $((FY+4))
LJ0=$(spawned); echo "LJ0=$LJ0 pre-spawner-jungle"
ctl wait 200 >/dev/null
LJ1=$(spawned); echo "LJ1=$LJ1 spawner-jungle"
[ -n "$LJ0" ] && [ -n "$LJ1" ] || fail "readout gave no parsed count (LJ0=$LJ0 LJ1=$LJ1)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$LJ1" = "$LJ0" ]; then
    echo "SELFTEST-INVERTED: a zero-factor jungle leaf stayed flat (LJ0=$LJ0 LJ1=$LJ1); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$LJ1" = "$LJ0" ] || fail "jungle leaves shed through leafSpawners though their per-block factor is 0: before=$LJ0 after=$LJ1"
fi
set_config leafSpawners '[]'
wait_config_spawners_empty

say "leg 2r leafSettings: an entry gives jungle a nonzero factor"
# Upstream's per-block leafSettings override ConfigDefaults: a jungle entry at
# factor 1.0 makes the zero-factor canopy shed (today it stays flat). The
# canopy is persistent and random ticks are still off, so only ambient picks
# move the count.
canopy 'minecraft:jungle_leaves[persistent=true,distance=1,waterlogged=false]' $((FY+4))
set_config leafSettings '[{ id = "minecraft:jungle_leaves", spawnRateFactor = 1.0, isConiferBlock = false, spawnBreakingLeaves = true }]'
wait_config_has 'leafSettings=minecraft:jungle_leaves'
LR0=$(spawned); echo "LR0=$LR0 pre-leaf-settings"
ctl wait 200 >/dev/null
LR1=$(spawned); echo "LR1=$LR1 leaf-settings"
[ -n "$LR0" ] && [ -n "$LR1" ] || fail "readout gave no parsed count (LR0=$LR0 LR1=$LR1)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$LR1" -gt "$LR0" ]; then
    echo "SELFTEST-INVERTED: a jungle leafSettings entry shed (LR0=$LR0 LR1=$LR1); the inverted assertion expected no growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$LR1" -gt "$LR0" ] || fail "the jungle leafSettings entry shed nothing: before=$LR0 after=$LR1"
fi

say "leg 2r2 leafSettings differential: without the entry the jungle stays flat"
set_config leafSettings '[]'
wait_config_settings_empty
LR2=$(spawned); echo "LR2=$LR2 pre-no-entry"
ctl wait 200 >/dev/null
LR3=$(spawned); echo "LR3=$LR3 no-entry"
[ -n "$LR2" ] && [ -n "$LR3" ] || fail "readout gave no parsed count (LR2=$LR2 LR3=$LR3)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$LR3" = "$LR2" ]; then
    echo "SELFTEST-INVERTED: without the entry the jungle canopy stayed flat (LR2=$LR2 LR3=$LR3); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$LR3" = "$LR2" ] || fail "jungle shed with no leafSettings entry (its default factor is 0): before=$LR2 after=$LR3"
fi

say "leg 2s leafSettings: an entry can make a block conifer"
# The entry's isConiferBlock picks the conifer particle and the conifer base
# chance: an oak entry marked conifer grows spawned-conifer at
# coniferLeafSpawnRate 20 while the regular counter stays flat.
set_config coniferLeafSpawnRate 20
wait_config coniferLeafSpawnRate 20
set_config leafSettings '[{ id = "minecraft:oak_leaves", spawnRateFactor = 1.0, isConiferBlock = true, spawnBreakingLeaves = true }]'
wait_config_has 'leafSettings=minecraft:oak_leaves'
canopy 'minecraft:oak_leaves[persistent=true,distance=1,waterlogged=false]' $((FY+4))
CT0=$(spawned_conifer); CREGA0=$(spawned); echo "CT0=$CT0 CREGA0=$CREGA0 pre-entry-conifer"
ctl wait 200 >/dev/null
CT1=$(spawned_conifer); CREGA1=$(spawned); echo "CT1=$CT1 CREGA1=$CREGA1 entry-conifer"
[ -n "$CT0" ] && [ -n "$CT1" ] && [ -n "$CREGA0" ] && [ -n "$CREGA1" ] \
  || fail "readout gave no parsed count (CT0=$CT0 CT1=$CT1 CREGA0=$CREGA0 CREGA1=$CREGA1)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$CT1" -gt "$CT0" ]; then
    echo "SELFTEST-INVERTED: the conifer-marked entry shed conifer particles (CT0=$CT0 CT1=$CT1); the inverted assertion expected no growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
  if [ "$CREGA1" = "$CREGA0" ]; then
    echo "SELFTEST-INVERTED: the conifer-marked entry kept the regular count flat (CREGA0=$CREGA0 CREGA1=$CREGA1); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$CT1" -gt "$CT0" ] || fail "an oak entry marked conifer shed no conifer particles: before=$CT0 after=$CT1"
  [ "$CREGA1" = "$CREGA0" ] || fail "the conifer-marked entry fed the regular count: before=$CREGA0 after=$CREGA1"
fi
set_config leafSettings '[]'
wait_config_settings_empty
set_config coniferLeafSpawnRate 0
wait_config coniferLeafSpawnRate 0

say "leg 2p conifer: a spruce canopy at coniferLeafSpawnRate 20 sheds conifer particles only"
# Random ticks are still off from the spawner legs: a spruce leaf turning
# distance 7 would decay and burst particles into the deltas (animate ticks
# keep running). The canopy is persistent so it never decays either.
set_config coniferLeafSpawnRate 20
wait_config coniferLeafSpawnRate 20
canopy 'minecraft:spruce_leaves[persistent=true,distance=1,waterlogged=false]' $((FY+4))
CO0=$(spawned_conifer); CREG0=$(spawned); echo "CO0=$CO0 CREG0=$CREG0 pre-conifer"
ctl wait 200 >/dev/null
CO1=$(spawned_conifer); CREG1=$(spawned); echo "CO1=$CO1 CREG1=$CREG1 conifer"
[ -n "$CO0" ] && [ -n "$CO1" ] && [ -n "$CREG0" ] && [ -n "$CREG1" ] \
  || fail "readout gave no parsed count (CO0=$CO0 CO1=$CO1 CREG0=$CREG0 CREG1=$CREG1)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$CO1" -gt "$CO0" ]; then
    echo "SELFTEST-INVERTED: the conifer canopy shed conifer particles (CO0=$CO0 CO1=$CO1); the inverted assertion expected no growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
  if [ "$CREG1" = "$CREG0" ]; then
    echo "SELFTEST-INVERTED: the conifer canopy kept the regular count flat (CREG0=$CREG0 CREG1=$CREG1); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$CO1" -gt "$CO0" ] || fail "a spruce canopy at coniferLeafSpawnRate=20 shed no conifer particles: before=$CO0 after=$CO1"
  [ "$CREG1" = "$CREG0" ] || fail "the conifer canopy fed the regular count: before=$CREG0 after=$CREG1 (the kinds must be counted apart)"
fi

say "leg 2q conifer differential: coniferLeafSpawnRate = 0 grows neither count"
set_config coniferLeafSpawnRate 0
wait_config coniferLeafSpawnRate 0
CO2=$(spawned_conifer); CREG2=$(spawned); echo "CO2=$CO2 CREG2=$CREG2 pre-conifer-zero"
ctl wait 200 >/dev/null
CO3=$(spawned_conifer); CREG3=$(spawned); echo "CO3=$CO3 CREG3=$CREG3 conifer-zero"
[ -n "$CO2" ] && [ -n "$CO3" ] && [ -n "$CREG2" ] && [ -n "$CREG3" ] \
  || fail "readout gave no parsed count (CO2=$CO2 CO3=$CO3 CREG2=$CREG2 CREG3=$CREG3)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$CO3" = "$CO2" ]; then
    echo "SELFTEST-INVERTED: coniferLeafSpawnRate=0 kept the conifer count flat (CO2=$CO2 CO3=$CO3); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
  if [ "$CREG3" = "$CREG2" ]; then
    echo "SELFTEST-INVERTED: coniferLeafSpawnRate=0 kept the regular count flat (CREG2=$CREG2 CREG3=$CREG3); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$CO3" = "$CO2" ] || fail "coniferLeafSpawnRate=0 still shed conifer particles: before=$CO2 after=$CO3"
  [ "$CREG3" = "$CREG2" ] || fail "coniferLeafSpawnRate=0 still shed regular leaves: before=$CREG2 after=$CREG3"
fi

canopy 'minecraft:oak_leaves[persistent=false,distance=1,waterlogged=false]' $((FY+4))
ctl command "gamerule random_tick_speed 3" >/dev/null

say "leg 2b room: a solid floor under the canopy fills the probe column"
# No random ticks during the window: a leaf turning distance 7 would burst and
# pollute the delta (animate ticks keep running).
ctl command "gamerule random_tick_speed 0" >/dev/null
ctl command "fill $((PX-5)) $((FY+3)) $((PZ-5)) $((PX+5)) $((FY+3)) $((PZ+5)) minecraft:stone" >/dev/null
ctl wait 5 >/dev/null
C2A=$(spawned); echo "C2A=$C2A pre-room"
ctl wait 200 >/dev/null
C2C=$(spawned); echo "C2C=$C2C stone-floor"
[ -n "$C2A" ] && [ -n "$C2C" ] || fail "readout gave no parsed count in the room leg (C2A=$C2A C2C=$C2C)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$C2C" = "$C2A" ]; then
    echo "SELFTEST-INVERTED: stone floor under the canopy shed nothing (C2A=$C2A C2C=$C2C); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$C2C" = "$C2A" ] || fail "stone floor under the canopy still shed particles: before=$C2A after=$C2C (the probe column must be respected)"
fi
ctl command "fill $((PX-5)) $((FY+3)) $((PZ-5)) $((PX+5)) $((FY+3)) $((PZ+5)) minecraft:air" >/dev/null
ctl command "gamerule random_tick_speed 3" >/dev/null

say "leg 2c snow: a snow block on the canopy lets snowflakes shed"
# Re-place the canopy after clearing a taller box, so the WORLD_SURFACE top of
# every canopy column is the snow block and nothing wild above it.
ctl command "fill $((PX-7)) $((FY+2)) $((PZ-7)) $((PX+7)) $((FY+40)) $((PZ+7)) minecraft:air" >/dev/null
canopy 'minecraft:oak_leaves[persistent=false,distance=1,waterlogged=false]' $((FY+4))
ctl command "fill $((PX-5)) $((FY+5)) $((PZ-5)) $((PX+5)) $((FY+5)) $((PZ+5)) minecraft:snow_block" >/dev/null
ctl wait 5 >/dev/null
SNTOP=$(ctl block $PX $((FY+5)) $PZ | jq -r '.block // "unknown"')
echo "snow layer centre reads back: $SNTOP"
case "$SNTOP" in *snow*) : ;; *) fail "snow block placement failed: got $SNTOP" ;; esac
SN0=$(spawned_snow); echo "SN0=$SN0 pre-snow"
ctl wait 200 >/dev/null
SN1=$(spawned_snow); echo "SN1=$SN1 snow-top"
[ -n "$SN0" ] && [ -n "$SN1" ] || fail "readout gave no parsed snow count (SN0=$SN0 SN1=$SN1)"
ctl screenshot "$SHOT_DIR/snow.png" >/dev/null || say "screenshot unavailable"
ls -l "$SHOT_DIR/snow.png" 2>/dev/null || true
if [ "$SELFTEST" = 1 ]; then
  if [ "$SN1" -gt "$SN0" ]; then
    echo "SELFTEST-INVERTED: snow on the canopy spawned snowflakes (SN0=$SN0 SN1=$SN1); the inverted assertion expected no growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$SN1" -gt "$SN0" ] || fail "snow on the canopy spawned no snowflakes: SN0=$SN0 SN1=$SN1"
fi

say "leg 2d snow differential: no snow block, no snowflakes"
ctl command "fill $((PX-5)) $((FY+5)) $((PZ-5)) $((PX+5)) $((FY+5)) $((PZ+5)) minecraft:air" >/dev/null
ctl wait 5 >/dev/null
SN2=$(spawned_snow); echo "SN2=$SN2 pre-no-snow"
ctl wait 200 >/dev/null
SN3=$(spawned_snow); echo "SN3=$SN3 no-snow-top"
[ -n "$SN2" ] && [ -n "$SN3" ] || fail "readout gave no parsed snow count (SN2=$SN2 SN3=$SN3)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$SN3" = "$SN2" ]; then
    echo "SELFTEST-INVERTED: no snow block above the canopy still shed nothing (SN2=$SN2 SN3=$SN3); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$SN3" = "$SN2" ] || fail "leaves without snow above shed snowflakes: before=$SN2 after=$SN3 (expected unchanged)"
fi

say "leg 2g config: snowflakeSpawnRate = 0 keeps the snow flat"
# No random ticks during the config windows: a canopy leaf turning distance 7
# would decay and its client snow burst would move the snow count even with
# the ambient roll off (the burst is independent of the snowflake chance, as
# upstream's is).
ctl command "gamerule random_tick_speed 0" >/dev/null
CFG=$(config_file)
[ -n "$CFG" ] || fail "register_configs wrote no fallingleaves-common.toml under $SCRATCH"
grep -q '^snowflakeSpawnRate = 15$' "$CFG" \
  || fail "the written config does not carry upstream's snowflake default: $(grep -i snowflake "$CFG" 2>/dev/null | head -n1)"
ctl command "fill $((PX-5)) $((FY+5)) $((PZ-5)) $((PX+5)) $((FY+5)) $((PZ+5)) minecraft:snow_block" >/dev/null
ctl wait 5 >/dev/null
set_config snowflakeSpawnRate 0
wait_config snowflakeSpawnRate 0
SNG0=$(spawned_snow); echo "SNG0=$SNG0 config-zero"
ctl wait 200 >/dev/null
SNG1=$(spawned_snow); echo "SNG1=$SNG1 config-zero"
[ -n "$SNG0" ] && [ -n "$SNG1" ] || fail "readout gave no parsed snow count (SNG0=$SNG0 SNG1=$SNG1)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$SNG1" = "$SNG0" ]; then
    echo "SELFTEST-INVERTED: snowflakeSpawnRate=0 kept the snow flat (SNG0=$SNG0 SNG1=$SNG1); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$SNG1" = "$SNG0" ] || fail "snowflakeSpawnRate=0 still shed snow: before=$SNG0 after=$SNG1"
fi

say "leg 2h config: snowflakeSpawnRate = 30 makes the same window grow"
set_config snowflakeSpawnRate 30
wait_config snowflakeSpawnRate 30
SNG2=$(spawned_snow); echo "SNG2=$SNG2 config-thirty"
ctl wait 200 >/dev/null
SNG3=$(spawned_snow); echo "SNG3=$SNG3 config-thirty"
[ -n "$SNG2" ] && [ -n "$SNG3" ] || fail "readout gave no parsed snow count (SNG2=$SNG2 SNG3=$SNG3)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$SNG3" -gt "$SNG2" ]; then
    echo "SELFTEST-INVERTED: snowflakeSpawnRate=30 shed snow (SNG2=$SNG2 SNG3=$SNG3); the inverted assertion expected no growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$SNG3" -gt "$SNG2" ] || fail "snowflakeSpawnRate=30 shed no snow: before=$SNG2 after=$SNG3"
fi
ctl command "gamerule random_tick_speed 3" >/dev/null

say "leg 2i config: enabled = false stops every route"
set_config enabled false
wait_config enabled false
SNH0=$(spawned_snow); CH0=$(spawned); echo "SNH0=$SNH0 CH0=$CH0 disabled"
ctl wait 200 >/dev/null
SNH1=$(spawned_snow); CH1=$(spawned); echo "SNH1=$SNH1 CH1=$CH1 disabled"
[ -n "$SNH1" ] && [ -n "$CH1" ] || fail "readout gave no parsed count (SNH1=$SNH1 CH1=$CH1)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$SNH1" = "$SNH0" ] && [ "$CH1" = "$CH0" ]; then
    echo "SELFTEST-INVERTED: enabled=false kept both counts flat (SNH0=$SNH0 SNH1=$SNH1 CH0=$CH0 CH1=$CH1); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$SNH1" = "$SNH0" ] || fail "snow shed with enabled=false: before=$SNH0 after=$SNH1"
  [ "$CH1" = "$CH0" ] || fail "leaves shed with enabled=false: before=$CH0 after=$CH1"
fi
set_config enabled true
wait_config enabled true

say "leg 2t config: registerParticles = false refuses every spawn route"
# Upstream registers its custom particle types only when registerParticles is
# true; the providers register before the config loads at the pin, so the port
# refuses every spawn route (leaf and snow) while it is false.
ctl command "gamerule random_tick_speed 0" >/dev/null
set_config registerParticles false
wait_config registerParticles false
C_R0=$(spawned); S_R0=$(spawned_snow); echo "C_R0=$C_R0 S_R0=$S_R0 registration-off"
ctl wait 200 >/dev/null
C_R1=$(spawned); S_R1=$(spawned_snow); echo "C_R1=$C_R1 S_R1=$S_R1 registration-off"
[ -n "$C_R1" ] && [ -n "$S_R1" ] || fail "readout gave no parsed count (C_R1=$C_R1 S_R1=$S_R1)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$C_R1" = "$C_R0" ] && [ "$S_R1" = "$S_R0" ]; then
    echo "SELFTEST-INVERTED: registerParticles=false kept both counts flat (C_R0=$C_R0 C_R1=$C_R1 S_R0=$S_R0 S_R1=$S_R1); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$C_R1" = "$C_R0" ] || fail "leaves shed with registerParticles=false: before=$C_R0 after=$C_R1"
  [ "$S_R1" = "$S_R0" ] || fail "snow shed with registerParticles=false: before=$S_R0 after=$S_R1"
fi

say "leg 2u config: registerParticles = true restores both routes"
set_config registerParticles true
wait_config registerParticles true
C_R2=$(spawned); S_R2=$(spawned_snow); echo "C_R2=$C_R2 S_R2=$S_R2 registration-on"
ctl wait 200 >/dev/null
C_R3=$(spawned); S_R3=$(spawned_snow); echo "C_R3=$C_R3 S_R3=$S_R3 registration-on"
[ -n "$C_R3" ] && [ -n "$S_R3" ] || fail "readout gave no parsed count (C_R3=$C_R3 S_R3=$S_R3)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$C_R3" -gt "$C_R2" ] && [ "$S_R3" -gt "$S_R2" ]; then
    echo "SELFTEST-INVERTED: registerParticles=true shed both (C_R2=$C_R2 C_R3=$C_R3 S_R2=$S_R2 S_R3=$S_R3); the inverted assertion expected no growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$C_R3" -gt "$C_R2" ] || fail "leaves shed nothing after registerParticles=true: before=$C_R2 after=$C_R3"
  [ "$S_R3" -gt "$S_R2" ] || fail "snow shed nothing after registerParticles=true: before=$S_R2 after=$S_R3"
fi
ctl command "gamerule random_tick_speed 3" >/dev/null

# Drop the snow block the config legs put back over the canopy: the ambient
# snow route would otherwise pollute the break legs' before/after deltas.
ctl command "fill $((PX-5)) $((FY+5)) $((PZ-5)) $((PX+5)) $((FY+5)) $((PZ+5)) minecraft:air" >/dev/null
ctl wait 5 >/dev/null

say "leg 2e snow break: a snow-topped leaf bursts snowflakes when mined"
# The hit burst's snow branch (upstream: binomial over 6 trials, spawned
# outside the block through the room probe) runs on the client now, from the
# predicted break's queue. Random ticks off: a decaying leaf would burst on
# its own.
ctl command "gamerule random_tick_speed 0" >/dev/null
SX=$((PX+8)); SY=$((FY+2)); SZ=$((PZ+8))
SX2=$((SX+2))
ctl command "fill $((SX-1)) $SY $((SZ-1)) $((SX2+1)) $((SY+2)) $((SZ+1)) minecraft:air" >/dev/null
ctl tp "$((SX-2)).5" "$((FY+1)).0" "$SZ.5" >/dev/null
ctl wait 5 >/dev/null
SB_GROWTH=0
for i in 1 2 3; do
  ctl setblock $SX $SY $SZ 'minecraft:oak_leaves[persistent=true,distance=1,waterlogged=false]' >/dev/null
  ctl setblock $SX $((SY+1)) $SZ minecraft:snow_block >/dev/null
  ctl wait 2 >/dev/null
  SBPRE=$(spawned_snow)
  ctl look-at-block $SX $SY $SZ >/dev/null
  ctl break $SX $SY $SZ --timeout 20 >/dev/null || fail "ctl break of the snow-topped leaf failed"
  ctl wait 3 >/dev/null
  SBPOST=$(spawned_snow)
  echo "snow-break try $i: PRE=$SBPRE POST=$SBPOST"
  [ -n "$SBPRE" ] && [ -n "$SBPOST" ] || fail "readout gave no parsed snow count (PRE=$SBPRE POST=$SBPOST)"
  SB_GROWTH=$((SB_GROWTH + SBPOST - SBPRE))
  [ "$SB_GROWTH" -gt 0 ] && break
done
if [ "$SELFTEST" = 1 ]; then
  if [ "$SB_GROWTH" -gt 0 ]; then
    echo "SELFTEST-INVERTED: snow above a mined leaf burst snowflakes (growth=$SB_GROWTH); the inverted assertion expected none"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$SB_GROWTH" -gt 0 ] || fail "a snow-topped mined leaf burst no snowflakes after 3 tries"
fi

say "leg 2f snow-break differential: no snow above, no snowflakes"
ctl tp "$((SX2-2)).5" "$((FY+1)).0" "$SZ.5" >/dev/null
ctl setblock $SX2 $SY $SZ 'minecraft:oak_leaves[persistent=true,distance=1,waterlogged=false]' >/dev/null
ctl wait 2 >/dev/null
SB2PRE=$(spawned_snow)
ctl look-at-block $SX2 $SY $SZ >/dev/null
ctl break $SX2 $SY $SZ --timeout 20 >/dev/null || fail "ctl break of the plain leaf failed"
ctl wait 3 >/dev/null
SB2POST=$(spawned_snow)
echo "snow-break differential: PRE=$SB2PRE POST=$SB2POST"
[ -n "$SB2PRE" ] && [ -n "$SB2POST" ] || fail "readout gave no parsed snow count (PRE=$SB2PRE POST=$SB2POST)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$SB2POST" = "$SB2PRE" ]; then
    echo "SELFTEST-INVERTED: no snow above the mined leaf still burst nothing (PRE=$SB2PRE POST=$SB2POST); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$SB2POST" = "$SB2PRE" ] || fail "a mined leaf with no snow above burst snowflakes: before=$SB2PRE after=$SB2POST"
fi

say "leg 2e2 queue differential: a server write removes the snow-topped leaf without a predicted break"
# The hit snow burst is queued by the client's predicted break, so removing the
# same snow-topped leaf with a server command (no prediction) must stay flat.
# Retried up to three times: the ambient snow route can add a flake inside the
# window and would otherwise fail a correct run.
QFLAT=0
for i in 1 2 3; do
  ctl setblock $SX2 $SY $SZ 'minecraft:oak_leaves[persistent=true,distance=1,waterlogged=false]' >/dev/null
  ctl setblock $SX2 $((SY+1)) $SZ minecraft:snow_block >/dev/null
  ctl wait 2 >/dev/null
  SB3PRE=$(spawned_snow)
  ctl command "setblock $SX2 $SY $SZ minecraft:air" >/dev/null
  ctl wait 3 >/dev/null
  SB3POST=$(spawned_snow)
  echo "snow-break server-write try $i: PRE=$SB3PRE POST=$SB3POST"
  [ -n "$SB3PRE" ] && [ -n "$SB3POST" ] || fail "readout gave no parsed snow count (PRE=$SB3PRE POST=$SB3POST)"
  if [ "$SB3POST" = "$SB3PRE" ]; then QFLAT=1; break; fi
done
[ "$QFLAT" = 1 ] || fail "a server write removing the snow-topped leaf burst snowflakes: the burst must follow the predicted break queue"
ctl command "fill $((SX2-1)) $((SY+1)) $((SZ-1)) $((SX2+1)) $((SY+1)) $((SZ+1)) minecraft:air" >/dev/null
ctl setblock $SX2 $SY $SZ minecraft:air >/dev/null
ctl command "gamerule random_tick_speed 3" >/dev/null
ctl tp "$PX.5" "$((FY+1)).0" "$PZ.5" >/dev/null
ctl wait 5 >/dev/null

say "leg 7 wind: The End is windless, reads zero and still sheds"
# No random ticks during the wind windows: a canopy leaf turning distance 7
# would decay and burst particles into the canopy counts (animate ticks keep
# running).
FY_SAVED=$FY
PY_SAVED=$PY
ctl command "gamerule random_tick_speed 0" >/dev/null
# The engine thins ordinary particles before it creates them, and the
# "minimal" setting drops every one: run this window at "all".
ctl options-set particles 0 >/dev/null
echo "particles setting: $(ctl options-get particles)"
set_config leafSpawnRate 20
wait_config leafSpawnRate 20
canopy 'minecraft:oak_leaves[persistent=true,distance=1,waterlogged=false]' $((FY+4))
WE0=$(wind_readout); CE0=$(spawned)
ctl wait 200 >/dev/null
WE1=$(wind_readout); CE1=$(spawned)
echo "WE0=$WE0 CE0=$CE0 -> WE1=$WE1 CE1=$CE1 end"
[ -n "$WE0" ] && [ -n "$WE1" ] || fail "wind readout gave no parsed vector (WE0=$WE0 WE1=$WE1)"
[ "$CE1" -gt "$CE0" ] || fail "the End canopy shed nothing (wind must not gate spawns): CE0=$CE0 CE1=$CE1"
if [ "$SELFTEST" = 1 ]; then
  if [ "$WE0" = "x=0.000000 z=0.000000" ] && [ "$WE1" = "x=0.000000 z=0.000000" ]; then
    echo "SELFTEST-INVERTED: The End wind read zero (WE0=$WE0 WE1=$WE1); the inverted assertion expected a nonzero vector"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$WE0" = "x=0.000000 z=0.000000" ] || fail "The End wind is not zero: WE0=$WE0"
  [ "$WE1" = "x=0.000000 z=0.000000" ] || fail "The End wind is not zero: WE1=$WE1"
fi

# --- texture-average leaf tint (upstream LeafUtil.getBlockTextureColor) ---
# Still in The End with the persistent oak canopy up and random ticks off: the
# constants below are the vanilla oak/stone texture averages and the End
# foliage colour sampled from the colormap, computed outside the port.
say "leg 8a tint: oak leaves average their texture and multiply the End foliage tint"
TOAK=$(tint_readout minecraft:oak_leaves); echo "TOAK=$TOAK"
[ -n "$TOAK" ] || fail "no tint readout for minecraft:oak_leaves (log: $(ctl messages 8 | jq -r '.chat[]' | tr '\n' '|'))"
OAK_AVG=$(field "$TOAK" avg); OAK_TINT=$(field "$TOAK" tint); OAK_COLOR=$(field "$TOAK" color)
echo "oak avg=$OAK_AVG tint=$OAK_TINT color=$OAK_COLOR"
[ "$OAK_TINT" = "0x71a74d" ] || fail "oak leaves tint is not the End foliage colour: $OAK_TINT (expected 0x71a74d)"
close_rgb "$OAK_AVG" "0.565641,0.565276,0.565641" 1e-4 \
  || fail "oak texture average $OAK_AVG is not the oak texture's opaque-pixel average"
close_rgb "$OAK_COLOR" "0.250656,0.370200,0.170801" 1e-4 \
  || fail "oak colour $OAK_COLOR is not its average times the tint"

say "leg 8a2 tint: the canopy's exact state resolves the same colour"
ctl chat "/fallingleaves tint minecraft:oak_leaves[persistent=true,distance=1,waterlogged=false]" >/dev/null
ctl wait 3 >/dev/null
TCANOPY=$(ctl messages 8 | jq -r '.chat[]' | grep -m1 -F 'fallingleaves tint minecraft:oak_leaves' || true)
echo "TCANOPY=$TCANOPY"
[ -n "$TCANOPY" ] || fail "no tint readout for the canopy state"

say "leg 8b tint: stone has no tint and reads the neutral white"
TSTONE=$(tint_readout minecraft:stone); echo "TSTONE=$TSTONE"
[ -n "$TSTONE" ] || fail "no tint readout for minecraft:stone"
STONE_AVG=$(field "$TSTONE" avg); STONE_TINT=$(field "$TSTONE" tint); STONE_COLOR=$(field "$TSTONE" color)
echo "stone avg=$STONE_AVG tint=$STONE_TINT color=$STONE_COLOR"
if [ "$SELFTEST" = 1 ]; then
  if [ "$STONE_TINT" = "0xffffff" ]; then
    echo "SELFTEST-INVERTED: stone read the neutral white tint ($STONE_TINT); the inverted assertion expected a colour"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$STONE_TINT" = "0xffffff" ] || fail "stone is tinted: $STONE_TINT (expected the neutral white)"
  close_rgb "$STONE_AVG" "0.492341,0.492341,0.492341" 1e-4 \
    || fail "stone texture average $STONE_AVG is not the stone texture's average"
  close_rgb "$STONE_COLOR" "$STONE_AVG" 1e-6 \
    || fail "stone colour $STONE_COLOR differs from its average $STONE_AVG (no tint multiplies it)"
fi

say "leg 8c tint: an unknown block id is refused"
TUNK=$(tint_readout no_such_block); echo "TUNK=$TUNK"
[ "$TUNK" = "fallingleaves tint no_such_block unknown" ] \
  || fail "an unknown block id was not refused: $TUNK"

say "leg 8d tint: the oak canopy's particle carries the tinted colour"
PC=$(particle_color_readout); echo "PC=$PC"
[ -n "$PC" ] || fail "no particle colour readout (log: $(ctl messages 8 | jq -r '.chat[]' | tr '\n' '|'))"
if [ "$SELFTEST" = 1 ]; then
  if close_rgb "$PC" "0.250656,0.370200,0.170801" 1e-4; then
    echo "SELFTEST-INVERTED: the spawned oak particle carried the tinted colour ($PC); the inverted assertion expected another colour"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  close_rgb "$PC" "0.250656,0.370200,0.170801" 1e-4 \
    || fail "the spawned oak particle colour $PC is not the tinted oak colour"
fi

# --- decaying-leaf factor (upstream LeafUtil.getModifiedSpawnChance) ---
# The persistent oak canopy from leg 7 is still up, random ticks are off and
# the particle setting is "all". The chance readout is the exact rule; the
# canopy windows prove the route still sheds with the factor at either value.
say "leg 8e chance: decaySpawnRateFactor scales the ambient leaf chance"
set_config decaySpawnRateFactor 1.0
wait_config decaySpawnRateFactor 1
CH0=$(chance_readout minecraft:oak_leaves); echo "CH0=$CH0"
CH0_BASE=$(field "$CH0" base); CH0_CHANCE=$(field "$CH0" chance)
[ -n "$CH0_BASE" ] && [ -n "$CH0_CHANCE" ] \
  || fail "no parsed chance readout at factor 1.0 (line: ${CH0:-none})"
if [ "$SELFTEST" = 1 ]; then
  if close "$CH0_CHANCE" "$CH0_BASE" 1e-9; then
    echo "SELFTEST-INVERTED: factor 1.0 read the base chance ($CH0_CHANCE); the inverted assertion expected the factor to change it"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  close "$CH0_CHANCE" "$CH0_BASE" 1e-9 \
    || fail "decaySpawnRateFactor=1.0 changed the chance: base=$CH0_BASE chance=$CH0_CHANCE"
fi
set_config decaySpawnRateFactor 2.6
wait_config decaySpawnRateFactor 2.6
CH1=$(chance_readout minecraft:oak_leaves); echo "CH1=$CH1"
CH1_FACTOR=$(field "$CH1" factor); CH1_CHANCE=$(field "$CH1" chance)
[ -n "$CH1_FACTOR" ] && [ -n "$CH1_CHANCE" ] \
  || fail "no parsed chance readout at factor 2.6 (line: ${CH1:-none})"
# The readout prints six decimals, so the product of the rounded base carries
# a ~2e-6 worst-case rounding error: compare within 1e-5.
CH1_WANT=$(awk -v b="$CH0_CHANCE" 'BEGIN { printf "%.9f", 2.6 * b }')
if [ "$SELFTEST" = 1 ]; then
  if close "$CH1_CHANCE" "$CH1_WANT" 1e-5; then
    echo "SELFTEST-INVERTED: the doubled chance read 2.6 x base (chance=$CH1_CHANCE base=$CH0_CHANCE); the inverted assertion expected the factor not to apply"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  close "$CH1_FACTOR" 2.6 1e-6 || fail "the readout factor is not 2.6: $CH1_FACTOR"
  close "$CH1_CHANCE" "$CH1_WANT" 1e-5 \
    || fail "chance $CH1_CHANCE is not 2.6 x base $CH0_CHANCE"
fi

say "leg 8f chance: the canopy still sheds with the factor at 1.0 and 2.6"
set_config decaySpawnRateFactor 1.0
wait_config decaySpawnRateFactor 1
CF0=$(spawned); ctl wait 200 >/dev/null; CF1=$(spawned)
echo "CF0=$CF0 CF1=$CF1 factor-1.0"
[ -n "$CF0" ] && [ -n "$CF1" ] || fail "no parsed count in the factor window (CF0=$CF0 CF1=$CF1)"
[ "$CF1" -gt "$CF0" ] || fail "the canopy shed nothing at decaySpawnRateFactor=1.0: $CF0 -> $CF1"
set_config decaySpawnRateFactor 2.6
wait_config decaySpawnRateFactor 2.6
CF2=$(spawned); ctl wait 200 >/dev/null; CF3=$(spawned)
echo "CF2=$CF2 CF3=$CF3 factor-2.6"
[ -n "$CF2" ] && [ -n "$CF3" ] || fail "no parsed count in the factor window (CF2=$CF2 CF3=$CF3)"
[ "$CF3" -gt "$CF2" ] || fail "the canopy shed nothing at decaySpawnRateFactor=2.6: $CF2 -> $CF3"

# --- leaf-size jitter (upstream FallingLeafParticle's quadSize x1.5 draw) ---
# The canopy from leg 7 is still up, random ticks are still off and the
# particle setting is still "all": every sample below is a fresh leaf
# particle's own size at its first tick, so the set over the window is the
# jitter distribution.
say "leg 9a size: both 0.100000 and 0.150000 appear over the shed window"
set_config leafSize 5
wait_config leafSize 5
SIZES=""
for _i in $(seq 1 30); do
  SIZES="$SIZES $(particle_size_readout)"
  ctl wait 5 >/dev/null
done
S9A=$(tr ' ' '\n' <<<"$SIZES" | grep -v '^$' | sort -u | tr '\n' ' ')
echo "S9A sizes: $S9A"
if [ "$SELFTEST" = 1 ]; then
  if grep -q '0\.100000' <<<"$S9A" && grep -q '0\.150000' <<<"$S9A"; then
    echo "SELFTEST-INVERTED: the leaf-size jitter drew both sizes ($S9A); the inverted assertion expected a single size"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  grep -q '0\.100000' <<<"$S9A" || fail "the un-jittered leaf size never appeared: sizes=$S9A"
  grep -q '0\.150000' <<<"$S9A" || fail "the jittered leaf size never appeared: sizes=$S9A"
fi

say "leg 9b size: leafSize = 10 scales both sizes to 0.200000 and 0.300000"
set_config leafSize 10
wait_config leafSize 10
SIZES=""
for _i in $(seq 1 30); do
  SIZES="$SIZES $(particle_size_readout)"
  ctl wait 5 >/dev/null
done
S9B=$(tr ' ' '\n' <<<"$SIZES" | grep -v '^$' | sort -u | tr '\n' ' ')
echo "S9B sizes: $S9B"
if [ "$SELFTEST" = 1 ]; then
  if grep -q '0\.200000' <<<"$S9B" && grep -q '0\.300000' <<<"$S9B"; then
    echo "SELFTEST-INVERTED: leafSize=10 drew both scaled sizes ($S9B); the inverted assertion expected a single size"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  grep -q '0\.200000' <<<"$S9B" || fail "leafSize=10 never drew 0.200000: sizes=$S9B"
  grep -q '0\.300000' <<<"$S9B" || fail "leafSize=10 never drew the jittered 0.300000: sizes=$S9B"
fi
set_config leafSize 5
wait_config leafSize 5

say "leg 7b wind: windEnabled = false reads zero in the Overworld and still sheds"
# A sky platform: at y=200 no wild canopy is within the client's reach, so the
# counts below are ours alone.
ctl command "execute in minecraft:overworld run weather clear" >/dev/null
ctl command "execute in minecraft:overworld run fill $((PX-12)) 200 $((PZ-12)) $((PX+12)) 200 $((PZ+12)) minecraft:end_stone" >/dev/null
ctl command "execute in minecraft:overworld run tp $PX.5 201.0 $PZ.5" >/dev/null
ctl wait 20 >/dev/null
FY=200
PY=201
set_config windEnabled false
wait_config windEnabled false
canopy 'minecraft:oak_leaves[persistent=true,distance=1,waterlogged=false]' $((FY+4))
WO0=$(wind_readout); CO0=$(spawned)
ctl wait 200 >/dev/null
WO1=$(wind_readout); CO1=$(spawned)
echo "WO0=$WO0 CO0=$CO0 -> WO1=$WO1 CO1=$CO1 overworld-disabled"
[ -n "$WO0" ] && [ -n "$WO1" ] || fail "wind readout gave no parsed vector (WO0=$WO0 WO1=$WO1)"
[ "$CO1" -gt "$CO0" ] || fail "the Overworld canopy shed nothing with windEnabled=false (wind must not gate spawns): CO0=$CO0 CO1=$CO1"
if [ "$SELFTEST" = 1 ]; then
  if [ "$WO0" = "x=0.000000 z=0.000000" ] && [ "$WO1" = "x=0.000000 z=0.000000" ]; then
    echo "SELFTEST-INVERTED: windEnabled=false in the Overworld read zero (WO0=$WO0 WO1=$WO1); the inverted assertion expected a nonzero vector"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$WO0" = "x=0.000000 z=0.000000" ] || fail "the wind is not zero with windEnabled=false: WO0=$WO0"
  [ "$WO1" = "x=0.000000 z=0.000000" ] || fail "the wind is not zero with windEnabled=false: WO1=$WO1"
fi

say "leg 7c wind: the Overworld vector is nonzero and changes over 200 ticks"
set_config windEnabled true
wait_config windEnabled true
WN0=$(wind_readout)
ctl wait 50 >/dev/null
WN1=$(wind_readout)
ctl wait 50 >/dev/null
WN2=$(wind_readout)
ctl wait 50 >/dev/null
WN3=$(wind_readout)
ctl wait 50 >/dev/null
WN4=$(wind_readout)
echo "WN0=$WN0 WN1=$WN1 WN2=$WN2 WN3=$WN3 WN4=$WN4 overworld-windy"
for v in "$WN0" "$WN1" "$WN2" "$WN3" "$WN4"; do
  [ -n "$v" ] || fail "wind readout gave no parsed vector in the windy leg"
done
NONZERO=0
CHANGED=0
PREV=""
for v in "$WN0" "$WN1" "$WN2" "$WN3" "$WN4"; do
  [ "$v" = "x=0.000000 z=0.000000" ] || NONZERO=1
  [ -z "$PREV" ] || [ "$v" = "$PREV" ] || CHANGED=1
  PREV=$v
done
[ "$NONZERO" = 1 ] || fail "the Overworld wind stayed zero for 200 ticks: $WN0 $WN1 $WN2 $WN3 $WN4"
[ "$CHANGED" = 1 ] || fail "the Overworld wind did not change over 200 ticks: $WN0 $WN1 $WN2 $WN3 $WN4"
WN5=$(spawned)
ctl wait 200 >/dev/null
WN6=$(spawned)
echo "WN5=$WN5 -> WN6=$WN6 overworld-windy"
[ "$WN6" -gt "$WN5" ] || fail "the Overworld canopy shed nothing with the wind on: WN5=$WN5 WN6=$WN6"
ctl screenshot "$SHOT_DIR/wind.png" >/dev/null || say "screenshot unavailable"
ls -l "$SHOT_DIR/wind.png" 2>/dev/null || true

say "leg 7d wind coefficient: 30 samples stay within 0.6..1.0 with at least two distinct values"
# Upstream draws each particle's wind coefficient as 0.6 + nextFloat() * 0.4:
# the readout reports the last particle's own value, so 30 reads across the
# windy shed window must all lie in the range and vary. The old constant
# package read 0.800000 every time.
WC=""
for _i in $(seq 1 30); do
  WC="$WC $(wind_coefficient_readout)"
  ctl wait 5 >/dev/null
done
WC=$(tr ' ' '\n' <<<"$WC" | grep -v '^$')
WCDISTINCT=$(sort -u <<<"$WC" | wc -l)
WCOUT=$(awk '$1 < 0.6 || $1 > 1.0' <<<"$WC" | wc -l)
echo "WC samples: $(sort -u <<<"$WC" | tr '\n' ' ') distinct=$WCDISTINCT out-of-range=$WCOUT"
[ -n "$WC" ] || fail "the wind-coefficient readout gave no parsed value"
if [ "$SELFTEST" = 1 ]; then
  if [ "$WCOUT" = 0 ] && [ "$WCDISTINCT" -ge 2 ]; then
    echo "SELFTEST-INVERTED: the wind coefficient stayed within 0.6..1.0 ($WCDISTINCT distinct value(s)); the inverted assertion expected a value outside the range or a single value"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$WCOUT" = 0 ] || fail "a wind coefficient left 0.6..1.0: $(awk '$1 < 0.6 || $1 > 1.0' <<<"$WC" | tr '\n' ' ')"
  [ "$WCDISTINCT" -ge 2 ] || fail "every sample read one wind coefficient ($(head -n1 <<<"$WC")): the per-particle draw never varied"
fi

# Restore the arena state the later legs assume.
set_config windEnabled true
wait_config windEnabled true
set_config leafSpawnRate 10
wait_config leafSpawnRate 10
FY=$FY_SAVED
PY=$PY_SAVED
ctl command "execute in minecraft:the_end run tp $PX.5 $((FY+1)).0 $PZ.5" >/dev/null
ctl wait 10 >/dev/null
ctl command "gamerule random_tick_speed 3" >/dev/null

say "leg 10a motion: dy, frame and fade read from the leaf particle itself"
# The persistent canopy from leg 7 is the shed source; random ticks off so no
# leaf decays into a burst during the window; the particle setting is still
# "all". Each /fallingleaves particle-motion read prints the window since the
# previous read and starts a new one, so MO0 just clears the earlier legs.
ctl command "gamerule random_tick_speed 0" >/dev/null
canopy 'minecraft:oak_leaves[persistent=true,distance=1,waterlogged=false]' $((FY+4))
MO0=$(particle_motion_readout); echo "MO0=$MO0 earlier window cleared"
ctl wait 210 >/dev/null
MO1=$(particle_motion_readout); echo "MO1=$MO1"
[ -n "$MO1" ] || fail "no particle-motion readout (log: $(ctl messages 8 | jq -r '.chat[]' | tr '\n' '|'))"
MOSAMPLES=$(field "$MO1" samples)
MODYMAX=$(field "$MO1" dy-max)
MOFRAMES=$(field "$MO1" frames)
MOMAXAGE=$(field "$MO1" max-age)
MOLIFE=$(field "$MO1" lifetime)
MOAPRE=$(field "$MO1" alpha-pre-fade-min)
MOAFADE=$(field "$MO1" alpha-fade-min)
MOKIND=$(field "$MO1" kind)
echo "motion: kind=$MOKIND samples=$MOSAMPLES dy-max=$MODYMAX frames=$MOFRAMES max-age=$MOMAXAGE lifetime=$MOLIFE alpha-pre-fade=$MOAPRE alpha-fade=$MOAFADE"
[ "${MOSAMPLES:-0}" -gt 0 ] || fail "the motion window recorded no leaf particle tick"
[ "$MOFRAMES" = "0,1,2,3,4" ] || fail "the frame did not cycle through the sprite set: frames=$MOFRAMES"
[ "$MOMAXAGE" -le "$MOLIFE" ] || fail "a particle ticked past its lifetime: max-age=$MOMAXAGE lifetime=$MOLIFE"
[ "$MOMAXAGE" -ge $((MOLIFE-16)) ] || fail "the window never reached the fade band: max-age=$MOMAXAGE lifetime=$MOLIFE"
close "$MOAPRE" 1.0 1e-6 || fail "the alpha was not 1 before the fade: alpha-pre-fade-min=$MOAPRE"
if [ "$SELFTEST" = 1 ]; then
  if below "$MODYMAX" 0; then
    echo "SELFTEST-INVERTED: every sampled dy was negative (dy-max=$MODYMAX); the inverted assertion expected a non-negative sample"
    INVERSIONS=$((INVERSIONS+1))
  fi
  if below "$MOAFADE" 1; then
    echo "SELFTEST-INVERTED: the alpha faded below one (alpha-fade-min=$MOAFADE); the inverted assertion expected no fade"
    INVERSIONS=$((INVERSIONS+1))
  fi
  if [ "$MOFRAMES" = "0,1,2,3,4" ] && [ "$MOKIND" = "regular" ]; then
    echo "SELFTEST-INVERTED: the regular window drew every frame (kind=$MOKIND frames=$MOFRAMES); the inverted assertion expected a missing frame"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  below "$MODYMAX" 0 || fail "a sampled dy was not negative: dy-max=$MODYMAX (gravity pulls every tick down)"
  below "$MOAFADE" 1 || fail "the alpha never fell below one in the fade band: alpha-fade-min=$MOAFADE"
  [ "$MOKIND" = "regular" ] || fail "the oak window carried a non-regular kind: kind=$MOKIND"
fi

say "leg 10b motion gone: no leaf particle ticks after its lifetime"
# Clear every leaf around the player, then wait past one lifetime: the
# particles spawned before the clear die within it, so the window after the
# wait is empty. A particle outliving its lifetime would keep it growing.
canopy minecraft:air $((FY+4))
ctl wait 220 >/dev/null
MO2=$(particle_motion_readout); echo "MO2=$MO2 dying tail"
[ -n "$MO2" ] || fail "no particle-motion readout after the canopy was cleared"
ctl wait 20 >/dev/null
MO3=$(particle_motion_readout); echo "MO3=$MO3"
[ -n "$MO3" ] || fail "no particle-motion readout in the quiet window"
[ "$(field "$MO3" samples)" = "0" ] || fail "a leaf particle still ticked past its lifetime: $(field "$MO3" samples) sample(s) in the quiet window"
ctl command "gamerule random_tick_speed 3" >/dev/null

say "leg 10c conifer frames: a spruce window draws only the three-frame set"
# The spruce sprite set has three textures (falling_leaf_conifer.json lists
# _1.._3), so a conifer particle must never draw frame 3 or 4; the regular
# set has five. Regular rate 0: the window can only see conifer particles.
# Random ticks off: a decaying leaf would burst into the window.
ctl command "gamerule random_tick_speed 0" >/dev/null
set_config leafSpawnRate 0
wait_config leafSpawnRate 0
set_config coniferLeafSpawnRate 20
wait_config coniferLeafSpawnRate 20
canopy 'minecraft:spruce_leaves[persistent=true,distance=1,waterlogged=false]' $((FY+4))
CF0=$(particle_motion_readout); echo "CF0=$CF0 earlier window cleared"
ctl wait 210 >/dev/null
CF1=$(particle_motion_readout); echo "CF1=$CF1"
[ -n "$CF1" ] || fail "no conifer particle-motion readout (log: $(ctl messages 8 | jq -r '.chat[]' | tr '\n' '|'))"
CFKIND=$(field "$CF1" kind)
CFSAMPLES=$(field "$CF1" samples)
CFFRAMES=$(field "$CF1" frames)
echo "conifer motion: kind=$CFKIND samples=$CFSAMPLES frames=$CFFRAMES"
[ "${CFSAMPLES:-0}" -gt 0 ] || fail "the conifer motion window recorded no leaf particle tick"
if [ "$SELFTEST" = 1 ]; then
  if [ "$CFKIND" = "conifer" ] && ! grep -qE '(^|,)[34](,|$)' <<<"$CFFRAMES"; then
    echo "SELFTEST-INVERTED: the conifer window stayed within frames 0,1,2 (kind=$CFKIND frames=$CFFRAMES); the inverted assertion expected a frame >= 3"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$CFKIND" = "conifer" ] || fail "the spruce window was not conifer-only: kind=$CFKIND"
  [ -n "$CFFRAMES" ] || fail "the conifer window drew no frame"
  # The three-texture set: never a frame past it.
  case ",$CFFRAMES," in
    *,3,*|*,4,*) fail "a conifer particle drew a frame past its three-texture set: frames=$CFFRAMES" ;;
  esac
fi
canopy minecraft:air $((FY+4))
set_config coniferLeafSpawnRate 0
wait_config coniferLeafSpawnRate 0
set_config leafSpawnRate 10
wait_config leafSpawnRate 10
ctl command "gamerule random_tick_speed 3" >/dev/null

say "leg 3b decay snow: a snow-topped decaying leaf bursts snow"
# The decay snow burst runs on the client from the server random tick;
# a fast random tick removes the isolated leaf in the window.
ctl command "gamerule random_tick_speed 1000" >/dev/null
# Upstream's LeafTickMixin schedules the snow burst on the CLIENT when the
# server removes a distance-7 leaf: 2*maxDecayLeaves coin flips, every hit
# spawned inside the block, independent of the snowflake spawn chance.
# snowflakeSpawnRate = 0 switches the ambient snow roll off, so this window
# counts only the decay burst.
set_config snowflakeSpawnRate 0
wait_config snowflakeSpawnRate 0
# wait_gone <x> <y> <z>: block until the leaf at the position is gone.
wait_gone() {
  local x=$1 y=$2 z=$3 i now
  for i in $(seq 1 40); do
    now=$(ctl block "$x" "$y" "$z" | jq -r '.block // "unknown"')
    case "$now" in
      *oak_leaves*) ctl wait 10 >/dev/null ;;
      *) echo "leaf gone at $x $y $z: $now"; return 0 ;;
    esac
  done
  return 1
}
DSX=$((PX+5)); DSY=$((FY+3)); DSZ=$((PZ+2))
ctl setblock $DSX $((DSY+1)) $DSZ minecraft:snow_block >/dev/null
DSN0=$(spawned_snow); echo "DSN0=$DSN0 pre-decay-snow"
ctl setblock $DSX $DSY $DSZ 'minecraft:oak_leaves[persistent=false,distance=7,waterlogged=false]' >/dev/null
wait_gone $DSX $DSY $DSZ || fail "distance-7 leaf never decayed in the decay-snow leg"
ctl wait 10 >/dev/null
DSN1=$(spawned_snow); echo "DSN1=$DSN1 decay-snow"
[ -n "$DSN0" ] && [ -n "$DSN1" ] || fail "readout gave no parsed snow count (DSN0=$DSN0 DSN1=$DSN1)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$DSN1" -gt "$DSN0" ]; then
    echo "SELFTEST-INVERTED: a snow-topped decaying leaf burst snow (DSN0=$DSN0 DSN1=$DSN1); the inverted assertion expected no growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$DSN1" -gt "$DSN0" ] || fail "a snow-topped decaying leaf burst no snow: before=$DSN0 after=$DSN1"
fi

say "leg 3c decay snow differential: no snow above the decaying leaf, no burst"
ctl setblock $DSX $((DSY+1)) $DSZ minecraft:air >/dev/null
DSN2=$(spawned_snow); echo "DSN2=$DSN2 pre-no-snow-decay"
ctl setblock $DSX $DSY $DSZ 'minecraft:oak_leaves[persistent=false,distance=7,waterlogged=false]' >/dev/null
wait_gone $DSX $DSY $DSZ || fail "distance-7 leaf never decayed in the decay-snow differential"
ctl wait 10 >/dev/null
DSN3=$(spawned_snow); echo "DSN3=$DSN3 no-snow-decay"
[ -n "$DSN2" ] && [ -n "$DSN3" ] || fail "readout gave no parsed snow count (DSN2=$DSN2 DSN3=$DSN3)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$DSN3" = "$DSN2" ]; then
    echo "SELFTEST-INVERTED: the no-snow decay stayed flat (DSN2=$DSN2 DSN3=$DSN3); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$DSN3" = "$DSN2" ] || fail "a decaying leaf without snow above burst snow: before=$DSN2 after=$DSN3 (expected unchanged)"
fi
set_config snowflakeSpawnRate 30
wait_config snowflakeSpawnRate 30
ctl command "gamerule random_tick_speed 3" >/dev/null

say "leg 3d decay leaf tint: the client burst spawns inside the block in the leaf's tinted colour"
# Isolation: the ambient leaf roll is off (leafSpawnRate = 0), so the only leaf
# particles in this window are the decay burst's, and maxDecayLeaves is raised
# so the binomial essentially always yields one. Every in-game leaf route now
# carries a tinted colour, so the previous colour is set back to white by the
# reset readout instead of by mining a leaf.
set_config snowflakeSpawnRate 0
wait_config snowflakeSpawnRate 0
set_config leafSpawnRate 0
wait_config leafSpawnRate 0
set_config maxDecayLeaves 30
wait_config maxDecayLeaves 30
ctl command "gamerule random_tick_speed 0" >/dev/null
PC0=$(particle_color_reset); echo "PC0=$PC0 previous-colour"
[ "$PC0" = "1.000000,1.000000,1.000000" ] || fail "the colour reset did not read white: $PC0"
DLX=$((PX+5)); DLY=$((FY+3)); DLZ=$((PZ-2))
ctl setblock $DLX $DLY $DLZ 'minecraft:oak_leaves[persistent=false,distance=7,waterlogged=false]' >/dev/null
ctl wait 100 >/dev/null
PC1=$(particle_color_readout); echo "PC1=$PC1 no-decay"
[ -n "$PC1" ] || fail "no particle colour readout in the no-decay differential"
if [ "$SELFTEST" = 1 ]; then
  if [ "$PC1" = "$PC0" ]; then
    echo "SELFTEST-INVERTED: no decay kept the previous colour (PC0=$PC0 PC1=$PC1); the inverted assertion expected a change"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$PC1" = "$PC0" ] || fail "a non-decaying leaf changed the particle colour: before=$PC0 after=$PC1"
fi
ctl command "gamerule random_tick_speed 1000" >/dev/null
wait_gone $DLX $DLY $DLZ || fail "distance-7 leaf never decayed in the decay-leaf tint leg"
ctl wait 10 >/dev/null
PC2=$(particle_color_readout); echo "PC2=$PC2 decay"
[ -n "$PC2" ] || fail "no particle colour readout after the decay"
if [ "$SELFTEST" = 1 ]; then
  if close_rgb "$PC2" "0.250656,0.370200,0.170801" 1e-4; then
    echo "SELFTEST-INVERTED: the decay burst carried the tinted colour (PC2=$PC2); the inverted assertion expected another colour"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  close_rgb "$PC2" "0.250656,0.370200,0.170801" 1e-4 \
    || fail "the decay burst particle colour $PC2 is not the tinted oak colour (previous $PC1)"
  [ "$PC2" != "$PC1" ] || fail "the decay burst did not change the colour (PC1=PC2=$PC2): the read proves nothing"
fi

say "leg 4c break tint: a mined leaf's burst carries the tinted colour"
# The break burst now runs on the client (the client's own predicted break is
# the block-state change that queues it), so its particles resolve the same
# texture-average tint as the ambient and decay ones. 3d left the isolation in
# force: leafSpawnRate 0 (only the burst spawns a leaf), snowflakeSpawnRate 0,
# maxDecayLeaves 30 and random ticks frozen.
BX2=$((PX+4)); BY2=$((FY+2)); BZ2=$((PZ+2))
ctl command "fill $((BX2-1)) $BY2 $((BZ2-1)) $((BX2+1)) $((BY2+2)) $((BZ2+1)) minecraft:air" >/dev/null
ctl tp "$PX.5" "$((FY+1)).0" "$PZ.5" >/dev/null
PCB0=$(particle_color_reset); echo "PCB0=$PCB0 previous-colour"
[ "$PCB0" = "1.000000,1.000000,1.000000" ] || fail "the colour reset did not read white: $PCB0"
# The hit burst is a plain binomial over 3 trials, so one mined leaf can roll
# zero and leave the colour white; mine up to eight until a burst spawns
# (eight all-zero rolls have probability (1/8)^8).
PCB1=$PCB0
for attempt in $(seq 1 8); do
  ctl setblock $BX2 $BY2 $BZ2 'minecraft:oak_leaves[persistent=true,distance=1,waterlogged=false]' >/dev/null
  ctl look-at-block $BX2 $BY2 $BZ2 >/dev/null
  ctl wait 5 >/dev/null
  ctl break $BX2 $BY2 $BZ2 --timeout 20 >/dev/null || fail "ctl break of the tinted break leaf failed"
  ctl wait 10 >/dev/null
  PCB1=$(particle_color_readout); echo "PCB1=$PCB1 break attempt=$attempt"
  [ -n "$PCB1" ] || fail "no particle colour readout after the break"
  [ "$PCB1" != "$PCB0" ] && break
done
if [ "$SELFTEST" = 1 ]; then
  if close_rgb "$PCB1" "0.250656,0.370200,0.170801" 1e-4; then
    echo "SELFTEST-INVERTED: the break burst carried the tinted colour (PCB1=$PCB1); the inverted assertion expected another colour"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  close_rgb "$PCB1" "0.250656,0.370200,0.170801" 1e-4 \
    || fail "the break burst particle colour $PCB1 is not the tinted oak colour (previous $PCB0)"
  [ "$PCB1" != "$PCB0" ] || fail "the break burst did not change the colour (PCB0=PCB1=$PCB1): the read proves nothing"
fi

say "leg 4c2 break tint differential: a placed leaf that is not mined keeps the previous colour"
BX3=$((PX-4)); BY3=$((FY+2)); BZ3=$((PZ+2))
ctl setblock $BX3 $BY3 $BZ3 'minecraft:oak_leaves[persistent=true,distance=1,waterlogged=false]' >/dev/null
PCB2=$(particle_color_reset); echo "PCB2=$PCB2 previous-colour"
[ "$PCB2" = "1.000000,1.000000,1.000000" ] || fail "the colour reset did not read white: $PCB2"
ctl wait 100 >/dev/null
PCB3=$(particle_color_readout); echo "PCB3=$PCB3 no-break"
[ -n "$PCB3" ] || fail "no particle colour readout in the break-tint differential"
if [ "$SELFTEST" = 1 ]; then
  if [ "$PCB3" = "$PCB2" ]; then
    echo "SELFTEST-INVERTED: the unmined leaf kept the previous colour (PCB2=$PCB2 PCB3=$PCB3); the inverted assertion expected a change"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$PCB3" = "$PCB2" ] || fail "an unmined leaf changed the particle colour: before=$PCB2 after=$PCB3"
fi
ctl setblock $BX3 $BY3 $BZ3 minecraft:air >/dev/null

say "leg 4c3 exact break readout: a predicted oak break plans the leaf burst for the destroyed state"
# The exact hook is the breaking client's own predicted break: its record names
# the state read before the removal and the bursts the plan ran.
last_break_readout >/dev/null
LBX=$((PX+2)); LBY=$((FY+2)); LBZ=$((PZ-2))
ctl command "fill $((LBX-1)) $LBY $((LBZ-1)) $((LBX+1)) $((LBY+2)) $((LBZ+1)) minecraft:air" >/dev/null
ctl setblock $LBX $LBY $LBZ 'minecraft:oak_leaves[persistent=true,distance=1,waterlogged=false]' >/dev/null
ctl tp "$PX.5" "$((FY+1)).0" "$PZ.5" >/dev/null
ctl look-at-block $LBX $LBY $LBZ >/dev/null
ctl wait 5 >/dev/null
ctl break $LBX $LBY $LBZ --timeout 20 >/dev/null || fail "ctl break of the exact-break oak leaf failed"
ctl wait 10 >/dev/null
LB1=$(last_break_readout); echo "LB1=$LB1 exact-break-oak"
if [ "$SELFTEST" = 1 ]; then
  if grep -q '^state=minecraft:oak_leaves.* leaf=1 ' <<<"$LB1"; then
    echo "SELFTEST-INVERTED: the exact oak break planned the leaf burst (LB1=$LB1); the inverted assertion expected none"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  grep -q '^state=minecraft:oak_leaves.* leaf=1 ' <<<"$LB1" \
    || fail "the exact oak break did not name the leaf state and plan the leaf burst: $LB1"
fi

say "leg 4c4 exact break readout control: a predicted stone break plans nothing"
ctl setblock $LBX $LBY $LBZ minecraft:stone >/dev/null
ctl look-at-block $LBX $LBY $LBZ >/dev/null
ctl wait 5 >/dev/null
ctl break $LBX $LBY $LBZ --timeout 20 >/dev/null || fail "ctl break of the control stone failed"
ctl wait 10 >/dev/null
LB2=$(last_break_readout); echo "LB2=$LB2 exact-break-stone"
if [ "$SELFTEST" = 1 ]; then
  if grep -q '^state=minecraft:stone leaf=0 snow=0$' <<<"$LB2"; then
    echo "SELFTEST-INVERTED: the exact stone break planned no burst (LB2=$LB2); the inverted assertion expected one"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  grep -q '^state=minecraft:stone leaf=0 snow=0$' <<<"$LB2" \
    || fail "the exact stone break planned a burst: $LB2"
fi

say "leg 4d break burst binomial: 40 mined leaves, a zero roll is allowed and none passes 3"
# Isolation is still in force from 3d/4c: leafSpawnRate 0 (no ambient shed),
# snowflakeSpawnRate 0 (no snow burst), random ticks frozen (no decay burst), so
# a mined persistent oak leaf is the only source of the spawned count in each
# window. Upstream's hit callback is a plain binomial over 3 trials: a break may
# shed nothing (the zero roll) and never more than 3.
FLAT=0; BB_TOTAL=0
for i in $(seq 0 39); do
  BXX=$((PX - 3 + i % 7)); BYY=$((FY + 3 + i / 35)); BZZ=$((PZ - 2 + (i / 7) % 5))
  ctl setblock $BXX $BYY $BZZ 'minecraft:oak_leaves[persistent=true,distance=1,waterlogged=false]' >/dev/null
  ctl look-at-block $BXX $BYY $BZZ >/dev/null
  ctl wait 3 >/dev/null
  BB_PRE=$(spawned)
  ctl break $BXX $BYY $BZZ --timeout 20 >/dev/null || fail "ctl break of leaf $i failed"
  ctl wait 10 >/dev/null
  BB_POST=$(spawned)
  [ -n "$BB_PRE" ] && [ -n "$BB_POST" ] || fail "readout gave no parsed count at break $i (PRE=$BB_PRE POST=$BB_POST)"
  BB_GROWTH=$((BB_POST - BB_PRE))
  echo "break-binomial $i: PRE=$BB_PRE POST=$BB_POST growth=$BB_GROWTH"
  [ "$BB_GROWTH" -ge 0 ] || fail "the spawned count went backwards at break $i: $BB_PRE -> $BB_POST"
  [ "$BB_GROWTH" -le 3 ] || fail "a mined leaf shed more than BREAK_TRIALS (3) at break $i: $BB_PRE -> $BB_POST"
  [ "$BB_GROWTH" -eq 0 ] && FLAT=$((FLAT + 1))
  BB_TOTAL=$((BB_TOTAL + BB_GROWTH))
done
echo "break-binomial window: breaks=40 flat=$FLAT total=$BB_TOTAL"
[ "$BB_TOTAL" -le 120 ] || fail "the 40-break window total $BB_TOTAL is outside the binomial range 0..=120"
if [ "$SELFTEST" = 1 ]; then
  if [ "$FLAT" -ge 1 ]; then
    echo "SELFTEST-INVERTED: $FLAT of 40 mined leaves shed nothing (the zero roll); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$FLAT" -ge 1 ] || fail "40 mined leaves every one shed at least one particle: the zero roll never happened (a +1 floor?)"
fi

ctl command "gamerule random_tick_speed 3" >/dev/null
set_config leafSpawnRate 10
wait_config leafSpawnRate 10
set_config maxDecayLeaves 9
wait_config maxDecayLeaves 9
set_config snowflakeSpawnRate 30
wait_config snowflakeSpawnRate 30

say "leg 11 modded leaf ids: a #minecraft:leaves-tagged block sheds, its untagged twin does not"
# The scratch content dev-mod declared two blocks on the vanilla oak_leaves
# template; only flprobe:tagged_leaves is in the leaves tag. The chance readout
# proves the plan first: the tagged id takes the regular base, the untagged
# twin stays at zero (leaf_kind knows neither id).
CHT=$(chance_readout flprobe:tagged_leaves); echo "CHT=$CHT"
CHP=$(chance_readout flprobe:plain_leaves); echo "CHP=$CHP"
[ -n "$CHT" ] && [ -n "$CHP" ] || fail "no chance readout for the probe blocks (CHT=$CHT CHP=$CHP)"
if [ "$SELFTEST" = 1 ]; then
  if grep -q 'base=0.013333' <<<"$CHT"; then
    echo "SELFTEST-INVERTED: the tagged probe planned the regular base ($CHT); the inverted assertion expected no chance"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  grep -q 'base=0.013333' <<<"$CHT" || fail "the tagged probe did not get the regular base chance: $CHT"
fi
if [ "$SELFTEST" = 1 ]; then
  if grep -q 'base=0.000000' <<<"$CHP"; then
    echo "SELFTEST-INVERTED: the untagged probe stayed at zero ($CHP); the inverted assertion expected a chance"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  grep -q 'base=0.000000' <<<"$CHP" || fail "the untagged probe planned a spawn: $CHP"
fi
# Freeze random ticks: a probe leaf at distance 1 does not decay, but any
# leftover decaying leaf would burst particles into the windows. The 220-tick
# drain lets every particle spawned before the windows expire (lifetime 200).
ctl command "gamerule random_tick_speed 0" >/dev/null
canopy minecraft:air $((FY+4))
ctl wait 220 >/dev/null
canopy 'flprobe:tagged_leaves[persistent=false,distance=1,waterlogged=false]' $((FY+4))
MT0=$(spawned); echo "MT0=$MT0 tagged-baseline"
ctl wait 400 >/dev/null
MT1=$(spawned); echo "MT1=$MT1 tagged"
[ -n "$MT0" ] && [ -n "$MT1" ] || fail "readout gave no parsed count in the tagged leg (MT0=$MT0 MT1=$MT1)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$MT1" -gt "$MT0" ]; then
    echo "SELFTEST-INVERTED: the tagged canopy shed particles (MT0=$MT0 MT1=$MT1); the inverted assertion expected no growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$MT1" -gt "$MT0" ] || fail "a #minecraft:leaves-tagged block shed nothing: MT0=$MT0 MT1=$MT1"
fi
canopy 'flprobe:plain_leaves[persistent=false,distance=1,waterlogged=false]' $((FY+4))
MU0=$(spawned); echo "MU0=$MU0 untagged-baseline"
ctl wait 400 >/dev/null
MU1=$(spawned); echo "MU1=$MU1 untagged"
[ -n "$MU0" ] && [ -n "$MU1" ] || fail "readout gave no parsed count in the untagged leg (MU0=$MU0 MU1=$MU1)"
if [ "$SELFTEST" = 1 ]; then
  if [ "$MU1" = "$MU0" ]; then
    echo "SELFTEST-INVERTED: the untagged twin stayed flat (MU0=$MU0 MU1=$MU1); the inverted assertion expected growth"
    INVERSIONS=$((INVERSIONS+1))
  fi
else
  [ "$MU1" = "$MU0" ] || fail "the untagged twin shed particles: before=$MU0 after=$MU1"
fi
canopy minecraft:air $((FY+4))
ctl command "gamerule random_tick_speed 3" >/dev/null

INVERTED="ambient shed, probe column, snow shed, snow differential, config zero, config thirty, enabled gate, snow break, snow-break differential, starting radius, starting radius far, spawner stone, spawner state match, spawner state mismatch, spawner zero factor, leaf settings factor, leaf settings differential, leaf settings conifer, leaf settings conifer regular, conifer shed, conifer kind split, conifer zero, conifer zero regular, wind end, wind disabled, wind coefficient, tint stone, tint particle colour, leaf size default, leaf size scaled, particle motion dy, particle motion fade, particle motion kind, conifer frame set, decay factor one, decay factor doubled, decay snow, decay snow differential, decay leaf tint, decay leaf tint differential, break tint, break tint differential, break binomial zero roll, tagged probe chance, untagged probe chance, modded tagged shed, modded untagged flat, exact break oak, exact break stone"
if [ "$SELFTEST" = 1 ]; then
  echo "SELFTEST: $INVERSIONS inverted assertion(s) failed as required ($INVERTED); this run exits 1 by design"
  [ "$INVERSIONS" -ge 50 ] || fail "SELFTEST: only $INVERSIONS inversion(s) failed; expected 50 ($INVERTED)"
  echo "FAIL: SELFTEST (selftest, must fail): $INVERSIONS inverted assertions failed as required ($INVERTED); exit 1 by design"
  exit 1
fi

say "leg 5 persistent excluded: dropFromPlayerPlacedBlocks = false sheds nothing"
set_config dropFromPlayerPlacedBlocks false
wait_config dropFromPlayerPlacedBlocks false
canopy 'minecraft:oak_leaves[persistent=true,distance=1,waterlogged=false]' $((FY+4))
C2P0=$(spawned); echo "C2P0=$C2P0 persistent-excluded-baseline"
ctl wait 200 >/dev/null
C2P1=$(spawned); echo "C2P1=$C2P1 persistent-excluded"
[ -n "$C2P0" ] && [ -n "$C2P1" ] || fail "readout gave no parsed count (C2P0=$C2P0 C2P1=$C2P1)"
[ "$C2P1" = "$C2P0" ] || fail "persistent canopy shed with dropFromPlayerPlacedBlocks=false: before=$C2P0 after=$C2P1"

say "leg 5b persistent included: the default true sheds (upstream default)"
set_config dropFromPlayerPlacedBlocks true
wait_config dropFromPlayerPlacedBlocks true
C2Q0=$(spawned); echo "C2Q0=$C2Q0 persistent-included-baseline"
ctl wait 200 >/dev/null
C2Q1=$(spawned); echo "C2Q1=$C2Q1 persistent-included"
[ -n "$C2Q0" ] && [ -n "$C2Q1" ] || fail "readout gave no parsed count (C2Q0=$C2Q0 C2Q1=$C2Q1)"
[ "$C2Q1" -gt "$C2Q0" ] || fail "persistent canopy shed nothing with dropFromPlayerPlacedBlocks=true: before=$C2Q0 after=$C2Q1"

say "leg 3 decay: isolated distance-7 leaf decays and bursts"
canopy minecraft:air $((FY+4))
ctl command "gamerule random_tick_speed 1000" >/dev/null
DX=$((PX+3)); DY=$((FY+3)); DZ=$PZ
C3B=$(spawned); echo "C3B=$C3B pre-decay"
ctl setblock $DX $DY $DZ 'minecraft:oak_leaves[persistent=false,distance=7,waterlogged=false]' >/dev/null
ctl wait 2 >/dev/null
GOT=$(ctl block $DX $DY $DZ | jq -r '.block // "unknown"')
echo "decay target first readback: $GOT"
GONE=0
case "$GOT" in *oak_leaves*) : ;; *) GONE=1; echo "decay leaf already gone at first readback" ;; esac
for i in $(seq 1 40); do
  [ "$GONE" = 1 ] && break
  ctl wait 10 >/dev/null
  NOW=$(ctl block $DX $DY $DZ | jq -r '.block // "unknown"')
  case "$NOW" in *oak_leaves*) : ;; *) GONE=1; echo "decay leaf gone after $((i*10+2)) ticks: now $NOW"; break ;; esac
done
[ "$GONE" = 1 ] || fail "distance-7 leaf never decayed under random_tick_speed 1000"
C4=$(spawned); echo "C4=$C4 post-decay"
[ "$C4" -gt "$C3B" ] || fail "decayed leaf spawned no particles: before=$C3B after=$C4"

say "leg 4 break: mining a leaf block bursts particles"
BX=$((PX-3)); BY=$((FY+2)); BZ=$PZ
ctl tp "$PX.5" "$((FY+1)).0" "$PZ.5" >/dev/null
C4B=$(spawned); echo "C4B=$C4B pre-break"
# The hit burst is a plain binomial over 3 trials: one mined leaf can roll
# zero. Mine up to eight until a burst spawns (P(all zero) = (1/8)^8).
C5=$C4B
for attempt in $(seq 1 8); do
  ctl setblock $BX $BY $BZ 'minecraft:oak_leaves[persistent=false,distance=1,waterlogged=false]' >/dev/null
  ctl look-at-block $BX $BY $BZ >/dev/null
  ctl wait 5 >/dev/null
  ctl break $BX $BY $BZ --timeout 20 >/dev/null || fail "ctl break of the leaf block failed"
  ctl wait 10 >/dev/null
  GOT=$(ctl block $BX $BY $BZ | jq -r '.block // "unknown"')
  case "$GOT" in *oak_leaves*) fail "leaf block still present after break: $GOT" ;; esac
  C5=$(spawned); echo "C5=$C5 post-break attempt=$attempt"
  [ "$C5" -gt "$C4B" ] && break
done
[ "$C5" -gt "$C4B" ] || fail "broken leaf spawned no particles: before=$C4B after=$C5"

say "leg 4b break gate: spawnBreakingLeaves = false silences a mined leaf"
# Upstream gates the hit burst on the block's LeafSettingsEntry.spawnBreakingLeaves.
# dropFromPlayerPlacedBlocks=false keeps the persistent canopy (and the probe
# leaf) from shedding ambient particles into the window, so only the burst moves.
set_config dropFromPlayerPlacedBlocks false
wait_config dropFromPlayerPlacedBlocks false
set_config leafSettings '[{ id = "minecraft:oak_leaves", spawnRateFactor = 1.0, isConiferBlock = false, spawnBreakingLeaves = false }]'
wait_config_has 'leafSettings=minecraft:oak_leaves'
# mine_counts <x> <y> <z>: place one persistent oak leaf, mine it, print "PRE POST".
mine_counts() {
  local x=$1 y=$2 z=$3 pre post
  ctl setblock "$x" "$y" "$z" 'minecraft:oak_leaves[persistent=true,distance=1,waterlogged=false]' >/dev/null
  ctl tp "$PX.5" "$((FY+1)).0" "$PZ.5" >/dev/null
  ctl look-at-block "$x" "$y" "$z" >/dev/null
  ctl wait 5 >/dev/null
  pre=$(spawned)
  ctl break "$x" "$y" "$z" --timeout 20 >/dev/null || echo "break-failed"
  ctl wait 10 >/dev/null
  post=$(spawned)
  echo "$pre $post"
}
GX=$((PX-2)); GY=$((FY+2)); GZ=$PZ
read -r G0 G1 <<<"$(mine_counts $GX $GY $GZ)"
echo "break-gated: PRE=$G0 POST=$G1"
[ -n "$G0" ] && [ -n "$G1" ] || fail "readout gave no parsed count in the gated break leg (G0=$G0 G1=$G1)"
[ "$G1" = "$G0" ] || fail "a leaf with spawnBreakingLeaves=false burst leaves: before=$G0 after=$G1"
set_config leafSettings '[]'
wait_config_settings_empty
H0=; H1=
for attempt in $(seq 1 8); do
  read -r H0 H1 <<<"$(mine_counts $((GX+4)) $GY $GZ)"
  [ -n "$H0" ] && [ -n "$H1" ] || fail "readout gave no parsed count in the break differential (H0=$H0 H1=$H1)"
  [ "$H1" -gt "$H0" ] && break
  echo "break-differential attempt $attempt rolled zero (PRE=$H0 POST=$H1); mining another leaf"
done
echo "break-differential: PRE=$H0 POST=$H1"
[ "$H1" -gt "$H0" ] || fail "eight mined leaves with the default entry burst nothing: before=$H0 after=$H1"
set_config dropFromPlayerPlacedBlocks true
wait_config dropFromPlayerPlacedBlocks true

say "leg 6 options page: the native settings edit the config file"
# Upstream registers Cloth Config's screen over its JSON config; Horizon's
# counterpart is the mod's page in Options > Mods. Drive it with ctl: open the
# page, search the mod, open its Config page, read the widget dump, flip the
# Enabled toggle off and back on, and read each value from the persisted
# per-key settings file and from the config file the toggle writes.
OPT_REPLY=$(timeout 30 "$CTL" --socket "$SOCK" options mods 2>&1 || true)
echo "options mods reply: $OPT_REPLY"
# The world is paused behind the options screen, so `ctl wait` (tick-based)
# would hang; settle in wall-clock time instead.
sleep 3
ui_dump() { timeout 30 "$CTL" --socket "$SOCK" ui 2>/dev/null || true; }
SEARCH_REPLY=$(timeout 30 "$CTL" --socket "$SOCK" click field-0 2>&1 || true)
echo "click search field reply: $SEARCH_REPLY"
for ch in f a l l i n g l e a v e s; do
  timeout 10 "$CTL" --socket "$SOCK" key "$ch" tap >/dev/null 2>&1 || true
done
sleep 2
UI=$(ui_dump)
echo "--- mods list ui dump ---"
echo "$UI"
CONFIG_ENABLED=$(jq -r '[.widgets[]? | select(.label == "Config") | .enabled] | first // empty' <<<"$UI" 2>/dev/null || true)
echo "Config button enabled: $CONFIG_ENABLED"
if [ "$CONFIG_ENABLED" != "true" ]; then
  ROW_REPLY=$(timeout 30 "$CTL" --socket "$SOCK" click-at 86 48 2>&1 || true)
  echo "click first row reply: $ROW_REPLY"
  sleep 2
fi
CFG_REPLY=$(timeout 30 "$CTL" --socket "$SOCK" click-button "Config" 2>&1 || true)
echo "click Config reply: $CFG_REPLY"
sleep 3
UI=$(ui_dump)
echo "--- settings ui dump ---"
echo "$UI"
grep -qF "Falling Leaves Enabled" <<<"$UI" \
  || fail "the settings page has no 'Falling Leaves Enabled' row (ui: $(head -c 600 <<<"$UI"))"
grep -qF "Snowflake Spawn Rate" <<<"$UI" || fail "the settings page has no 'Snowflake Spawn Rate' row"
ctl screenshot "$SHOT_DIR/options-settings.png" >/dev/null 2>&1 || say "screenshot unavailable"
ls -l "$SHOT_DIR/options-settings.png" 2>/dev/null || true
click_toggle() { # click_toggle <label>: button by label, else by widget id from the dump
  local reply id
  reply=$(timeout 30 "$CTL" --socket "$SOCK" click-button "$1" 2>&1 || true)
  echo "click-button $1 reply: $reply"
  sleep 2
  if grep -q '"error"' <<<"$reply"; then
    id=$(ui_dump | jq -r --arg l "$1" '[.widgets[]? | select(.label == $l) | .id] | first // empty' 2>/dev/null || true)
    echo "fallback widget id for $1: $id"
    if [ -n "$id" ]; then
      reply=$(timeout 30 "$CTL" --socket "$SOCK" click "$id" 2>&1 || true)
      echo "click $id reply: $reply"
      sleep 2
    fi
  fi
}
click_toggle "Falling Leaves Enabled"
SETTINGS_DIR=$(find "$SCRATCH" -type d -path '*/.horizon-mod-data/fallingleaves' -print -quit 2>/dev/null || true)
[ -n "$SETTINGS_DIR" ] || fail "no .horizon-mod-data/fallingleaves settings dir after the toggle"
ls -la "$SETTINGS_DIR" 2>/dev/null || true
grep -qx 'false' "$SETTINGS_DIR/enabled" || fail "the enabled setting did not persist false (dir: $(ls "$SETTINGS_DIR" 2>/dev/null))"
sleep 2
grep -q '^enabled = false$' "$CFG" || fail "the toggle did not write enabled = false to the config file: $(grep '^enabled' "$CFG" 2>/dev/null | head -n1)"
click_toggle "Falling Leaves Enabled"
grep -qx 'true' "$SETTINGS_DIR/enabled" || fail "the enabled setting did not flip back to true"
sleep 2
grep -q '^enabled = true$' "$CFG" || fail "the toggle did not write enabled = true back: $(grep '^enabled' "$CFG" 2>/dev/null | head -n1)"
SCREEN_NOW=$(ctl state 2>/dev/null | jq -r '.screen // empty' || true)
for _try in 1 2 3 4 5; do
  [ "$SCREEN_NOW" = "playing" ] && break
  for lbl in Done Back; do
    EXIT_REPLY=$(timeout 30 "$CTL" --socket "$SOCK" click-button "$lbl" 2>&1 || true)
    echo "exit click-button $lbl reply: $EXIT_REPLY"
    sleep 2
    SCREEN_NOW=$(ctl state 2>/dev/null | jq -r '.screen // empty' || true)
    [ "$SCREEN_NOW" = "playing" ] && break
  done
  [ "$SCREEN_NOW" = "playing" ] && break
  ctl key esc tap >/dev/null 2>&1 || true
  sleep 2
  SCREEN_NOW=$(ctl state 2>/dev/null | jq -r '.screen // empty' || true)
done
[ "$SCREEN_NOW" = "playing" ] || fail "leaving the options page did not return to playing (screen: $SCREEN_NOW)"
ctl wait 4 >/dev/null
wait_config enabled true
echo "OK: the settings page edited the config file through config_files"

ctl quit >/dev/null 2>&1 || true
echo "PASS: counts baseline=$C0 stone=$C1 oak=$C2 persistent=$C2P1 persistent-included=$C2Q1 decay=$C4 break=$C5 snow-break=$SB_GROWTH config-zero=$SNG1 config-thirty=$SNG3 conifer=$CO1 conifer-zero=$CO3 decay-snow=$DSN1 decay-snow-diff=$DSN3"
exit 0
