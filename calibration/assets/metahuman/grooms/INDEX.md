# MetaHuman groom library: hair cards (Epic MetaHuman content, see README_ORIGIN.md)

Source: UE 5.8.4, MetaHuman Creator Core Data, `/MetaHumanCharacter/Optional/Grooms/GroomAssets/`.
Per groom: card mesh LOD1 (`*_CardsMesh_GroupN_LOD1.fbx`), plus LOD0 when all LOD0 groups together are under 25,000 verts,
and the card atlases `*_CardsAtlas_Attribute.png` and `*_CardsAtlas_Tangent.png` (Epic misspells Beard_M_Curly's atlases as `CardsAltas`).
Static meshes, binary FBX 2020, cm, Z-up. All were authored on and fit **`head/MH_Groom_Head.fbx`**
(`/MetaHumanCharacter/Optional/Grooms/GroomMesh/MH_Groom_Head`, the MetaHuman neutral head). UE re-binds them to each
character's head with a groom binding (RBF warp from MH_Groom_Head to the character's head); without that, they fit the neutral head only.
Long styles have two card groups (Group0 + Group1); use both.

Hair has no colour texture: colour comes from melanin/redness parameters (see `lorenzo_raw/INDEX.md`).
Attribute atlas channels are NOT verified (UE convention roughly: depth / coverage / root-to-tip U / seed).

Grooms with no card meshes in Core Data (strand-only in UE: stubble, buzz cuts): listed with empty files.

| Category | Groom | LOD0 verts (all groups) | LOD1 verts | exported | atlases |
|---|---|---|---|---|---|
| Hair | Hair_L_AfroCurly | 32591 | 24709 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_L_MessyClumps (2 groups) | 117085 | 57436 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_L_Straight (2 groups) | 36254 | 20837 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_L_StraightBangs (2 groups) | 35173 | 19972 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_M_BobBangs | 36420 | 18365 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_M_BobCurly | 31320 | 16430 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_M_BobMessy | 36413 | 21054 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_M_BobSlick | 36705 | 30384 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_M_BobStraight | 40136 | 24086 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_M_FauxMohawk | 21637 | 11936 | LOD1 + LOD0 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_M_Layered | 39852 | 17525 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_M_Mohawk | 28102 | 14268 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_M_SideSweptFringe | 27078 | 16849 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_M_TwistedBraids (2 groups) | 118354 | 76090 | LOD1 | Attribute 4096x4096, Tangent 4096x4096 |
| Hair | Hair_S_360Waves | – | – | none (strand-only) | – |
| Hair | Hair_S_AfroFade | 38591 | 24156 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_BaldingStubble | – | – | none (strand-only) | – |
| Hair | Hair_S_BobLayered | 40703 | 21780 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_BrushCut | 47800 | 47479 | LOD1 | Attribute 4096x4096, Tangent 4096x4096 |
| Hair | Hair_S_BuzzCut | – | – | none (strand-only) | – |
| Hair | Hair_S_Casual | 38730 | 22307 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_Clean | 34461 | 21516 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_Coil | 33345 | 22888 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_CoilBuzzCut | – | – | none (strand-only) | – |
| Hair | Hair_S_Cornrows | 72972 | 59281 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_CurlyFade | 42323 | 30238 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_HairLoss | 54545 | 20186 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_LowPonytail | 33552 | 19169 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_Messy | 46268 | 26490 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_Pixie | 35578 | 22793 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_PulledBack | 17500 | 9214 | LOD1 + LOD0 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_RecedeMessy | 42736 | 34750 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_SideSweptFringe | 36908 | 22656 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_SlickBack | 44114 | 28072 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_SweptUp | 102418 | 64638 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_Updo (2 groups) | 30654 | 18080 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_UpdoBraids (2 groups) | 39336 | 22367 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Hair | Hair_S_UpdoBuns | 46906 | 23746 | LOD1 | Attribute 4096x4096, Tangent 512x512 |
| Beards | Beard_L_Full | 19614 | 15930 | LOD1 + LOD0 | Attribute 4096x4096, Tangent 512x512 |
| Beards | Beard_L_Messy | 14464 | 12944 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Beards | Beard_M_Curly | 22548 | 16464 | LOD1 + LOD0 | Attribute 4096x4096, Tangent 512x512 |
| Beards | Beard_M_MuttonChops | 18840 | 12597 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Beards | Beard_M_Stubble | – | – | none (strand-only) | – |
| Beards | Beard_S_Curly | 22294 | 15384 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Beards | Beard_S_Full | 14622 | 9205 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Beards | Beard_S_PencilThin | 22290 | 17984 | LOD1 + LOD0 | Tangent 256x256, Attribute 512x512 |
| Beards | Beard_S_Stubble | – | – | none (strand-only) | – |
| Beards | Beard_S_Uneven | 22722 | 15344 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Beards | Goatee_L_Scraggly | 11699 | 6462 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Beards | Goatee_L_Wavy | 18865 | 12168 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Beards | Goatee_M_Pointed | 24025 | 17234 | LOD1 + LOD0 | Attribute 4096x4096, Tangent 512x512 |
| Beards | Goatee_M_Soulpatch | 20238 | 17243 | LOD1 + LOD0 | Attribute 4096x4096, Tangent 4096x4096 |
| Beards | Goatee_S_ChinStrap | 18414 | 9792 | LOD1 + LOD0 | Tangent 256x256, Attribute 2048x2048 |
| Beards | Goatee_S_SoulpatchStrip | 8579 | 6580 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Mustaches | Mustache_L_Full | 11764 | 6938 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Mustaches | Mustache_L_Handlebar | 13469 | 7501 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Mustaches | Mustache_L_Messy | 11256 | 5934 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Mustaches | Mustache_L_Scraggly | 14194 | 6492 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Mustaches | Mustache_L_Stubble | – | – | none (strand-only) | – |
| Mustaches | Mustache_L_Wavy | 4622 | 2852 | LOD1 + LOD0 | Tangent 256x256, Attribute 2048x2048 |
| Mustaches | Mustache_M_Curly | 7602 | 5864 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Mustaches | Mustache_M_Gunslinger | 10636 | 8288 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Mustaches | Mustache_M_Stubble | – | – | none (strand-only) | – |
| Mustaches | Mustache_S_ChinStrap | 14701 | 6462 | LOD1 + LOD0 | Tangent 256x256, Attribute 2048x2048 |
| Mustaches | Mustache_S_Curly | 17294 | 11128 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Mustaches | Mustache_S_Full | 11235 | 6340 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Mustaches | Mustache_S_Horseshoe | 10774 | 8444 | LOD1 + LOD0 | Tangent 256x256, Attribute 2048x2048 |
| Mustaches | Mustache_S_PencilThin | 12660 | 4908 | LOD1 + LOD0 | Tangent 256x256, Attribute 512x512 |
| Mustaches | Mustache_S_Stubble | – | – | none (strand-only) | – |
| Mustaches | Mustache_S_Uneven | 13522 | 9322 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Eyebrows | Eyebrows_L_Shaded | 5676 | 3572 | LOD1 + LOD0 | Attribute 4096x4096, Tangent 512x512 |
| Eyebrows | Eyebrows_M_Dense | 5449 | 4223 | LOD1 + LOD0 | Tangent 256x256, Attribute 2048x2048 |
| Eyebrows | Eyebrows_M_Fine | 5332 | 3360 | LOD1 + LOD0 | Tangent 256x256, Attribute 2048x2048 |
| Eyebrows | Eyebrows_M_FlatThick | 8154 | 5035 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Eyebrows | Eyebrows_M_Full | 5682 | 3670 | LOD1 + LOD0 | Tangent 256x256, Attribute 2048x2048 |
| Eyebrows | Eyebrows_M_Messy | 7138 | 3964 | LOD1 + LOD0 | Tangent 256x256, Attribute 2048x2048 |
| Eyebrows | Eyebrows_M_Natural | 3858 | 2604 | LOD1 + LOD0 | Tangent 256x256, Attribute 2048x2048 |
| Eyebrows | Eyebrows_M_Scraggly | 5576 | 4082 | LOD1 + LOD0 | Attribute 2048x2048, Tangent 256x256 |
| Eyebrows | Eyebrows_M_Shaded | 4704 | 4218 | LOD1 + LOD0 | Attribute 4096x4096, Tangent 512x512 |
| Eyebrows | Eyebrows_M_SlightArch | 6429 | 4198 | LOD1 + LOD0 | Tangent 256x256, Attribute 2048x2048 |
| Eyebrows | Eyebrows_M_Slit | 6874 | 6076 | LOD1 + LOD0 | Tangent 512x512, Attribute 4096x4096 |
| Eyebrows | Eyebrows_M_Swept | 4096 | 3161 | LOD1 + LOD0 | Tangent 256x256, Attribute 2048x2048 |
| Eyebrows | Eyebrows_M_Thick | 4896 | 3528 | LOD1 + LOD0 | Tangent 256x256, Attribute 2048x2048 |
| Eyebrows | Eyebrows_M_Thin | 4296 | 2758 | LOD1 + LOD0 | Tangent 256x256, Attribute 512x512 |
| Eyebrows | Eyebrows_M_Unruly | 4212 | 4227 | LOD1 + LOD0 | Tangent 256x256, Attribute 2048x2048 |
| Eyebrows | Eyebrows_M_Wide | 4492 | 3016 | LOD1 + LOD0 | Tangent 256x256, Attribute 2048x2048 |
| Eyebrows | Eyebrows_S_FlatThin | 4893 | 3449 | LOD1 + LOD0 | Tangent 256x256, Attribute 2048x2048 |
| Eyebrows | Eyebrows_S_Shaded | 3456 | 2548 | LOD1 + LOD0 | Attribute 4096x4096, Tangent 512x512 |

`grooms.json`: per groom: every card LOD (group, LOD, verts, tris), helmet LODs 5–7 (not exported), exported files, texture sizes.
