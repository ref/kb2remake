# Original art

Converted from the PCX sources of the 1993 game. 8 bit RGB, the standard EGA
palette. Bright green (55FF55) is the transparent key in all sprite atlases.
The rights belong to the author of the game, see the top README.

## Tiles

Atlases of 96x60 frames, four frames per row, read left to right, top to bottom.

- `desert`, `water`, `wood`, `mountain`, `subject1`, `subject2`: map tiles.
- `enemy` (384x60): the wandering enemy on the map, two frames.
- `money` (384x60): money pictures, four frames.

## Creatures

`army0` to `army5` (384x240): five creatures per file, three frames each.
Creature `n` (0..=29) is in `army{n / 5}`, frames `n % 5 * 3 + frame`; the last
(16th) slot is empty. The four frames of a row are only the atlas layout.

The three frames of a creature are identical in these files, and the original
only draws frame 0. Enemies are frame 0 mirrored.

`army5` holds the mutants (25..=29) and is only a placeholder. The original
loads the art of the creature a mutant looks like (`Creature::appearance()`),
clears the blue bit of every colour in frame 0 and uses that instead. Light
cyan turns into the transparent colour this way.

## Screens

640x350: `titl` (title), `town`, `charm`, `status`, `youlose`.

## Font

`font` (128x120): 8x8 glyphs, 16 per row, 15 rows, 240 characters in the
CP866 order. White on black.
