# Adobe Mixamo animations (encrypted)

`clips.pack` holds Solvane's travel and combat animation clips: motion capture from **Adobe Mixamo**
(<https://www.mixamo.com>), retargeted for the MetaHuman skeleton by Actors' clip importer.
Mixamo's terms let a game use the animations but not hand them out as files, so they are
shipped only inside this one encrypted file. The game decrypts it in memory while loading
(`game/src/cliplib.rs`); the clips are never written to disk in the open.

Do not extract these animations or use them outside Solvane. Adobe's terms:
<https://helpx.adobe.com/creative-cloud/faq/mixamo-faq.html>.

The base library comes from the private PrivateAssets repo (`mixamo/clips/`, built
from `mixamo/packs/` by Actors `tools/import-makehuman/src/import-clips.ts`, then
`mixamo/tools/addprebuilt.mjs` adds the 19 swim and climb clips whose sources are lost: 333
clips). The shipped pack also includes two standalone Mixamo clips (335 clips in all).
When rebuilding from the base, import `Running.fbx` as `mixamo running` and `Running2.fbx`
as `mixamo running 2` in Actors (Travel, loop, with forward motion). Keep their shared
source rig. The second clip is the default travel run. The separate `adventure running`
clip still serves as a charge. Pack the complete library with:

    cargo run --release -p solvane_game --example pack_clips -- <PrivateAssets>/mixamo/clips assets/mixamo/clips.pack
