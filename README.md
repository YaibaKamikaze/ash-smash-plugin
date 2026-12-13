# Ash Crimson for Super Smash Bros. Ultimate — moveset plugin

Source code of the moveset plugin (`plugin.nro`) from the **Ash Crimson** mod for Super Smash Bros. Ultimate 13.0.5.
Ash (from The King of Fighters XV) is his own character on the character select screen: he lives on Terry's added
costume slots **c56-c63** (registered through The CSK Collection API), and vanilla Terry is left untouched.

This repository is **code only**. The mod's models, animations, sounds and UI are not here; get the playable mod
from its GameBanana page.

## What the plugin does

Everything Ash does differently from Terry, only on slots c56-c63 (one Smashline agent gated with `set_costume`;
no hooks):

| File | What it does |
|---|---|
| `lib.rs` | entry point: CSS entry, KOF series and announcer call via The CSK Collection API; installs everything; the one per-frame callback |
| `gates.rs` | what may start: Terry's command inputs and GO supers are refused (only the up-B charge input stays); side-B once per airtime, no second up-B after a ground up-B |
| `normals.rs` | jab, tilts (incl. the back tilt and the chained down tilt), smash attacks, dash attack, aerials |
| `phase2.rs` | normal cancels and chains: jab into side tilt, back tilt, down tilt chain, down air and up tilt cancels |
| `facing.rs` | turning like Terry's 1-on-1 logic: he finishes an action, uses the held direction, then turns; rolls keep their facing (the forward roll doesn't turn him; behind the opponent a roll is re-chosen facing them) |
| `ventose.rs` | neutral-B **Ventôse**: a cloned crescent projectile, a second one when held, an air stall |
| `germinal.rs` | side-B **Germinal Caprice** (ground) and an **air dash** (air) with up-B / aerial cancels and a wavedash |
| `nivose.rs` | up-B **Nivôse**: a rising multi-hit flip kick, higher when held |
| `genie.rs` | down-B **Génie** (ground): an aimable flame orb that waits like a mine |
| `dive.rs` | down-B in the air: a dive kick that bounces on hit and can be jump-cancelled |
| `grabs.rs`, `throws.rs` | grab and pummel, and his four throws with KOF's thrown animations |
| `climax.rs` | Final Smash: his KOF XV Climax on Terry's own Final Smash - Terry's Triple Geyser catch, then the cutscene with Ash's motions, KOF's cameras, Terry's effects in Ash's flame colour and green fire on the opponent |
| `common.rs` | shared helpers: per-player state, status boilerplate, hitboxes, green / black flames and trails |

Comments mention motion frames, KOF animation names and the like; the animations themselves are part of the mod,
not this repository.

## Building

Requirements: Rust with [cargo-skyline](https://github.com/jam1garner/cargo-skyline) (built with cargo-skyline
3.5.0 and its `skyline-v3` toolchain).

```sh
cargo skyline build --release
```

The output is `target/aarch64-skyline-switch/release/libash_plugin.nro`. Rename it to `plugin.nro` and put it in
the mod folder (`sd:/ultimate/mods/AshCrimson/plugin.nro`); ARCropolis loads a mod folder's `plugin.nro` by itself.

The plugin is built against **Smashline 2.0.1** (`Cargo.toml` pins the tag); the `libsmashline_plugin.nro` the
player has installed must be the same version.

## Runtime requirements

Same as the mod: Ozone, ARCropolis, NRO Hook, Smashline 2, lib_paramconfig and The CSK Collection, on Smash Ultimate
13.0.5.

## Credits

- Ash Crimson © SNK
- The King of Fighters XV (SNK)
- Pretty Ash model by Yuurei (https://gamebanana.com/mods/382774) - big thanks to Yuurei for permission to use her
  Ash model!
- Icons by Maderito
- Renders by CaptainCatro
- Sōnosuke Nagashiro is the voice actor for Ash; all the lines used are from the game.
- Victory theme: Saya Kamitani's theme (© Stardom)
- Announcer character call by JDLM
- Mod by Netro

This plugin was written with heavy help from an AI coding assistant (Claude); it is published so the code can be
read, checked and reused.

## License

The code in this repository is released under the [MIT License](LICENSE). It covers the code only; the characters,
games and music named above belong to their owners.
