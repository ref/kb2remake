# Changes from the game of 1993

Every place where the remake deliberately differs from the original, in one
list. All of them are to be reviewed together later: keep, change or return.
The numbers point to `decisions.md`. What is odd but was kept is in
`oddities.md`.

Most of them can be switched off (80, 82): a new game as in 1993 has the rules, the
graphics and the keys of 1993, without the mouse and the hints. The column "Now" is the modern version.

## Changes that affect the game

These make the game easier or change its course. Each has a tick in the window
"My own rules" at a new game (81).

| What | In 1993 | Now | Why |
| --- | --- | --- | --- |
| Sight of the hero (8) | 2 tiles around | 4 tiles around | The old distance leaves most of a modern screen black. Enemies still notice the hero at the old distance. |
| Bumping into an obstacle (21) | Costs a move, 30 on sand, and enemies step | Free, enemies wait | A slip of a finger ate the week. Neither the manual nor a rule in the code asks for it. |
| Looking (23): army and reserve, cargo, contract, hero, map, ritual spells, help, credits, sound, saving | Every one costs a move | Free, the world stands still | Looking at your own army should not cost time. |
| Troops that have acted (30, 51) | The place in the line is marked, so a troop acts again after a visit to the reserve. One that has acted and goes away takes the turn of another | The troop itself is marked, and nobody else loses a turn | An oversight that let one shooter use the turns of the others. |
| Weapon bonus (40): 500 from a paper scroll, 1000 from the wizard | Added to every blow of both sides | Only to the blows of the player's troops | A reward could harm the player. |
| Landing after a defeat (41, 55) | Any grass of the island | Random grass with a way to a town, or else to a dwelling, and nobody within two tiles who would chase the hero | Bad luck could end the game. |
| Dwellings and tunnels under a castle, a town or a stone (52) | Lost for the whole game | Get another place on grass | A creature could be missing without the player ever knowing why. |
| Start without a way to a town (55) | Happens, on the hardest level in more than half of the worlds | The hero begins on safe grass with a way. Other starts stay | Bad luck could end the game before it began. |
| Dwellings of an island change (56) | By the magic alone, also to weaker creatures | Drawn among those no weaker than the old ones | A reward could harm the player. |
| Gold for nothing (57): a map or a siege engine already owned, a part of the map already found, a change of dwellings with magic below 2, a journey left with Esc, a hint without a contract | Taken | Not sold, not offered, or not charged | Paying for nothing is a trap, not a choice. |
| Murlants and a sixth troop in the guard of a castle, a sixth troop in the window of the army (59) | Lost on leaving | The guard does not take them; in the window of the army the troop goes back to the line | Only a trap. |
| A wrong cell for a scroll in battle (60) | Mostly wastes the scroll | Asked for again, Esc keeps the scroll | A slip of the mouse. |
| Ritual power equal to the price (60) | Not enough, everything is lost | Enough, the troop lives a week | The screen shows the price. |
| A treasure or a scroll under an enemy army or the black mage (62) | Destroyed | Shows up again when they go | It was lost without the player seeing why. |
| Very large troops (64) | The strength is cut to 16 bits, for the dice of a blow and for the choice of a target | Counted in full | An overflow. |
| Multiply, Resurrection, summoning (64) | The living are counted twice, a grown troop shrinks, numbers wrap at 65535, the scroll is always spent | What is given is added, up to the most there can be; a useless scroll is kept | Faults of counting. |
| After a flight (65) | The next troop is chosen, and another scroll may be cast | The flyer goes on, no second scroll | One flyer gave any number of scrolls. |
| Troops from a scroll or a guard (66) | Do not count as an army: an attack ends the game | Count | A trap. |
| All workers of a town (67) | One kind after another | Also all at once | Fewer keys. |
| Shields of dragons, cyclopes and mutants (78) | One stock for all troops of the species on both sides | Every troop has its own | A blow at the enemy took the shield of the own troop. |
| Taunts of enemy castles (68) | Five of six are heard | All six | The author wrote six. |
| Keys without a meaning (17) | A step on the spot: a move, 30 on sand, enemies come closer, the own tile is visited again | Do nothing | A slip of a finger. |
| Enter on an empty quantity in a dwelling (51) | Hires 0 and leaves an empty troop | Asks again. Follows the tick for keys without a meaning | The same. A typed 0 still makes an empty troop. |

Still cost a move, as in 1993: magic, tornado, workers, search for a spell,
dismissal, voyage (also when refused, for example without a ship), and waiting.
Ending the week uses up the rest of it.

A side effect of free saving: the wizard and the mage vanish from the map when
the game is saved, as in 1993, but come back only with the next move.

### The same in all sets of rules

These cannot be switched off, "As in 1993" has them too (51).

| What | In 1993 | Now |
| --- | --- | --- |
| Esc, F10, P, L and keys without a letter on the map | Take a move; all but F10 and P are also a step on the spot | Free |
| Closing a report or a notice | An arrow or some letters could also count as a step on the spot | Never moves anybody |
| Rebels kill the last enemy | One more command is taken before the victory, and fleeing turns it into a defeat | Victory at once |
| Wages of murlants in the window of the hero | A meaningless sum that is never paid | 0 |

## Changes of the controls

The rules behind them are the same. Routes and clicks in battle follow the
switch "Control by mouse". The rest cannot be switched off.

| What | In 1993 | Now |
| --- | --- | --- |
| Walking (22) | Diagonals on the number pad, a held key repeats | One press is one step, an arrow held for 0.35 s walks on (43), two arrows together go aslant |
| Routes (7) | None | A click plans a route, a second click rides it |
| Army (24) | The battle line; Tab opens the reserve, where every transfer switches the side | One table with both. A troop goes over by its key, Enter or a click. The sixth place stays, with a warning that its troop will be lost |
| Guard of an own castle (24) | Two lists, every key switches the side | The same table as the army |
| Hiring workers (26) | A list, then a typed number | One table with arrows, the sum is shown at once |
| Workers (25) | The kind, then an arrow | The same, and the four tiles are marked; a click works too |
| Fleeing from a battle | At once | Asks first |
| Questions with yes and no | Only Y agrees | Enter works too and starts on "No" |
| Flying (33) | F, then the place | A click on a cell flies there, a click on an enemy flies beside it and strikes. F works too |
| Aiming a shot | Starts at the shooter | Starts at the nearest enemy |

## Changes of the look

- New graphics (5, 6, 19), a different ground on every island (12). The key L
  or the switch "Graphics" shows the original ones everywhere (39). What stays
  new with them: the size and the place of the windows, the wide map with its line
  of text above, and the steps of a troop in battle.
- With the old graphics and without hints the battle is the screen of 1993: the same
  frame, places, corners of the cursor and words over the field (84). The words "Your
  turn" and "The enemy moves" are not shown there.
- The line at the lower edge of the map and of the battle is new and names the list of
  keys, the settings and the way out (85). It follows
  the switch "Hints on the screen"; without it the key O shows the keys, as in 1993 (84).
- The side panel has the five pictures of 1993 and, new, a small map and numbers
  (20). They follow the switch "Hints on the screen".
- With the new graphics the maps have small pictures, names of visited castles and
  the creatures of visited dwellings (47). A medal at a ruler's castle tells
  about the reward, a red name about war (74).
- The town, the lost game and the ritual stone have the pictures of 1993 (28,
  29). The town is a window over the map, not a whole screen. At the ritual stone
  a troop that was used up leaves the list; in 1993 it stayed without colours.
- The hero is shown in a window with the sections of 1993 (29).
- The battle shows what 1993 kept to itself (31): the health of every troop, the
  damage of a blow, the blows a dragon, a cyclops or a mutant will still shrug
  off, the shots left, and where the chosen troop can go, fly, strike or shoot.
  The rules are the same, but the player knows more, also about the enemy.
  All of it follows the switch "Hints on the screen".
- The start menu is made of tiles: the game to go on with and its picture, a new
  modern game, a new one as in 1993 (80). A game keeps its graphics, hints and
  mouse (82).

## Repaired failures

Where the original hangs, crashes or reads garbage, the remake goes on. The list
is the last section of `oddities.md`.
