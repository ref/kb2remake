# Third-party components

What KB2 Remake contains that was made by others and is not covered by its own license.

## The game of 1993

`assets/original/` holds pictures and the font of King's Bounty 2 (1993),
converted from the files of the game. The rights belong to its author, Sergey
Prokofiev. The MIT License of this project does not cover them. The new pictures
in `assets/ready/` were redrawn after those of 1993, and many Russian texts in
`assets/lang/ru.txt` are quoted from the game.

## The reconstructed source code

`src/rules/` is a port of https://github.com/pavel-voronin/kb2,
Copyright (c) 2026 Pavel Voronin, MIT License. The text is in `LICENSE`.

## The font

`assets/fonts/ProggyCyrillic.ttf` is ProggyClean
(https://github.com/bluescan/proggyfonts) with Cyrillic letters added by
`tools/cyrillic_font.py`.

> MIT License
>
> Copyright (c) 2004, 2005 Tristan Grimmer
>
> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the "Software"), to deal
> in the Software without restriction, including without limitation the rights
> to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
> copies of the Software, and to permit persons to whom the Software is
> furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
> LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
> OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
> SOFTWARE.

## Libraries

The code uses macroquad, miniquad and quad-snd, serde and serde_json (all MIT or
Apache-2.0) and the libraries they need. Cargo downloads them, and the exact
versions are in `Cargo.lock`. All of them are under permissive licenses, most under
MIT or a choice with it. The exceptions are hound (Apache-2.0), ogg (BSD-3-Clause)
and foldhash (Zlib).
