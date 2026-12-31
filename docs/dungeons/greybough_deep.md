# Greybough Deep

**An old she-bear and her young live under a dead tree.** The twist: she is so old that heather grows on her back. She sleeps in
the middle of the place like a small hill, and a hurt young one runs home and wakes her.

Level 5 to 7, for one player. In the Pineward March, the mouth at (-507, -1827), the honey thief's crawl at (-646, -1770).

## The place

| Room | What it is |
| --- | --- |
| the mouth | The roots of the grey tree straddle it. A bare post with claw marks at three heights, and two sizes of tracks going in. The foresters' board says what not to do |
| `room_0`, the scratching floor | The first fight: one yearling, small and black. The largest tracks lead on to the den |
| `room_3`, the great den | The hub. Heatherback asleep in the one shaft of daylight. One can walk round her |
| `room_1`, the winter beds | The sow and her youngest |
| `honey_cleft` | A tall cleft full of wild comb, and a fat bear that never looks round |
| `room_2`, the Heart-Root Vault | A grown son (wonder `greybough_heart_root_vault`) |

The rooms lie in a ring round the den, and each has a way to the ring and one to her. So one can clear all of it without waking
her, or walk straight through under her nose.

## The bears

Crew `greybough_deep_kin` (`data/encounters/greybough_deep.json`): a yearling at home beside her (two at high density), the pair
on the entrance way (always), on the way of the beds (from normal) and on the honey way (high).

- **A hurt bear runs home** (`flee` of `ursine`, 15 %). There it raises the alarm, and that wakes Heatherback. A root, a snare or a
  quick last blow stops it.
- **Heatherback** is the nest `greybough_deep_guardian` with the source `heather_mound`: whoever comes within 6 m, makes a noise or
  strikes her wakes her. She draws a breath for 2.4 s and gets up; what she was struck for in her sleep she still bears.
  *The Hill Comes Down* is 3 s of rearing and then her whole weight, 7 m round her: step out of it. Below 70 % *Winter in Her Voice*
  slows whoever would, for 7 s; the roar takes 2 s and can be interrupted.

The good plan: the pair first, never let a yearling get away, the rooms round her one by one, and her last or not at all.

## What is hidden

- **The winter's seat** (`greybough_seat_wall`, on the way out of the vault: a clean joint and scratches). Seven bear skulls on
  seven stones, each in a ring of bronze. The eighth is empty and has heather on it. Whoever cut the room crowned a bear in every
  age, and the ring round Heatherback's neck is the eighth.
- **The honey thief's camp** (`greybough_thief_wall`, in the honey cleft: footprints and a draught) and the crawl from it to the
  hillside in the west. The book there says how to tell that she is about to wake.
- In the open: Tam's bread sack in the winter beds.

## Not played yet

Nobody has played it. Worth watching: whether a fleeing yearling can be caught by every class, whether six metres is the right
distance for her sleep, and whether somebody takes her for a hill, as the foresters did.
