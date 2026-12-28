# Audit against the 1993 game, 2026-12-27

The rules were compared by reading, procedure by procedure, with the
reconstructed sources: https://github.com/pavel-voronin/kb2. The table describes the
state before any fix. Afterwards 1 to 4 were fixed, 5 to 7 and the wages of murlants
were kept on purpose (decision 51), and the documents below were corrected.
The findings marked "checked twice" were confirmed in both codes by a second
reading. None was reproduced by running the two games side by side.

"Classic" is the rule set "As in 1993", "Modern" is the other one.

## Differences in the rules

| # | What | In 1993 | Now | Rules | Checked twice |
| --- | --- | --- | --- | --- | --- |
| 1 | A troop that has acted goes to the reserve in battle (`battle/reserve.rs`) | The count of troops falls, the count of those that acted does not, so another troop loses its turn | The same, although decision 30 was meant to stop such things in the modern version | Modern | yes |
| 2 | Hiring workers from the wizard without enough gold (`wizard.rs`) | The menu waits for another choice | The menu closes and the wizard leaves | both | yes |
| 3 | Enter on an empty quantity in a dwelling or a market (`player.rs`, `number`) | Buys 0 and stays; in a dwelling it can make an empty troop | Leaves, as Esc does | both | yes |
| 4 | A key without a meaning on the map (`turn.rs`) | A step on the spot: enemies near come closer, the own tile is visited again, on sand 30 moves are lost | One move is lost, enemies near stand still | classic | yes |
| 5 | F10, Esc, P, L and keys without a letter on the map (`player.rs`) | Take a move; all but F10 and P are also a step on the spot | Free | classic | yes |
| 6 | Closing a report or a notice with an arrow or some letters | Can also count as a step on the spot | Never | classic | in part |
| 7 | Rebels kill the last enemy (`battle/mod.rs`) | One more command is taken first, F10 even turns the victory into a flight | Victory at once | both | yes |

## Differences on the screen only

- Wages in the hero window: 1993 adds a meaningless sum for murlants, which is
  never paid. The remake shows 0 for them.
- "Halved" is not shown over a blow that a shield then takes completely.
- A murlant made from a murlant remembers the original body. In 1993 it could
  point to a picture that does not exist.

## Wrong or incomplete statements in the documents

- `faq.md`, finding the contract castle: the wizard offers it only from the fourth
  visit on an island and only with magic below 10.
- `faq.md` and `oddities.md`, "ritual spells exist only on the hardest level": they
  can be found on every level with magic of 10. Only murlants, the hint of the
  stones and the book of the wizard need the hardest level.
- `faq.md`, a castle is empty after the victory: nearly always. A troop above the
  leadership limit can go over and stay there as the guard.
- `faq.md`, the journey by the wizard: offered only from the third visit.
- `oddities.md`, workers never return to the last island: a paper scroll can bring
  them. The weekly refill also never picks the fifth town of any island.
- `oddities.md`, Teleport can choose an enemy: not by a click.
- `oddities.md`, rebels answer blows without a limit: only blows of the player's
  own troops.
- `oddities.md`, key 6: the repair is in the castle window only.
- `oddities.md`, the key that closes a window: this is a difference in the rules
  (6 above), not a repaired failure.
- `changes-from-1993.md`: differences 2, 3, 5 and 7 are not listed, and 4 is
  described only as a lost move.

## What matches

- All tables of the rules and all creatures, value by value, compared by a script.
- Creation of the islands, the start on all four levels, the end of a week,
  loading.
- Battle: damage, moves of the enemy, spells, rebels, random numbers.
- Enemies on the map, chests, tunnels, all events of the scrolls and of the black
  mage, stones, workers, making of murlants.
- Towns, markets, contracts, castles, rulers, dwellings, magic on the map, the
  conditions of victory and defeat.

## What was not checked

- The drawing of the original, its menus, help and credits.
- The format of the saved games of 1993; the remake has a different one.
- Whether the random numbers of the remake equal those of Turbo Pascal bit by bit.
- Whether the reconstruction really builds the original files; this is the claim
  of its author.
- Both games running with the same random numbers. This would find what reading
  misses. It needs DOSBox or Free Pascal, neither is installed.
