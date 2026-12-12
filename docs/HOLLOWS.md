# Starter hollows

A hollow is an ordinary carved dungeon with a walk-in mouth. It has no map pin, instance, separate save or travel gate. The host can put a party in the same cave. The local review guide uses map coordinates in metres, with positive X east and positive Z south.

| Start | Entrance | Direction from town centre | X, Z | Level of local packs |
| --- | --- | --- | --- | --- |
| Valenport | Saltwick Cut | 406 m east | −2045, −493 | 3 |
| Valenport | Bellkeeper's Rest | 603 m south-southeast | −2280, 58 | 6 |
| Brambleford | Briarjaw Hollow | 390 m west-northwest | 238, −1206 | 3 |
| Brambleford | The Copper Lode | 510 m north-northeast | 843, −1798 | 5 |
| Oakhaven | Silkroot Grotto | 296 m north-northeast | 8, −2600 | 3 |
| Oakhaven | Greybough Deep | 633 m southwest | −507, −1827 | 6 |
| Grom-Vash | The Ash Vault | 381 m east-northeast | 4410, −2775 | 3 |
| Grom-Vash | Emberweb Rift | 629 m west-northwest | 3437, −2510 | 5 |

## Adding a site

1. Give the site a permanent id, town, name, theme, level and seed in `data/world/veridia/hollows.json`. Check the creature and boss ranges in `data/encounters.json` and the dressing in `data/looks/dungeons/hollows.json`. The current packs cover levels 3–7.
2. Run the approved `survey_hollows` check with the real continent. It prints candidate X, Z and yaw. Review the route from the town and commit the chosen anchor for the new site. Keep the existing anchors and seeds stable across updates so characters and camp saves stay in place.
3. `Warren::hollows` builds connected chambers at load. Cells on the frontier can branch or rejoin. Breadth-first numbering leaves a distant room for the guardian. The same geometry drives terrain, dressing and enemy placement. `game/tests/hollows.rs` checks approaches, roofs, headroom and the floor under each creature. Run the full-resolution population check too. An entrance changes which sites nearby species can use.
4. Use the [native walkthrough](TESTING.md) to review both directions. The script turns off aggro, walks in from the approach and returns. Its timing measures traversal only. Review combat separately.

## Working doors

Town thresholds come from the streamed building plans, including Pineward. Mine and barrow entrances have double doors. A moving collider follows each leaf. The first player or pet approaching sets the swing direction. The door waits for the last nearby party member to clear it before closing. A town that streams out takes its doors with it.
