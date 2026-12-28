# Decisions

Every decision about the game goes here, newest first. Date, what was decided
and why.

## 2026-12-25

1. **The rules follow the 1993 original exactly.** Turns, battles, prices,
   enemies, everything. Only the graphics change, and the game runs well
   on modern computers.
2. **The source of the rules is "KB2 Classic",**
   https://github.com/pavel-voronin/kb2, a reconstruction of the 1993 game. Not
   "KB2 Continued", which already changes some rules.
3. **Changes from "KB2 Continued" wait until the classic game is complete.**
   Then comes its changelog: bug fixes and a few good ideas are picked one
   by one. Known rule changes there: veterans instead of an army-wide damage
   bonus, veterans in castles, escaping pursuit behind obstacles, the hero
   moving before the enemies, a wider view with fog.
4. **A turn is a week of 200 moves, sand costs 30,** as in the original. Visiting
   a place costs a move. (Running into an obstacle no longer does, see 21.) The hero reveals 2 tiles
   around. (The reveal distance was changed the same day, see 8.)
5. **The new graphics are pixel art on one grid.** Everything on the map is
   drawn in equal square pixels, enlarged by a whole number. Pictures have few
   colours and a dark outline. No blur.
6. **The look stays recognisable:** the same knight, castle and town, brown
   jagged mountains, thick forests with a row of trunks along the lower edge.
   The original graphics stay available on the G key.
7. **The first click plans a route, the second one rides it.** The route shows
   where the week ends. This is only a convenience, the rules do not change.

8. **First deliberate improvement over the original: the hero sees 4 tiles
   around instead of 2,** a 9x9 square instead of 5x5. The original distance
   filled its small screen; on a modern one it leaves most of the map black.
   Only the map opens faster: enemies must still notice the hero at the original
   distance when they are added.
9. **The pixel grid is 126x108 per tile.** The first one, 84x72, was too small
   for the pictures: brickwork and armour turned into specks. The size on the
   screen is the same. The P key still switches to 84x72 and 56x48.
10. **Pictures are shrunk by averaging colours,** not by the most common colour,
    which lost thin lines and kept random dots. Pictures keep their own outline.
11. **Water, forest and sand are computed, mountains come from the generated
    picture.** Chosen by comparing both in the game. The game adds summits
    inside large massifs, a shadow, and uneven tones, and removes the specks.
    `forest.jpeg` and `sand.jpeg` stay in `assets/hd`, unused.
12. **Every island has its own ground.** Ravnolesye: bright meadows in bloom.
    Zabolotia: murky olive grass, peat and puddles. Taigania: cold dark green
    and fallen needles. Alpia: pale grass and grey scree. Sakharia: sun-burnt
    steppe and cracked clay. Each has its own small plants. All of this is only
    decoration and never changes the rules or blocks the way.
13. **Trees in front cover the hero and objects.** Crowns are taller than their
    tile, so a tree standing nearer to the viewer hides hooves and feet behind
    it. No trees grow right at the upper edge of a forest, so that only a little
    is hidden. The forest itself looks the same.
14. **The rules live apart from the screen** (`src/rules/`). They ask questions
    through a small interface, so the same code is played by a person in the
    window and by test programs without one. The code has a new structure; the
    formulas, random ranges, order and rounding are those of 1993.
15. **Oddities of the original are kept, hangs and crashes are not.** Everything
    of that kind is listed in `docs/oddities.md`. Nothing there gets "fixed"
    without a separate decision.
16. **Keys follow the original,** so the developer keys moved: L switches the
    look, K the pixel size. (Decisions 6 and 9 mention the old G and P.)
17. **A key without a meaning does nothing.** In the original it cost a move.
    Space waits one move on purpose.
18. **Battles use the original creature pictures** until new ones are drawn.
19. **The map has 84x72 crisp pixels per tile** (replaces the grid of decision 9
    and the averaging of decision 10). The first look had such fine pixels and
    flat ground that it read as smooth. Now the ground is grainy, pictures are
    shrunk so that thin lines survive, and everything on the map shares one set
    of about 60 colours. Chosen in the demo against the old look and a 70x60
    one. The zoom by whole steps stays, the K key is gone. The battlefield still
    has the old ground until battles are discussed.
20. **The side panel shows the five pictures of the original** in the same order:
    contract, siege engine, magic, gold, map parts. They light up by the same
    limits, through the same colour planes. The small map above them and the
    numbers beside them are new. The title picture of 1993 is behind the start
    menu. Both use the original art in the new pixels and colours until redrawn.
21. **Bumping into an obstacle is free**: no move, no step of the enemies. In the
    original it cost a move, and 30 on sand, but neither the manual nor a rule
    in the code asks for it: every key press did.
22. **One press of an arrow is one step.** A held key walks on (decision 43). Two
    arrows pressed within 0.07 s make a diagonal step.

23. **Looking is free.** The army with its reserve, the cargo, the contract, the
    hero, the map, the ritual spells, help, credits, sound and saving take no
    move. In the original every key press did. Doing something still takes one.
24. **The army is one table,** the battle line with the reserve below it. A troop
    goes from one to the other by its key, Enter or a click. The guard of an own
    castle is exchanged in the same table.
25. **Workers get their direction on the map,** as in 1993: the kind, then an
    arrow or a click on one of the four marked tiles.
26. **Workers are hired in one table:** Up and Down choose the kind, Left and
    Right the number, Enter buys. Prices and stocks are those of 1993.
27. **All differences from 1993 are listed in `docs/changes-from-1993.md`,** to
    be reviewed together later.
28. **More pictures of 1993 are back:** the courtyard above the town windows, the
    struck tower when the game is lost, the cross of the ritual stone. Like the
    title they use the original art in the new pixels and colours, without the
    Russian captions.
29. **The ritual stone is one screen** laid out as in 1993: the spells above, the
    bodies in the cross, the new troop and the donor below, the battle line at
    the edge. The picture of the hero screen was only a frame with captions, so
    a new window has its sections instead.
30. **A troop acts once in a round, also after a visit to the reserve.** In 1993
    the mark stayed with the place in the line: a shooter sent away and brought
    back into another place shot again, using up the turns of weaker troops.
31. **The battle explains itself.** A bar beside the number shows the health of
    the whole troop against the start of the battle, a blow shows its damage and
    the killed, the top line gives the exact health and the possible damage of
    a blow, also of an enemy under the cursor. Shields above the bar are the blows that will still do nothing. As
    in 1993 a species has one store of them for both sides. Small
    dots mark the cells a troop can walk to, wings mark a flyer. The enemies it
    can shoot or strike glow softly, brighter under the mouse. A shooter shows
    its shots, crossed out next to an enemy. Only the screen has changed.
32. **Test battles in the start menu:** four ready ones and one with random
    armies, by the same rules and without touching a saved game. A tool for
    trying the battlefield, to be reviewed before the finished version.
33. **One click in battle does what the screen shows.** The mouse over a cell
    shows the troop where it would stop. A flyer flies by a click and strikes
    after the flight when an enemy is clicked; M still walks. A shooter shoots
    by a click also after some steps, before it walked to the enemy. The rules
    of the flight are those of 1993: it takes no turn.
34. **The remake is a set of switches.** (Replaced by 42, except for the saved rules
    and the settings file.) Three ready sets are offered at a new
    game: "Original" (the rules of 1993, the keyboard, no hints), "Original with
    comfort" (the same rules, the mouse and hints) and "Modern" (the game as it was
    before the switches). "My own set" opens every switch. The rules stay as they
    were chosen until the game ends, the mouse and the hints can be changed on the
    way. Both are kept in the saved game; a game saved before goes on as "Modern".
    Graphics, sound, volume, speed and full screen belong to the player and are
    kept in `settings.cfg` beside the saved games.
35. **No change of behaviour in `src/rules` without a field of `RuleSet`.** A new
    rule gets its switch, its value for 1993 in `RuleSet::CLASSIC` and a line in
    `src/own_rules.rs`. A test plays long games with the ready sets and compares
    them with known results, so that a set never changes unnoticed.
36. **What does not become a switch:** the old army and worker screens (the new
    tables have the same rules behind them), walking without key repeat, and the
    repaired failures. "Original" is as close as the reconstructed source allows;
    it was not compared with the program of 1993 itself.
37. **Every text lives in `assets/lang`, one file for each language.** The code only
    names a text: `t!("town.title", name = ...)`. The files are built in, and files
    on the disk win over them, so a corrected word needs only a restart. Tests see
    to it that both languages have the same texts with the same places, that no
    text is forgotten in the file or in the code, and that the font has all letters.
    Russian uses the phrases of 1993 where there were any. The names of the saved
    games and the game itself do not depend on the language.
38. **The font is the one of macroquad with Cyrillic letters added.** They are drawn
    in `tools/cyrillic_font.py` on the same grid of pixels, and the script writes
    `assets/fonts/ProggyCyrillic.ttf`. The English look stays as it was.
39. **The switch "Graphics" changes the whole screen.** With the graphics of 1993
    the battlefield has the old tiles, thin blinking corners and white numbers on
    black, the windows are black with a white and grey border, the chosen line is
    red, and all texts use the 8x8 letters of the game. The letters and the
    battlefield grow by whole pixels only. The layout of the windows is the same
    for both looks, and the hints follow their own switches. (Since 82 a new
    game brings its graphics with it.)
40. **The weapon bonus belongs to the player.** The bonus of paper scrolls and of the
    wizard no longer strengthens the enemies in the modern set; in both sets with
    the rules of 1993 it still does. Troops out of control keep it. Battles become
    easier, the strength of the enemies was not changed for it. A game saved with
    its rules before this switch existed goes on as in 1993.
41. **A beaten hero lands in a safe place** in the modern set: random grass from
    which a town or a dwelling can be reached on foot, without an army or the
    black mage within two tiles. If the island has no such place, any grass, as in
    1993. Everything else about a defeat stays the same.
42. **The rules belong to a game, everything else belongs to the player.** (Changed by
    81 and 82: the own rules have a window, and a game keeps its look.) There is
    one screen of settings, the same from the start menu, on the map and in
    battle (P): graphics, mouse, hints, language, full screen, sound, volume,
    speed. It works at once and for every game, and has no rules in it. The rules
    are chosen only at a new game: "As in 1993", "Modern" or "My own
    rules", where the seven switches open. They stay until the game ends. The own
    rules are remembered while ready ones are played. There are no sets that mix
    rules with graphics or control: the players had no use for them. One switch
    "Mouse" covers the map and the battle, one switch "Hints" covers all that the
    screen shows more than in 1993. The question before fleeing is always asked.
    Rejected: changing the rules during a game, and sets with a line of their own.
43. **A held arrow walks on after 0.35 s.** One press stays one step, so nobody
    walks into something by accident. The walk stops by itself where a ride does:
    at an obstacle, a window, a new week, an enemy near. This reverses a part of
    decision 22.
44. **A new game asks before it replaces the one behind "Continue".** So does loading
    another game. There is no question if the same game is kept under a name.
45. **Rebel ghosts stay as they are.** Ghosts grow by the damage they deal, without
    a limit; above the leadership they attack by themselves, and with the other
    troops in the reserve they meet only enemies. In trial battles they often beat
    five troops with twice their hit points and lost to shooters. Above the
    leadership they leave after the battle. At exactly 65536 the number becomes 0.
46. **New pictures of the side panel are drawn in full colour.** The game makes them
    grey and dark and gives the colour back in the steps of 1993, as gold, magic
    and the parts of the map grow. The names of the authors are not in the new
    title picture: the line below it has them, in the language of the player.

47. **The new maps use the game's own pictures, and know no more than the hero.** The
    new graphics draw the land in small pixels and on it the pictures of the game
    made small, with a white line around them. A dwelling is a pyramid until the
    hero has been inside; then its creature stands there instead. Underground
    passages are violet, because they have the same pyramid. The hero's castles are
    blue. The castle of the ruler is golden, with a medal at its name, once the hero
    has been there. Only castles that were visited or taken have names. No numbers
    and no prices: the player remembers those. When magic changes the creatures of
    the dwellings, the pyramids come back. Dwellings visited in games from before
    this have to be visited again. The graphics of 1993 keep the map of coloured
    points.

48. **A saved game asks about changed rules.** When the rules of
    the modern version have changed since a game was saved, opening it shows what is
    different and asks whether to take the new rules or to keep the old ones. The
    answer is saved, so each change is asked about once. The rules the player has
    chosen differently are not touched, and games by the rules of 1993 are never
    asked. The question stays after the release, with the new rules as the first
    answer: a new version makes the modern rules better, so there is little sense in keeping
    the old ones. This loosens decision 42.

49. **Redrawn creatures take the place of the old frame.** The picture covers the
    whole frame of 1993, so size, place and pose stay. The game adds the shadow
    from the old frame, recolours mutants and makes the flash of a hit. The puddles
    of blood under the boar and the zombie are left out: the health bar hides them.
    Blood on the creatures themselves stays. A creature without a new picture keeps the old one.

50. **What only the screen shows belongs to the hints, small rules share a switch.**
    With the hints on, the army and the guard of a castle show the damage from the
    least to the most with the bonus, as in battle, and the window of the hero shows
    the bonus as "Skill of the warriors"; without them the numbers are those of 1993.
    The words "Attack" and "Defense" stay, though defense is the health of a troop.
    (The four lines are replaced by 81: every rule has a tick of its own.)
    "My own rules" has four lines: sight, landing, wasted moves (bumps, looks, stray
    keys) and small faults of 1993 (the reserve, the bonus for the enemies). Inside
    they stay apart, so saved games do not change. A new rule gets its own line only
    if a player would want to decide it alone.

51. **Differences found by the audit of 2026-12-27.** `audit-1993.md` lists them.
    Brought back to 1993 in all rules: the wizard waits for another choice when the
    gold does not suffice for some workers, and Enter on an empty quantity counts as
    0 in a market instead of leaving it. By the switch of the stray keys: without
    it such a key is a full step on the spot, and an empty quantity in a dwelling
    hires 0, which makes an empty troop; with it neither does anything. Completing
    decision 30, by its switch: a troop that has acted and goes to the reserve takes
    no turn from the others. No new switch was needed. Saved games get these
    corrections as well. Kept different from 1993: the four lines "The same in all
    sets of rules" in `changes-from-1993.md`.

52. **Nothing covers a dwelling or a tunnel in the modern rules.** In 1993 castles
    and towns are placed last, over anything but water, so a hidden dwelling under
    a wall could never open and a tunnel could lose its entrance: 97 worlds of 240
    had such a loss. A lost one now gets another place on grass, with the same
    creatures. The rest of the world stays as it was made. This belongs to "Small
    faults of 1993". A saved game is repaired when the player accepts the rule. A
    hidden dwelling that magic changes to weak creatures appears at once; in 1993 it
    never did.

53. **The hints tell what a ruler's reward gives.** In 1993 the window names four
    rewards and is silent about the magic, leadership and places for scrolls that come
    with the map and the rank. With the hints on, a line under each reward tells it,
    with the first troop before and after, and whether the part of the map is
    already there. The rewards are the same. Without the hints the window is that
    of 1993.

54. **The dwellings still change before the reward, as in 1993.** A ruler's reward
    settles new creatures on that island by the magic the hero had before it, so the
    magic of the reward counts only for the next one. Changing them after the reward
    was considered for the modern rules and rejected: it speeds up the late game,
    and with the old order the player can plan which ruler to serve first and
    whether to buy magic before the audience.
    Measured outside the project on 100 worlds of the level "Game", always taking the
    rank, with the best army for an assumed leadership and gold, in the real battles.
    The new order kept the old creatures if the new ones were not stronger. Castles
    won, old order and new order:

    | Reward (leadership) | Castles of | Hired on all islands | On the ruler's island only |
    |---|---|---|---|
    | First (4000) | island 2 | 83% and 82% | 52% and 55% |
    | Second (6500) | island 3 | 48% and 52% | 3% and 16% |
    | Third (10000) | island 3 | 80% and 98% | 31% and 85% |
    | Third (10000) | island 4 | 15% and 32% | 0% and 18% |

    Not measured: how many weeks it saves, scrolls, states of real games.

55. **A new game begins with a way to a town, in the modern rules.** Of 400 worlds on
    the level "Game" 131 began with no way on foot to a town or an open dwelling, and
    95 more with a way to a dwelling only. Towns have the workers and the ships, so a
    dwelling alone is no way out. Only a start without a way to a town moves, to safe
    grass that has one; all others stay as in 1993. A beaten hero lands in the same way
    (41). An island without such grass falls back to a way to a dwelling. A tunnel does
    not count as a way.

56. **No weaker creatures move into a dwelling, in the modern rules.** When the
    dwellings of an island change, the draw is repeated until the creatures are no
    cheaper than the old ones. If this magic brings only cheaper ones, the old ones stay,
    full again. In 1993 a change on Sakharia with magic 11 made the island weaker in 99
    worlds of 100. One draw that keeps the old ones when it fails was tried first: there
    only 22% of the dwellings changed, now 40%. The order of decision 54 stays.

57. **Nobody takes gold for nothing, in the modern rules.** A map of the land and a
    siege engine already owned are not sold again. The wizard does not offer a part of
    the map already found, nor a change of dwellings with magic below 2. His journey is
    paid once the island is chosen, and without a contract he takes nothing for the
    hint about its castle.

58. **Kept as in 1993:** a fight without an army ends the game, sand costs 30 moves,
    a week has 200.

59. **No troops are lost in an exchange, in the modern rules.** The guard of a castle
    takes neither murlants nor a sixth troop. In the window of the army the sixth place
    stays, or full sides could not exchange troops; on leaving, its troop goes back to
    the line.

60. **Magic is not wasted by a slip, in the modern rules.** A wrong cell for a scroll in
    battle is asked for again, and Esc keeps the scroll and the right to cast. Ritual
    power exactly equal to the price is enough; the new troop then lives one week, the
    least of 1993. Too little power still loses the power and the donor.

61. **The hints warn of a siege before the first audience.** The rule stays that of 1993:
    the ruler of the land where the castle stands asks for one more castle, and beyond
    five is offended for good. The warning changes no rule, so it follows the switch
    "Hints" in every game.

62. **What lies under an enemy stays, in the modern rules.** An army or the black mage
    that steps on a treasure or a scroll keeps it covered; it shows up when they go,
    are beaten or are blown away, and a saved game keeps it.

63. **Enemies still notice the hero at two tiles, whatever the screen shows.** Zoom must
    not change the difficulty. At four tiles there would be about three times as many
    pursuers (0.53 instead of 0.17 on average), and as they walk as fast as the hero,
    they would gather behind him. An enemy who has noticed the hero gets no mark,
    as in 1993: no sign above it and no ring under it.

64. **Strength and growth are counted in full, in the modern rules.** The dice of very
    large troops and the choice of a target are not cut to 16 bits, and the enemy knows
    how a troop has grown. Resurrection raises what it gives, up to the number at the
    start of the battle, and never makes a troop smaller. Multiply and summoning stop
    at 65535. The wounded creature of a ghost or vampire troop counts as alive. A
    scroll that would do nothing is kept.

65. **A flight keeps the turn with the flyer and gives no second scroll, in the modern
    rules.** Else one flyer is worth any number of scrolls in a turn. It still takes
    no turn and can be repeated.

66. **Any troops count as an army, in the modern rules.** Those from a scroll or a guard
    can fight at once. An attack without any troops ends the game, as in 58.

67. **A town hires out all its workers at once, in the modern rules.** The fifth row
    has the price of all; Enter hires. Without enough gold nobody is hired. With the
    hints on, purchases show the sum while the number is typed, and "at most" with
    $5000 or less, when the seller asks for a random part.

68. **An enemy castle may say its sixth taunt, in the modern rules.** Many points of 62
    to 68 were found by the author of KB2 Continued.

69. **Very high leadership never gives a low limit of troops, in the modern rules.** In
    1993 the limit is cut to 16 bits, so 65541 obedient creatures become 5. Now it stops
    at 65535, the most a troop can have. The size of the enemies that grow with the
    leadership is still counted as in 1993.

70. **The field of a dwelling begins with all that can be hired,** with the hints on: as
    many as are there, obey and can be paid in full. Enter hires them, the first digit
    typed replaces the number. It only saves typing, so it is no rule and works in
    every game.

71. **Troops can also be dismissed in the army window, with D on the marked row, and
    both places ask first.** In 1993 a troop was gone at once. The army window is
    free, as all the exchange there; the list of D on the map still costs a move. It is
    no rule and works in every game. The robot of the tests is not asked.

72. **The row "Something else..." of a town goes away with the relic.** In 1993 it
    stayed and did nothing. It is no rule and works in every game.

73. **The gate of an enemy castle shows the guard a town has told about,** with the
    hints on and in the same vague words. The guard changes only in a siege; a castle
    that is lost gets a new one, unknown again. The scroll that takes the explored
    land takes this too. Nothing marks the castle on the map: a town does not say
    where it stands.

74. **A medal beside the name of a ruler's castle tells about the reward:** grey while
    the quest is not done, golden when the reward waits, with a green tick when it was
    received. The name is red when the ruler is at war with the hero; without a reward
    there is no medal then. A reward always ends in war, so a tick comes with a red
    name; a scroll can make the reward wait once more. The legend explains the medal of
    the island. The saved game remembers the reward only since this change; rewards
    from before look like a war. It is no rule and works in every game.

75. **The game is one file.** The pictures are shrunk before the build and are, with
    the texts, a part of the program; the saved games and the settings lie in the
    folder of the user. A start without a sound device is silent, no crash.

76. **The start menu begins with "Continue", then "New game".** (Its form is replaced
    by 80.) Without a game to go
    on with it begins with "New game". The test battles of 32 and the demo left the
    menu; the developer has them with `--arena` and `--demo`.

77. **The window after a battle tells the losses of the hero,** with the hints on: the
    picture of each kind and under it how many are gone, those in reserve too. The
    losses of the enemy are not shown. A beaten hero loses everybody. Troops that
    leave after a victory because they are too many for the leadership are named
    apart; in 1993 they went without a word. The battle with the guardian of a ritual
    spell gets such a window too. The rules stay the same.

78. **Every troop has its own shields, in the modern rules.** In 1993 all dragons of a
    battle, on both sides, shrug off six blows together, the cyclopes and each kind of
    mutants four. A blow at an enemy dragon took a shield from the own one too. Now
    each troop has six or four of its own. They go with it to the reserve and do not
    come back in the same battle.

79. **The new Russian texts speak the language of the author.** Phrases that 1993
    did not have follow the game and its manual: its words for troops, enemies and
    places, its short lines of keys. A move is a day, as in the manual. The towns
    Salatov and Sentr have their names of 1993 back.
    The English texts follow the Russian ones: the Master of the land, Princes for the
    armies on the map, warriors where the Russian has them and a troop for one group,
    American spelling, and "Esc: leave" in every window.

80. **The start menu is made of tiles.** The large one is the game to go on with, with a
    picture of the place where the hero stands, the island, the week and the rules.
    Beside it are a new modern game and a new one as in 1993, each with its own title
    picture, then lines for the own rules, loading, the settings and leaving. Modern or
    original is the one choice everybody sees. Without a game to go on with nothing
    stands in place of the large tile, and the title picture is not shaded.

81. **"My own rules" is one window with a tick for every rule.** A tick means repaired,
    empty means as in 1993; the sight is a number. The marked rule is explained below:
    how it was and how it is. The window opens at every new game with own rules and
    shows the last choice, so Enter goes on at once. Graphics, hints and mouse stand
    above the rules. The list is in `src/own_rules.rs`, and a test fails when a field of
    `RuleSet` is missing there. The question of 48 uses the same list and names each
    changed rule; the new ones are taken one by one, so a game with own rules gets
    no repairs it was not asked about. The rules are never changed during a game.

82. **A game keeps its graphics, hints and mouse.** A new modern game has all that is
    new, a new one as in 1993 has the old graphics, no hints and no mouse, own rules as
    chosen. "Continue" and loading bring back the look the game was saved with. It can
    still be changed at any time during the game (P and L) and is kept with the next save.
    Games saved before this have no look and open with the last one used. The look is no
    rule: it is not in `RuleSet`. Language, sound, speed and full screen still belong
    to the player.

83. **The first start speaks the language of the system:** Russian if that is the
    first language of the user, English otherwise. On a Mac the list of preferred
    languages tells it, on Windows the language of the menus, on Linux `LC_ALL`,
    `LC_MESSAGES` and `LANG`. Settings written before keep their language, and the
    choice in the settings always wins.

84. **As in 1993 the battle is the screen of 1993, pixel by pixel.** With the old
    graphics and without hints the battlefield, its frame, the line above it and the
    corners of the cursor stand where the game of 1993 has them, each old pixel
    enlarged by a whole number. It was compared with the original running in an
    emulator, the same armies on the same field before the first move: 9 of 191,539
    pixels differ, remains of the map that the original did not wipe away. Blows, shots
    and spells were not compared. The line of keys at the lower edge, on the map and in
    battle, belongs to the hints with either graphics; without them the line above the
    map names the key O. The map stays wider than in 1993.

85. **All windows have one style.** On the map a window stands in the middle of what the
    side panel leaves free; only the large map and the ritual are wider. Goods, cargo and
    the report of the week are tables like the workers and the hero. The lists of keys
    of the map and of the battle look alike. The line at the lower edge names only the
    list of keys, the settings and the way out; while a troop moves or aims it explains
    that. In a game the settings have two parts, "This game" (graphics, mouse, hints)
    and "For all games"; the start menu shows only the second. The start menu names the
    makers in the words of the plate of 1993. In a large window the lines above and
    below the battle grow with it. In a table a creature of the old graphics stays in
    its row, so there it may grow by half pixels.

86. **The game is called KB2 Remake,** the program and its folder `kb2remake`. Before it
    was KB2027, and the modern rules were called those of 2027: a year in the name would
    look like a date of expiry. The first release is 1.0.0. The window "About the game"
    tells the version, taken from `Cargo.toml`; `tools/Info.plist` has it a second time.

87. **The icon is the rider of the title picture.** Up to 32 pixels it is only his head in
    the helmet, because the rider with his horse is a blot there. Windows and Linux show it
    at the window, Windows also at the file, a Mac at the application. A single program
    file on Linux cannot have an icon.

## Open questions

- A mutant gets the attack and defense of one donor creature, while the panel
  shows the total of the whole troop. Is it the same in the real 1993 game?
