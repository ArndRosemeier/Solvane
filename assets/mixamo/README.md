# Adobe Mixamo animations (encrypted)

`clips.pack` holds Solvane's combat animation clips: motion capture from **Adobe Mixamo**
(<https://www.mixamo.com>), retargeted for the MetaHuman skeleton by Actors' clip importer.
Mixamo's terms let a game use the animations but not hand them out as files, so they are
shipped only inside this one encrypted file. The game decrypts it in memory while loading
(`game/src/cliplib.rs`); the clips are never written to disk in the open.

Do not extract these animations or use them outside Solvane. Adobe's terms:
<https://helpx.adobe.com/creative-cloud/faq/mixamo-faq.html>.

The source is the clip library in the private PrivateAssets repo (`mixamo/clips/`, built
from `mixamo/packs/` by Actors `tools/import-makehuman/src/import-clips.ts`, then
`mixamo/tools/addprebuilt.mjs` adds the 19 swim and climb clips whose sources are lost: 333
clips). Rebuild the pack after changing it (the same library gives the same pack, byte for byte):

    cargo run --release -p solvane_game --example pack_clips -- <PrivateAssets>/mixamo/clips assets/mixamo/clips.pack
