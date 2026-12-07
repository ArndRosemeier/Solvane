# RBStudio work animations (encrypted)

`clips.pack` holds the townsfolk's work clips: smiths at forge and anvil, cooks, carpenters at the
bench, people chopping, hoeing, digging, harvesting, fishing, sitting on benches to drink and eat.
They are motion capture from **RBStudio, "BUNDLE Survivors Animations"**, bought on Fab under the
**Fab Standard License**, converted for the MetaHuman skeleton by `tools/clips/rbstudio_clips.py`.

The licence lets a game ship the animations inside the game but never hand them out as files on
their own, free or paid, or put them in a public repository in the open. So they are shipped only
inside this one encrypted file, the same way as the Mixamo clips: the game decrypts it in memory
while loading (`game/src/cliplib.rs`) and never writes the clips to disk in the open.

Do not extract these animations or use them outside Solvane. Fab's licence:
<https://www.fab.com/eula>.

The source is the BVH export in the private PrivateAssets repo (`fab-rbstudio-survivors/`, with
its `manifest.json`). Which clips go in, and their loops, is `tools/clips/rbstudio.json`. Rebuild
the pack after changing it:

    python tools/clips/rbstudio_clips.py <PrivateAssets>/fab-rbstudio-survivors /tmp/rb-lib
    cargo run --release -p solvane_game --example pack_clips -- /tmp/rb-lib assets/rbstudio/clips.pack
