# Falling Leaves — notes

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion,brainstorming; BeautifulRust/rust-best-practices

## Identity

- Port of Falling Leaves 1.17.1+1.21.1 (Fabric, client-only), upstream
  https://github.com/Fourmisain/fallingleaves @ `7b629fd58248ba64f52a75be9302de836036fe6d`
  (shallow analysis clone, deleted after these findings were recorded).
- Class `client-ui`, tier `client` (jar `fabric.mod.json` environment =
  client; no blocks/items/recipes in the jar). Ledger row:
  `fallingleaves,Falling Leaves,client-ui,client,MIT,pending,P2,,ports/fallingleaves`.
- Pin: Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, launcher 0.2.110, api 0.2.
  Version **0.1.0**, `kind`/side: native mod, `side = "both"` (integrated
  single-player runs the client ambient hook and the server bursts).

## Licence gate (first, before scaffold)

- Jar `fallingleaves-1.17.1+1.21.1.jar` from Modrinth project `WhbRG4iK`
  version `Y0zS16Bk`; sha1 `5210b4cb359a95c53580b1399f98e51ab0967cc5`
  (matches Modrinth), sha256
  `67e2071d6c25e2638573e6ee91a146b77e38d77edddbb26f45006ab878ebca77`,
  170,056 B, kept at `ports/_shared/licence-cache/fallingleaves-1.17.1+1.21.1.jar`.
- Licence text quoted: jar-root `LICENSE_fallingleaves` begins "The MIT
  License (MIT) / Copyright (c) 2020 RandomMcSomethin / Permission is hereby
  granted, free of charge, to any person obtaining a copy of this software
  and associated documentation files (the "Software"), to deal in the
  Software without restriction, including without limitation the rights to
  use, copy, modify, merge, publish, distribute, sublicense, and/or sell
  copies of the Software..."; `fabric.mod.json` `"license": "MIT"`;
  Modrinth API `license.id = "MIT"`, `source_url =
  https://github.com/Fourmisain/fallingleaves`.
- **Assets verdict: MIT covers the assets.** The jar carries one licence
  field and one LICENSE file for the whole distribution (code + assets, no
  separate assets licence or carve-out), so the particle textures/JSONs may
  carry. Jar-derived bytes in the package: **927 B** of PNG textures
  (5 regular + 3 conifer) + **356 B** of particle JSONs = **1,283 B**
  (JSONs carry an added `horizon:behaviour` block; textures byte-identical).
- Gates after the ledger row: `licence-gate.py fallingleaves` → MIT
  dispatchable, **EXIT:0**; `dispatch-gate.py fallingleaves` → MIT ok,
  "not on main: a first publication", **EXIT:0**.
- Registry re-check: `gh api .../contents/mods/fallingleaves.toml` → **404**
  (first publication route).
- Author repo: `gh repo view AdLf0208/fallingleaves` → not resolvable;
  `gh repo list AdLf0208 | grep -i fall` → no match. **Tier G skipped
  (no-repo); blocked(no author repo) for the hosted leg.** No repo created.
  Legs below ran the licensed local fallback (direct released-launcher
  0.2.110 `native-build`, template-equivalent export steps; bare
  `cargo horizon-mod` via PATH). `build-slot.sh`/`launcher-game.sh`
  stubs were not invoked for legs.

## Jar census (93 files, 281,304 B unpacked) and upstream behaviour

No blocks, items, recipes, loot, tags or worldgen — **there is no leaf-pile
block in this mod** (the brief's pile mention was re-derived as absent;
pile leg = not ported, no pin gap). Families upstream (from jar + source):

1. **Ambient shed** — `LeavesBlock.animateTick` mixin rolls
   `random.nextFloat() < modifiedSpawnChance` (base 0.01 at spawn rate 20;
   conifer base rate 0; per-block factor: vanilla leaf-particle-chance ratio,
   jungle/palm/shrubs 0) and spawns 1 particle outside the block
   (`y-0.1` when occluding), never with a leaf below or a collision in the
   column below (`minimumFreeSpaceBelow`, default 1). Gates: `enabled`,
   persistent (player-placed) leaves excluded by default, settings entry
   must exist.
2. **Particle kinds** — REGULAR `falling_leaf` (5 frames), CONIFER
   `falling_leaf_conifer` (conifer id list incl. `minecraft:spruce_leaves`),
   CHERRY (disabled by default upstream), VANILLA (untinted/subclass leaves
   call the vanilla `spawnLeafParticle`), FALLING_SNOW (snowy checks).
3. **Decay burst** — on `LeavesBlock.randomTick` removal, binomial over
   `maxDecayLeaves` (default 9) trials, spawned inside the block
   (single-player only upstream).
4. **Hit burst** — `AttackBlockCallback`: binomial 0..=3 leaves on hitting
   a leaf block (`leavesOnBlockHit`), binomial 0..=6 snow.
5. **Particle motion** — gravity 0.08+0.04r (`yd -= 0.04*gravity`/tick),
   wind approach `vel += (wind-vel)*coef/60` (coef 0.6..1.0), spin-up to
   ≤2.5 rot/s over 3–7 s, lifespan 200 ticks, fade last 16, size 0.1 (×1.5
   half the time), water buoyancy/friction, lava puff, tint = average leaf
   texture colour × block tint.
6. **Config/GUI/seasons/wind** — Cloth Config JSON + ModMenu screen,
   Fabric Seasons / Serene Seasons factors, wind system with dimension
   list, `leafSpawners` extra block states, vanilla cherry-petal rate
   factor.

## Pin surfaces (sdk 7ec3f5b) and the slice-1 subset

Present: `block_animate_tick` (client listen) + `ClientHost::add_particle`
+ `register_particle_providers`/`ParticleProvider` + `particle_key` sprite
sets; server `random_tick` (block part by `minecraft:leaves` tag) +
`LevelWriteHost::send_particles`; `break_block` + `LevelRef::send_particles`;
`block_state_string`/`state_string` property reads; `block_key`/
`block_in_tag`; `block_collision` (block-local boxes).

Landed subset (smallest faithful): ambient shed for the 9 vanilla regular
leaf ids + spruce conifer kind at upstream default chances (regular 0.01,
conifer 0, jungle/other 0), persistent gate, spawn just below the block,
collision-below approximation; decay burst (distance ≥7, not persistent,
binomial 9) and break burst (binomial 3, +1 base so a mined leaf always
sheds — deviation: upstream's hit burst can roll 0, ours floors at 1);
provider motion = gravity gather + sway + frame cycle + 16-tick fade over
200-tick life; `/fallingleaves spawned` readout (harness aid, upstream has
no command).

Recorded deviations / not ported: snow particles, cherry petal rate, wind,
seasons, config file/GUI, texture-average tinting, water/lava particle
interactions, spin/roll, leaf-size jitter (×1.5), `startingSpawnRadius`
(default 0), modded leaf ids on the client ambient path (server
decay/break use the `minecraft:leaves` tag and cover them), vanilla-
implementation leaves (oak etc. shed REGULAR here instead of vanilla
tinted particles), exact free-space check — `blocked(client-block-read)`:
no ClientHost block-at-pos read exists at this pin, approximated with the
below block's `block_collision` boxes in local coordinates (a leaf below
fills its box, so upstream's leaf-below rule is covered; the half-block
column depth is not exact).

## TDD

Runtime rules written test-first against stubs: RED recorded as
`8 failed; 3 passed` (classification + constants already right), then
implemented to GREEN: **11 passed**, clippy `-D warnings` clean, fmt clean.
Template baseline (registration/command shape) intact.

## In-game proof (local fallback ladder; hosted blocked(no author repo))

Build: released launcher 0.2.110 direct `native-build` (template recipe,
SDK channel `ports/_shared/sdk/7ec3f5b/channel`) → `native-7ec3f5b-2a6685d90242`,
`native-mods.json` horizon `7ec3f5b46c2c…`, mods `[fallingleaves]`,
left_out `[]`; export to `~/.cache/horizon-e2e/7ec3f5b/fallingleaves`
(ldd clean). Scenario in **The End** (no wild leaves; Overworld spawn
leaked wild-canopy spawns into differentials — measured +3..+7). Evidence
form is **parsed**: the mod counts accepted submissions per route; the
readout command returns the count and every assertion parses it. (An
earlier `client_particle_added` counter stayed 0 for the ambient route —
the hook-side key comparison across sides did not fire; submission
counting replaced it, stated here rather than hidden.)

Default leg (`e2e-default.log`, EXIT:0):

| leg | parsed evidence |
|---|---|
| baseline | `C0=0` |
| stone canopy (differential) | `C1=0` unchanged |
| oak canopy ambient | `C2=166` (`C1=0 → C2=166`) |
| persistent canopy | `C2B=192 → C3=192` unchanged |
| decay (distance=7 leaf gone) | `C3B=192 → C4=197` (+5) |
| break (mined leaf gone) | `C4B=197 → C5=201` (+4) |

`PASS: counts baseline=0 stone=0 oak=166 persistent=192 decay=197 break=201` + `EXIT:0`.
(One earlier default run read oak=170/persistent=191/decay=194/break=198;
counts vary run to run, equalities held every time.)

SELFTEST leg (`e2e-selftest.log`): `FAIL: SELFTEST: oak canopy spawned
particles (C1=7 C2=203); the inverted assertion expected no growth` +
`EXIT:1` — the assertion can fail. (C0=C1=7 that run: spawns accrued
during the Overworld→End switch before baseline.)

Screenshots (same runs, after ambient leg): read-opened both frames.
Frame 1 (upward under canopy, sha256
`98d39053a34fbde660190e116080cf2831f231ba9271a5f20ea97802a08d1e9c`) shows
the leaf canopy underside and chat `fallingleaves spawned=192`; frame 2
(side view, sha256 `4567cd45d00339e9287cc688762a560ab067c95bbc01d92b581651b8ff8cd089`,
final run `98164963de3568d0257bd843085396faf0493393bacf1d203cc65f4fc765502a`)
shows the canopy slab edge against the End sky and `spawned=166`. **No
particle pixels are claimable in either frame** (0.1-block dark sprites on
black sky); no visual claim is made — the parsed counter is the evidence.
PNGs deleted locally after verdict (never committed).

## Package

`ports/fallingleaves/fallingleaves.hmod`, built twice with identical
bytes: **20,957 B**, sha256
`eddf5ef8d62a51dc0a21be946f0518dc1790ac2dcd13f74bd272b4bb5e8e9a8d`
(earlier builds `d7788283…`/`095c1b50…` were superseded by the
counter/collision fixes and the README; the in-game legs ran the native
build of the same final `src/`).
`cargo horizon-mod check` → `fallingleaves 0.1.0 (native-mod, format
native-1/7ec3f5b…/e59da909…, for 26.3)`, EXIT:0 (MIT warning resolved by
shipping `LICENSE`). `fits --build 7ec3f5b` → `7ec3f5b made for`, EXIT:0.

## Coverage table

| jar family | status |
|---|---|
| Ambient leaf particles (regular + conifer kind/chance, persistent gate) | tested (ambient + persistent legs) |
| Decay burst | tested (decay leg) |
| Break/hit burst | tested (break leg; floor +1 deviation recorded) |
| Particle motion (gravity/sway/frame/fade/lifespan 200) | tested indirectly (provider registered; no visual claim — frames inconclusive) |
| Snow particles | not ported (slice 2 candidate) |
| Cherry petal rate factor | not ported |
| Wind system | not ported |
| Seasons compat | not ported |
| Config file + GUI (Cloth/ModMenu) | not ported |
| Texture-average tinting | not ported |
| Leaf piles | not ported — absent upstream (jar census: 0 blocks) |
| Vanilla-implementation leaf subclasses | deviation: REGULAR particles instead |
| `leafSpawners` extra states | not ported |

## Cleanup (slice end)

Export cache `~/.cache/horizon-e2e/7ec3f5b/fallingleaves`, superseded
native version `native-7ec3f5b-b6441b7f5294`, screenshot PNGs, and
`ports/fallingleaves/target` deleted (paths+sizes in the slice report);
licence-cache jar kept; upstream clone deleted after this file.
Status: **ported-partial** (subset above proven in game).
