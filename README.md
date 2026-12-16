# Falling Leaves (Horizon port, slice 1)

A clean-room Rust port of Falling Leaves 1.17.1+1.21.1
(Fourmisain/fallingleaves, MIT) to Horizon 26.3 at pin `7ec3f5b`.
Client-side falling-leaf particles shed by leaf blocks: ambient display-tick
shed with upstream default chances (regular 0.01/pick, spruce conifer 0,
jungle 0; player-placed persistent leaves never shed), a decay burst when a
distance-7 leaf decays, and a burst when a leaf is mined. Particles drift
down with sway and fade over 200 ticks.

Readout (harness aid, not upstream): `/fallingleaves spawned` reports how
many particles the mod has submitted.

Not yet ported: snow particles, cherry petal rate, wind, seasons, the
config file/GUI, and texture-average tinting. See `notes.md` for the full
gate record, coverage table and deviations.

Licence: MIT (see `LICENSE`). The particle textures are the upstream
mod's, carried under its MIT licence (1,283 jar-derived bytes; see
`notes.md`).
