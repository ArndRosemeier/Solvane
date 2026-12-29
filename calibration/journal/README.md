# The quest book and the Loom-Key's page

Look at the quest book by itself, without land or town (about a minute without a GPU):

```text
cargo build -p solvane_game --example journal
cd game
JOURNAL_VIEW=key JOURNAL_SEALS=seal_of_the_forge ENGINE_VERIFY=/tmp/key ENGINE_VERIFY_FRAMES=40 xvfb-run ../target/debug/examples/journal
```

The switches are at the top of `game/examples/journal.rs`: a quest under way, a person speaking, the key's page.
Where finished quests lead: `JOURNAL_DONE=the_drawer_that_hums JOURNAL_LEVEL=5` (with `JOURNAL_VIEW=list` as the list on the HUD).

The signs over quest givers, one in each colour: `JOURNAL_VIEW=signs JOURNAL_LEVEL=12`. A giver's list: `JOURNAL_VIEW=tilda_tin JOURNAL_LEVEL=12`.

`loom_key_etching.webp` is the key as an etching (Meta Muse 2, 2026-12-25). `cut_key.py` cuts it at its joints into the
four pieces and the faint trace in `game/ui/img/loom_key/`, each named after its seal in `data/endgame.json`. Prompt:

> Antique copperplate etching of one single tall ornate fantasy key, standing exactly upright and centred, bow at the top, teeth at the bottom, seen straight from the front. Pure black ink lines with fine cross-hatching on a plain pure white background, no paper texture, no shadow on the ground, no text, no border. The key is visibly made of four different pieces joined one above the other, from top to bottom: (1) the bow, a round ring crowned with five sharp icicles, frosted; (2) under it the collar, a small astrolabe disc holding a full moon with a bite out of it, held by two curved arms; (3) the long straight shaft, wound around by one scaled serpent tail; (4) the bit at the foot, heavy dwarven smithwork, stepped rectangular teeth pointing to the right, hammer marks. Clear thin joints between the four pieces. Tall narrow composition, the key fills the whole height, wide white margins left and right.
