# The walls round dungeon doors, and what treasure is kept in

`concept/` was drawn from a description alone (Meta Muse, 2026-12-28) before anything was built.

- `door_walls.jpg`: "a doorway in a wall across a dungeon passage", built eight ways: dry rubble, megaliths, ship's
  planks, logs, riveted iron, brick, carved temple blocks, roots over a post frame. What it teaches: each reads at once
  by the size of its pieces and by what frames the opening (posts, one huge stone, an arch, stepped frames), not by its
  colour. The frame stands proud, and the lintel is always the biggest piece.
- `chests.jpg`: six chests: a sea chest that leans out, a stone coffer under a slab, a riveted strongbox, a split log,
  a nailed crate, a bronze casket with a roof for a lid. What it teaches: the outline tells them apart from across a
  room, so give each another outline first and its ironwork second.

Built in `game/src/dungeon/delves/{surround,chests}.rs`. Shoot them with [`sights`](../sights/README.md):

```bash
cd game && SIGHT=door_walls SIGHT_OF=galleon,star_barrow,basalt_columns SIGHT_VIEWS="8,1.8,13>8,2.4,0" \
  python <Engine>/tools/verify.py sights --manifest-path Cargo.toml --shots 11
```
