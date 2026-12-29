# KB2 Remake

**English** | [Русский](README.ru.md)

KB2 Remake is a remake of **King's Bounty 2**, a DOS game made in 1993 by Sergey Prokofiev
from Kharkov. The game is written anew for modern computers, the rules are the same. All of its
graphics are new: the map, the castles, the hero and every creature are redrawn. The old
graphics are still there, so you can play the new game or the one you remember from the nineties.

![The hero on the map, new graphics](docs/pictures/map-en.jpg)

## What the game is about

You are a knight with a small army and little time. You walk over the map tile by tile,
and battles are fought in turns on a small field, where troops move, strike, shoot and
fly.

There are five islands, contracts, sieges and warriors from peasants to dragons. And
there are five parts of an ancient map. When it is complete, a ship takes you to distant
Malgrimia.

Every new game makes another world, so you cannot win a second time from memory.

## What is in the remake

### Two kinds of graphics: new and 1993

Press `L` on the map to change between the new and the old graphics while you play.

| 1993 | Remake |
| --- | --- |
| ![The map, graphics of 1993](docs/pictures/map-1993-en.jpg) | ![The map, new graphics](docs/pictures/map-en.jpg) |
| ![A battle, graphics of 1993](docs/pictures/battle-1993-en.jpg) | ![A battle, new graphics](docs/pictures/battle-en.jpg) |

On the left is the game "as in 1993". Its battle screen was compared pixel by pixel
with the original running in an emulator: the field, the troops and the texts are in the same
places. (The original speaks only Russian, the English words are new.) The map is drawn
with the pictures of 1993, but shows more of the land than it did then, because a modern
screen has room for it.

### The same rules

Creatures, prices, the strength of blows, the behaviour of enemies and even the chances
are counted as in 1993. The rules are ported from the reconstructed source code of the
game, not guessed.

### Without the old traps

The original could begin on a spot without a way out. Looking at your own army took a day.
You could pay and get nothing for it. In the modern version this is repaired. If you love
the oddities too, choose the game "as in 1993", which still has them.

The full list is in [Changes from the game of 1993](docs/changes-from-1993.md).

### Comforts

- You can play with the mouse: the first click shows the way, the second one sends the
  hero along it. In battle a click moves, strikes or shoots. The keys of 1993 work too.
- Hints show the health of every troop, the damage of a blow and where a troop can go.
  They can be switched off.
- There are English and Russian, full screen, a choice of speed and saves with names.
- The game runs on Windows, Mac and Linux by itself, without a DOS emulator.

## Play in the browser

**[Play now](https://ref.github.io/kb2remake/)**, there is nothing to download. You need a computer
with a keyboard. The games you save stay [in that browser](#where-the-saved-games-are).

## Download

Take the file for your system from the [Releases](../../releases) page. The game is one
file, there is nothing to install.

- **Windows:** start `kb2remake.exe`. If Windows warns about an unknown publisher, choose
  "More info", then "Run anyway".
- **Mac** (macOS 11 or newer, Intel and Apple chips): unpack `kb2remake-mac.zip` and open
  "KB2 Remake". The game is not signed with a paid certificate, so the Mac refuses the
  first time. Open System Settings, "Privacy & Security", and choose "Open Anyway".
- **Linux** (64-bit PC): `tar -xzf kb2remake-linux.tar.gz`, then `./kb2remake`. It needs X11
  or XWayland, OpenGL and ALSA, which most desktops have.

The game begins in the language of your system, Russian or English. Another choice is in
the settings, key `P`.

If something does not work, please open an [issue](../../issues).

## How to play

### Which game to choose

- **Modern version.** New graphics, the mouse, hints and the traps repaired. Begin with
  this one if you are not sure.
- **As in 1993.** The old rules, the old graphics and only the keys. Nothing but hangs,
  crashes and a few small things is repaired.
- **My own rules.** You decide what to repair and what to leave as it was. A tick means
  repaired, an empty box means as in 1993. The lower part of the window tells what the
  chosen line changes.

![The window "My own rules" at the start of a new game](docs/pictures/own-rules-en.jpg)

The rules stay until the game ends. The graphics, the mouse and the hints can be changed
at any time in the settings, key `P`.

Then choose a level. The first three are trainings with more gold and more time. Only the
last one, "The Game", can be won.

### First steps

1. A week has 200 days. A step takes one, a step on sand takes 30.
2. Find a town. It offers contracts, workers, a ship and a siege engine.
3. Visit the ruler of the island before you take castles there.
4. Hire warriors in the dwellings. Do not hire more than your leadership allows: they
   would stop obeying.
5. Sign a contract, buy the siege engine and take that castle. After three contracts
   signed on one island its ruler has a reward for you.
6. Leave a guard in your castles, or the enemy takes them back at the end of the week.

More in the [game FAQ](docs/faq.md). It gives away some secrets.

### Keys on the map

| Key | | Key | |
| --- | --- | --- | --- |
| Arrows | walk | `N` | sail to another island |
| `Space` | wait | `S` | save the game |
| `A` | army and reserve | `T` | call a tornado |
| `B` | cargo | `U` | magic |
| `C` | search for a spell | `V` | the hero |
| `D` | dismiss troops | `W` | call workers |
| `E` | end the week | `P` | settings |
| `I` | recall the contract | `L` | old or new graphics |
| `M` | map of the island | `F11` | full screen |
| `O` | all keys | `F10` | leave |

### Keys in battle

| Key | | Key | |
| --- | --- | --- | --- |
| Arrows | move the cursor | `A` | reserve |
| `M` | move the troop | `N` | next troop |
| `S` | shoot | `B` | hold to show your troops |
| `F` | fly | `E` | end the turn |
| `U` | magic | `F10` | flee and lose the army |
| `O` | all keys | | |

### Where the saved games are

| System | Folder |
| --- | --- |
| Mac | `~/Library/Application Support/kb2remake` |
| Windows | `%APPDATA%\kb2remake` |
| Linux | `~/.local/share/kb2remake` |
| Browser | the storage of the browser |

The browser version keeps its games only in that browser. They are lost when you clear the
data of the site, and Safari may remove them after a week without a visit. For a long game
take the program.

## Build it yourself

You need [Rust](https://rustup.rs) 1.88 or newer. On Debian and Ubuntu also
`sudo apt install libasound2-dev`. Then, in the folder of the project:

    cargo run --release

The map of the source code, the tests and the tools are described in
[For developers](docs/development.md).

## Authors and thanks

**The original game** was made by **Sergey Prokofiev** in Kharkov in 1992-1993 and
debugged by Andrey Salo. It follows King's Bounty by Jon Van Caneghem and New World
Computing. The original files are kept in the
[Internet Archive](https://archive.org/details/msdos_Kings_Bounty_2_1993).

This remake is free and made out of love for the original. If Sergey Prokofiev ever reads
this: thank you for the game!

**Special thanks to Pavel Voronin.** The project
[KB2: Classic](https://github.com/pavel-voronin/kb2) is a complete reconstruction of the
source code of King's Bounty 2 in Turbo Pascal. What it builds matches the original byte
for byte: 23 files, 920,352 bytes. The rules of this remake are ported from that code.
Without this work I could only guess how the game counts; with it I could read it.
KB2 Remake would not exist otherwise.

The game is written in [Rust](https://www.rust-lang.org) with
[macroquad](https://macroquad.rs). The font is ProggyClean by Tristan Grimmer with
Cyrillic letters added. The new pictures were made with an image generator after those
of 1993.

## Rights

The author of the original game is Sergey Prokofiev. The rights to the
original game, its pictures and texts, and to third-party components remain with their
holders.

The code of the remake and the additions are under the [MIT License](LICENSE), as far as
the rights to them are mine. It does not cover the materials of the original game.
What comes from others is listed in [THIRD-PARTY.md](THIRD-PARTY.md).

The project is not connected with the owners of the King's Bounty
trademark or with the game King's Bounty II of 2021.
