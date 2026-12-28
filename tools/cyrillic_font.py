"""Adds Cyrillic letters to the pixel font of macroquad, ProggyClean.

    python3 tools/cyrillic_font.py ProggyClean.ttf assets/fonts/ProggyCyrillic.ttf

The letters are drawn below, seven columns wide like all letters of the font.
Letters that look like Latin ones take their shapes. Needs only plain Python.
"""

import struct
import sys

PIXEL = 128
WIDTH = 7 * PIXEL

ALIKE = dict(zip("АВЕКМНОРСТХЁаеорсухё«»", "ABEKMHOPCTXËaeopcyxë«»"))

# Rows from the top; a letter says how many of them stand above the base line.
# x4 repeats the row before it so that there are four.
DRAWN = """
Б 8 .#####. .#..... x2 .#####. .#....# x3 .#####.
Г 8 .#####. .#..... x7
Д 8 ..####. ..#..#. x6 .###### .#....#
Ж 8 #..#..# x2 .#.#.#. ..###.. x2 .#.#.#. #..#..# x2
З 8 ..####. .#....# ......# ...###. ......# x2 .#....# ..####.
И 8 .#....# x2 .#...## .#..#.# .#.#..# .##...# .#....# x2
Й 10 ..#..#. ...##.. .#....# x2 .#...## .#..#.# .#.#..# .##...# .#....# x2
Л 8 ..##### ..#...# x6 .#....#
П 8 .###### .#....# x7
У 8 .#....# x4 ..##### ......# .#....# ..####.
Ф 8 ...#... .#####. #..#..# x3 .#####. ...#... x2
Ц 8 .#...#. x7 .###### ......#
Ч 8 .#....# x4 ..##### ......# x3
Ш 8 .#.#.#. x7 .#####.
Щ 8 .#.#.#. x7 .###### ......#
Ъ 8 .##.... ..#.... x2 ..####. ..#...# x3 ..####.
Ы 8 .#....# x3 .###..# .#..#.# x3 .###..#
Ь 8 .#..... x3 .#####. .#....# x3 .#####.
Э 8 ..###.. .#...#. ......# ...#### ......# x2 .#...#. ..###..
Ю 8 .#..##. .#.#..# x2 .###..# .#.#..# x3 .#..##.
Я 8 ..##### .#....# x3 ..##### ...#..# ..#...# .#....#
б 8 ...##.. ..#.... .#..... .####.. .#...#. x3 ..###..
в 6 .####.. .#...#. .####.. .#...#. x2 .####..
г 6 .#####. .#..... x5
д 6 ..####. ..#..#. x4 .###### .#....#
ж 6 .#.#.#. x2 ..###.. .#.#.#. x3
з 6 ..###.. .#...#. ...##.. .....#. .#...#. ..###..
и 6 .#...#. x2 .#..##. .#.#.#. .##..#. .#...#.
й 9 ..#.#.. ...#... ....... .#...#. x2 .#..##. .#.#.#. .##..#. .#...#.
к 6 .#...#. .#..#.. .###... .#..#.. .#...#. x2
л 6 ..####. ..#..#. x4 .#...#.
м 6 .#...#. .##.##. .#.#.#. x2 .#...#. x2
н 6 .#...#. x2 .#####. .#...#. x3
п 6 .#####. .#...#. x5
т 6 .#####. ...#... x5
ф 8 ...#... x2 ..###.. .#.#.#. x4 ..###.. ...#... x2
ц 6 .#...#. x5 .###### ......#
ч 6 .#...#. x3 ..####. .....#. x2
ш 6 .#.#.#. x5 .#####.
щ 6 .#.#.#. x5 .###### ......#
ъ 6 .##.... ..#.... ..###.. ..#..#. x2 ..###..
ы 6 .#....# x2 .###..# .#..#.# x2 .###..#
ь 6 .#..... x2 .####.. .#...#. x2 .####..
э 6 ..###.. .#...#. ...###. .....#. .#...#. ..###..
ю 6 .#..##. .#.#..# .###..# .#.#..# x2 .#..##.
я 6 ..####. .#...#. x2 ..####. ..#..#. .#...#.
"""


def drawings():
    for line in DRAWN.strip().split("\n"):
        letter, above, *words = line.split()
        rows = []
        for word in words:
            rows += [rows[-1]] * (int(word[1:]) - 1) if word[0] == "x" else [word]
        assert all(len(row) == 7 for row in rows), letter
        yield letter, int(above), rows


def outline(above, rows):
    """A glyph: one square for every pixel, as in the font itself."""
    corners = []
    for y, row in enumerate(rows):
        for x, pixel in enumerate(row):
            if pixel == "#":
                left, low = x * PIXEL, (above - y - 1) * PIXEL
                corners += [(left, low), (left, low + PIXEL), (left + PIXEL, low + PIXEL), (left + PIXEL, low)]
    xs, ys = [c[0] for c in corners], [c[1] for c in corners]
    count = len(corners) // 4
    data = struct.pack(">5h", count, min(xs), min(ys), max(xs), max(ys))
    data += struct.pack(">%dH" % count, *range(3, len(corners), 4)) + struct.pack(">H", 0)
    data += b"\x01" * len(corners)
    for line in (xs, ys):
        steps = [b - a for a, b in zip([0] + line, line)]
        data += struct.pack(">%dh" % len(steps), *steps)
    return data + b"\0" * (-len(data) % 4), min(xs)


def read_cmap(cmap):
    """The characters of the first table of format 4."""
    found = {}
    for n in range(struct.unpack(">H", cmap[2:4])[0]):
        at = struct.unpack(">I", cmap[8 + 8 * n : 12 + 8 * n])[0]
        if struct.unpack(">H", cmap[at : at + 2])[0] != 4:
            continue
        count = struct.unpack(">H", cmap[at + 6 : at + 8])[0] // 2
        base = at + 14
        ends = struct.unpack(">%dH" % count, cmap[base : base + 2 * count])
        base += 2 * count + 2
        starts, deltas, offsets = (
            struct.unpack(">%dH" % count, cmap[base + 2 * count * k : base + 2 * count * (k + 1)]) for k in range(3)
        )
        for i in range(count):
            for char in range(starts[i], min(ends[i], 0xFFFE) + 1):
                glyph = char
                if offsets[i]:
                    where = base + 4 * count + 2 * i + offsets[i] + 2 * (char - starts[i])
                    glyph = struct.unpack(">H", cmap[where : where + 2])[0]
                    if glyph == 0:
                        continue
                glyph = (glyph + deltas[i]) & 0xFFFF
                if glyph:
                    found[char] = glyph
        return found
    raise SystemExit("the font has no table of format 4")


def write_cmap(chars):
    runs = []
    for char, glyph in sorted(chars.items()):
        if runs and runs[-1][1] == char - 1 and runs[-1][2] == glyph - char:
            runs[-1][1] = char
        else:
            runs.append([char, char, glyph - char])
    runs.append([0xFFFF, 0xFFFF, 1])
    count = len(runs)
    power = count.bit_length() - 1
    table = struct.pack(">4H", count * 2, 2 << power, power, count * 2 - (2 << power))
    table += b"".join(struct.pack(">H", r[1]) for r in runs) + b"\0\0"
    table += b"".join(struct.pack(">H", r[0]) for r in runs)
    table += b"".join(struct.pack(">H", r[2] & 0xFFFF) for r in runs) + b"\0\0" * count
    table = struct.pack(">3H", 4, len(table) + 6, 0) + table
    return struct.pack(">2H", 0, 2) + struct.pack(">2HI2HI", 0, 3, 20, 3, 1, 20) + table


def checksum(data):
    data += b"\0" * (-len(data) % 4)
    return sum(struct.unpack(">%dI" % (len(data) // 4), data)) & 0xFFFFFFFF


def main(source, target):
    font = open(source, "rb").read()
    tables = {}
    for n in range(struct.unpack(">H", font[4:6])[0]):
        tag, _, at, size = struct.unpack(">4sIII", font[12 + 16 * n : 28 + 16 * n])
        tables[tag] = font[at : at + size]
    chars = read_cmap(tables[b"cmap"])
    count = struct.unpack(">H", tables[b"maxp"][4:6])[0]
    assert struct.unpack(">h", tables[b"head"][50:52])[0] == 0, "short offsets expected"
    places = [2 * n for n in struct.unpack(">%dH" % (count + 1), tables[b"loca"])]
    glyphs, bearings = bytearray(tables[b"glyf"][: places[-1]]), b""
    for letter, above, rows in drawings():
        data, left = outline(above, rows)
        glyphs += data
        places.append(len(glyphs))
        bearings += struct.pack(">h", left)
        chars[ord(letter)] = count
        count += 1
    for letter, latin in ALIKE.items():
        chars[ord(letter)] = chars[ord(latin)]
    wide = struct.unpack(">H", tables[b"hhea"][34:36])[0]
    metrics = tables[b"hmtx"]
    assert len(metrics) == 4 * wide + 2 * (count - len(bearings) // 2 - wide)
    assert struct.unpack(">H", metrics[4 * wide - 4 : 4 * wide - 2])[0] == WIDTH
    tables[b"hmtx"] = metrics + bearings
    tables[b"glyf"] = bytes(glyphs)
    tables[b"loca"] = struct.pack(">%dH" % len(places), *(p // 2 for p in places))
    tables[b"cmap"] = write_cmap(chars)
    tables[b"maxp"] = tables[b"maxp"][:4] + struct.pack(">H", count) + tables[b"maxp"][6:]
    # The names of the glyphs are not needed: a table without them.
    tables[b"post"] = struct.pack(">I", 0x30000) + tables[b"post"][4:32]
    tables[b"head"] = tables[b"head"][:8] + bytes(4) + tables[b"head"][12:]

    power = len(tables).bit_length() - 1
    header = font[:4] + struct.pack(">4H", len(tables), 16 << power, power, 16 * (len(tables) - (1 << power)))
    at, listing, body = 12 + 16 * len(tables), b"", b""
    for tag, data in sorted(tables.items()):
        if tag == b"head":
            head = at + len(body)
        listing += struct.pack(">4sIII", tag, checksum(data), at + len(body), len(data))
        body += data + b"\0" * (-len(data) % 4)
    whole = bytearray(header + listing + body)
    whole[head + 8 : head + 12] = struct.pack(">I", (0xB1B0AFBA - checksum(bytes(whole))) & 0xFFFFFFFF)
    open(target, "wb").write(whole)


main(*sys.argv[1:])
