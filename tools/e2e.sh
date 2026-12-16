#!/usr/bin/env bash
# In-game check for Falling Leaves slice 1 (flat SDK package, pin 7ec3f5b):
# leaf blocks shed falling-leaf particles.
#
# Evidence form (gate-stated): parsed, not pixels. The mod counts its own
# particles in the client `client_particle_added` hook; the readout command
# `/fallingleaves spawned` (player chat, because native commands bypass
# `ctl command`) reports that count, and every assertion below parses it.
# A screenshot is taken inside the same run after the ambient leg and
# read-opened by the agent; it is corroboration only, never the assertion.
#
# Legs (Overworld, offscreen creative, seeded scratch world):
#   0. baseline: no leaves anywhere near the player; count C0.
#   1. differential: a stone canopy overhead sheds nothing (count stays C0).
#   2. ambient: an oak-leaf canopy overhead (persistent=false) sheds
#      particles (count grows). Screenshot taken here.
#   3. decay: one isolated oak_leaves[distance=7,persistent=false] decays
#      under a fast random tick; the block is gone and the count grew.
#   4. break: the player mines an oak_leaves block; the count grew.
#   5. persistent control: ambient picks over a persistent canopy add
#      nothing beyond the ambient leg's own rate check (asserted by the
#      runtime unit tests; in game the persistent canopy replaces the
#      regular one and the count must not grow).
# SELFTEST=1 inverts leg 2 (asserts the count did NOT grow): must fail,
# naming the observed count, and exit 1.
#
# GAME must be a launcher native build carrying this package (template
# native-build recipe); CTL defaults to the shared pin pair's ctl.
set -uo pipefail
trap 'echo "EXIT:$?"' EXIT

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
CTL=${CTL:-$CLONE/ports/_shared/bin/horizon-7ec3f5b/horizon-ctl}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/tmp/opencode/fallingleaves-e2e.sock}
SELFTEST=${SELFTEST:-0}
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

ctl() { "$CTL" --socket "$SOCK" "$@"; }

say "launch offscreen creative seeded world"
ctl launch --game "$GAME" --world "$WORLD" --seed 20261105 --creative --offscreen --wait \
    --resources "$RES" >/dev/null || fail "launch failed"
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
  ctl messages 8 | jq -r '.chat[]' | grep -m1 -oE 'fallingleaves spawned=[0-9]+' | grep -oE '[0-9]+$' || echo ""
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
  [ "$C2" = "$C1" ] || fail "SELFTEST: oak canopy spawned particles (C1=$C1 C2=$C2); the inverted assertion expected no growth"
  echo "PASS (selftest vacuous - ERROR)"
  exit 1
fi
[ "$C2" -gt "$C1" ] || fail "oak canopy spawned no falling-leaf particles: C1=$C1 C2=$C2"

say "leg 5 persistent control: player-placed-style canopy sheds nothing new"
canopy 'minecraft:oak_leaves[persistent=true,distance=1,waterlogged=false]' $((FY+4))
C2B=$(spawned); echo "C2B=$C2B persistent-baseline"
ctl wait 300 >/dev/null
C3=$(spawned); echo "C3=$C3 persistent-canopy"
[ "$C3" = "$C2B" ] || fail "persistent canopy spawned particles: before=$C2B after=$C3 (expected unchanged)"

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
ctl setblock $BX $BY $BZ 'minecraft:oak_leaves[persistent=false,distance=1,waterlogged=false]' >/dev/null
ctl tp "$PX.5" "$((FY+1)).0" "$PZ.5" >/dev/null
ctl look-at-block $BX $BY $BZ >/dev/null
ctl wait 5 >/dev/null
C4B=$(spawned); echo "C4B=$C4B pre-break"
ctl break $BX $BY $BZ --timeout 20 >/dev/null || fail "ctl break of the leaf block failed"
ctl wait 10 >/dev/null
GOT=$(ctl block $BX $BY $BZ | jq -r '.block // "unknown"')
case "$GOT" in *oak_leaves*) fail "leaf block still present after break: $GOT" ;; esac
C5=$(spawned); echo "C5=$C5 post-break"
[ "$C5" -gt "$C4B" ] || fail "broken leaf spawned no particles: before=$C4B after=$C5"

ctl quit >/dev/null 2>&1 || true
echo "PASS: counts baseline=$C0 stone=$C1 oak=$C2 persistent=$C3 decay=$C4 break=$C5"
exit 0
