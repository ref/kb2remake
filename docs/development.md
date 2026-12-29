# For developers

## Where is what

- `src/rules/`: the whole game without a screen, ported from the reconstructed
  Pascal sources of the original: https://github.com/pavel-voronin/kb2. `ui.rs` is
  what the rules ask from a player, `turn.rs` is one turn, `battle/` is the
  battlefield.
- `src/player.rs`: the player at the screen; in `player/` the start menu, the way
  over the map and the answers to the rules from keys and the mouse.
  `src/input.rs`: keys, also scripted ones for pictures. `src/settings.rs`: the
  settings. `src/own_rules.rs`: the window of the own rules.
- `src/view.rs`, `src/terrain.rs`, `src/terrain.frag`, `src/decor.rs`,
  `src/sprites.rs`: the map, its layers in `view/`. `src/battle_view.rs` and
  `battle_view/`: the battlefield. `src/pixels.rs`: pictures made of pixels.
  `src/effects.rs`: spells. `src/hud.rs`: panels and windows.
- `src/demo.rs`: looking around without playing (`--demo`). `src/arena.rs`: the test
  battles (`--arena`). `src/palette.rs`: the common colours of the crisp looks.
- `src/sound.rs`: the sounds of the PC speaker. `src/saves.rs`: saved games, kept by
  `src/disk.rs` in files and by `src/web.rs` in the storage of a browser.
- `assets/lang/`: all texts, one file for each language. Files on the disk win over
  the built-in ones, so a corrected word needs only a restart.
- `assets/original/`: pictures converted from the original game. The rights belong
  to its author, Sergey Prokofiev, see `THIRD-PARTY.md`.
- `assets/ready/`: the new pictures, built into the game. `src/bake.rs` makes them
  from the large ones of `assets/hd/`. Those take 88 MB, the game itself does not need
  them, and they are not in the public repository.
- `assets/icon/`: the icon of the program, made by `tools/make_icon.swift` from the large
  title picture. `build.rs` puts it into the program for Windows.

The decisions and their reasons are in `decisions.md`, every difference from the
original in `changes-from-1993.md`, what was odd and was kept in `oddities.md`.

## The rules must stay the same

No behaviour in `src/rules` changes without a switch of its own that is off in the
rules of 1993. The order in which random numbers are drawn is a part of the rules. A
test plays long games with the ready sets of rules and compares them with known results.

## Tests

    cargo test                                             # rules, texts, windows
    cargo test --release long -- --ignored --nocapture     # hundreds of random games

With the large pictures in `assets/hd/`:

    cargo test --release bake_pictures -- --ignored        # after a change of them
    cargo test --release ready_pictures -- --ignored       # are the small ones up to date?

## Builds

`.github/workflows/build.yml` builds and tries the game for Mac, Windows and Linux. It
is started by a tag such as `v1.0`, on the page "Actions", or by hand:

    gh workflow run build.yml

## The browser version

The same game built as WebAssembly. Once: `rustup target add wasm32-unknown-unknown`.

    tools/build_web.sh                                     # only builds, into target/web
    python3 -m http.server 8027 --bind 127.0.0.1 --directory target/web

Then open http://localhost:8027. `.github/workflows/web.yml` publishes it at
https://ref.github.io/kb2remake/, by the same tags as the programs or by hand:

    gh workflow run web.yml

The page is in `web/`; `web/page.js` gives the game its
storage, the language of the browser and the end of the full screen.

Saved games belong to the site, here `https://ref.github.io`, which all project pages
of an account share. At another address, also `http` instead of `https`, the player finds
none. They go when the player clears the data of the site, and Safari removes them after
a week without a visit. One takes about 200 KB, and browsers give a site some 5 MB.

## Pictures without playing

The other options are described in `src/dev.rs`:

    cargo run --release -- --screenshot town.png --seed 5 --rich --near 7 --keys Up
