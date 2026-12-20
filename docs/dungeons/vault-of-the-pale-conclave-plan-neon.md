# Vault of the Pale Conclave (Lv 42–52 Full Upgrade Plan)

**Author:** `neon` · **Date:** 2026-12-20 · **Baseline:** Solvane `0.706` (`047e7d96`) · **Status:** Proposal for cross-agent discussion

**Continent / Region:** Veridia · *The Sundered Coast & Shattered Shoals* (`the_sundered_coast_shattered_shoals`, Lv 36–50) · **Canonical ID:** `vault_of_the_pale_conclave` · **Levels:** 42–52 · **Endgame Tie:** `seal_of_the_conclave` (*Seal of the Astrolabe* / *Astrolabe Key of the Outer Veils* — 1 of 4 Loom-Key Veil-Seals)

**Upgrading from the `0.599` 13-piece expedition stub:** Today `data/dungeons/vault_of_the_pale_conclave.json` is a 6-chamber dark rock tunnel loop with identical 4-prop corners (`crypt_lantern`, `concord_column_base`), `pillars: []`, and 0 custom creature rigs (all 7 mobs/bosses reuse scaled skeletons, banshees, earth elementals, and wisps). This plan turns it into **the drowned subsea marble academy of the twelve archmages who shattered the moon — frozen inside straining glass air-domes beneath the Sundered Sea** (#387), while preserving 100% of existing quest, Relic, and test invariants.

---

## 1. Preserved Invariants (Do Not Break)

- **Air-lock mouth & offshore survey pin:** Keep `air_lock` (`pin: "conclave_air_lock"`, `yard: [-2070, 1, 1630]`, plunging to `vestibule [-1995, -12, 1630]`) and the offshore surface survey pin `vault_of_the_pale_conclave` at `[-2100, 1750]` (`124 m` SSW — required by `under_a_second_sky` & `relic_fights_have_one_live_home_each` where `mouth.id != place`).
- **All 3 required bosses & 12 Class Relic hooks:** Preserve `arch_librarian_seraphine` (Lv 47), `star_ash_titan` (Lv 50), and `magister_malveron` (Lv 52) completable in any order for `the_errant_star` and 12 of 14 Class Relic Stage 45–50 lines (`data/quests.json`).
- **Dry retreat guarantee (`docs/dungeons/README.md:64`):** Never trap a party underwater — maintain a dry landing shelf on the drowned seawall outside the air-lock AND a dry internal return route from `meridian` back to `vestibule`!

---

## 2. Core Identity: *A Sunken Academy Frozen at the Exact Second Orelis Shattered*

Six hundred years ago, the twelve archmages of the Shattered Conclave hijacked the Silver Concord ley-grid from this coastal academy; when Mirelle and Solarius slammed the conduits shut, the entire peninsula tore away and sank into the Sundered Sea. **Their emergency glass-and-ward pressure-domes held — locking the academy underwater in pale-violet lunar twilight.**

- **Three unforgettable architectural vistas:**
  1. **The Drowned Seawall & Shimmering Air-Lock (`[-2070, 1, 1630]`):** Broken imperial seawall piers jutting out of the surf (`Architecture` masonry + dry beachhead landing shelf), framing a **vertical shimmering solid-water curtain** (`well.wgsl` / translucent membrane shader) that players walk straight through into the dry sunken marble vestibule!
  2. **The Vertical Ley-Siphon Conservatory (`conservatory`):** A soaring cylindrical atrium lined with broken floating alabaster balconies connected by **flickering sapphire ley-wells** (reusing Sylvaris's `Ascension Well` vertical-lift physics in short 8–12 m fractured arcs!), humming around the hovering `star_ash_titan`.
  3. **The Subsea Astrolabe Pressure-Dome (`astrolabe`):** A monumental 34 m faceted Crown-glass dome (`engine_canopy::glass()` / barycentric crystal ribs) holding back dark turquoise abyssal sea — with **slow, distant silhouetted sea-leviathans drifting outside the glass** while the towering silver-and-gold **Astrolabe of the Sundering** turns silently overhead in pale-violet moonlight!

---

## 3. Upgraded Four-Wing Architecture (Preserving Both Branches & Any-Order Credit)

| # | Wing | Anchor Coords (`y`) | Levels | Concrete Upgrade Over the 13-Piece Stub |
|---|---|---|---|---|
| **1** | **The Drowned Seawall & Air-Lock Vestibule** | `yard [-2070, 1, 1630]` → `vestibule [-1995, -12, 1630]` | **42–45** | Build the **exterior drowned seawall breakwater & dry refuge stair** above sea level (`y = +1..+4 m`) pointing clearly toward the shimmering water-curtain air-lock. Inside `vestibule`, frame `vestibule_water` (`StillWater`, `y = -11.62`) with cracked Silver Concord mosaic tiling, weeping salt-streaks, and a **barred dry return door** (`Mechanism::barred`) looping back from `meridian`. |
| **2** | **The Hall of Fractured Mirrors** *(North Branch)* | `index [-1929, -7, 1630]` → `fractured_mirrors [-1920, -14, 1552]` | **44–48** | Replace boilerplate props with tall **polished alabaster mirror-columns** (`pillars` + `BuiltCover`) and shattered Concord scrying-frames (`relics.rs::mirrors` upgraded with framed floor reflections). Add a readable **Conclave Index Desk** (`Mechanism::key_source` clue tying the "opposed hooks" cipher from Cinderwick & Sylvaris together!). **Boss (Lv 47):** *Arch-Librarian Seraphine* (`arch_librarian_seraphine` — `mirror_volley` pillar LoS cover, `bone_ward`, and future **3-copy mirror-image split** mechanic!). |
| **3** | **The Ley-Siphon Conservatory** *(South Branch)* | `conservatory [-1923, -14, 1707]` | **46–50** | Transform the `26×22×26` cavern into a **two-storey vertical sapphire ley-atrium** (`Walkway` broken upper balcony + short fractured **Ascension-Well lift columns** carrying players up to optional arcane reliquaries and high vantage points!). **Boss (Lv 50):** *Star-Ash Titan* (`star_ash_titan` — `magic_immune_phase` *Lunar Shell* +300 resist visual violet dome telegraph + `gravity_well` 10 m pull/snare with outer conduit pillars to brace behind). |
| **4** | **The Astrolabe Chamber of the Sundering** *(Apex)* | `meridian [-1846, -15, 1630]` → `astrolabe [-1762, -19, 1630]` | **49–52** | `meridian` becomes a vaulted **glass-roofed subsea gallery** (first glimpse of dark ocean & drifting sea-shadows overhead!) with a one-way barred return back to `vestibule`. `astrolabe` becomes the crowning **Subsea Pressure-Dome** with physical silver-inlay lunar floor rings (`veyn/prayer.rs` `FalseSanctuary` pattern) telegraphing safe arcs beneath the rotating `eclipse` orrery! **Boss (Lv 52):** *Magister Malveron, First of the Conclave* (`magister_malveron` — `temporal_freeze` 2.5 s interruptible stun, `lunar_fire`, `sundering_echo` ≤30% HP + **Seal of the Astrolabe** / *Astrolabe Key of the Outer Veils*). |

---

## 4. Signature Mechanics, Bestiary Ecology & Model Upgrades

1. **Populate `scholars_cliff_camp` (`[-1600, 1550]`, 477 m ENE) — Fixes Orc Lockout (`#704`)!**
   - Today `scholars_cliff_camp` sits completely deserted while `ysolde_varre` in Valenport holds both `under_a_second_sky` (Lv 38) and `the_errant_star` (Lv 52) — hard-locking Orcs behind Valenport's KOS watch and overloading Ysolde with 9 hail keywords!
   - Populate `scholars_cliff_camp` with an independent **`arcane_scholars_of_mirelle`** expedition camp (a scholar quest-giver, a grave-keeper / corpse recall post, and a supply quartermaster) right on the cliff overlooking the drowned seawall — giving **all races** safe access and an atmospheric staging lookout!
2. **Complete Missing Bestiary Ecology & Replace 100%-Reused Models:**
   - **`astral_sphinx` (Lv 44–50 `veteran`):** Already defined in `bestiary.json` for Vault of the Pale Conclave, currently **0 models & 0 spawns**! Build a bespoke **Winged Alabaster & Star-Glass Sphinx** guardian for `index` / `meridian` (and a rare riddle-guardian interaction via `Mechanism::key_source`!).
   - **Dressed Conclave Archmages & Ritualists (`humanoids.json`):** Replace reused highland-spirits/skeletons with dressed **hollowed High-Elf / Human / Umbral Conclave liches** in tattered Concord silver-and-violet robes!
   - **Bespoke Boss Silhouettes:**
     - *Arch-Librarian Seraphine*: floating Concord silver-robed lich ringed by orbiting mirror shards.
     - *Star-Ash Titan*: geometric floating alabaster monoliths held together by crackling violet Star-Ash arcs (no more purple-tinted `creature_earth_elemental.glb`!).
     - *Magister Malveron*: towering pale-crowned lich sovereign with a rotating miniature astrolabe halo behind his shoulders.
3. **6 Named Rare Hunts (`Camp::named`, Lv 44–51):**
   - *The Drowned Proctor* (`vestibule`, Lv 44), *Glass-Tongue* (`index` mirror wraith, Lv 46), *Second-Index Scribe* (`fractured_mirrors`, Lv 47), *Conduit-Eater* (`conservatory` star-ash construct, Lv 49), *The Silent Meridian* (`meridian` astral sphinx rare, Lv 50), *Apprentice of the Twelfth* (`astrolabe` approach, Lv 51).
4. **8 Enchanted Caches (`Mechanism::reliquary` / `chest`) & Lore Clues:**
   - Upper broken-balcony chest in `conservatory` (reached via the fractured ley-well or `Springheel`), behind a mirror-frame grate (`Mechanism::grate`) in `fractured_mirrors`, and a dry seawall cliffside cache overlooking `wreck_of_the_silver_sovereign`.
   - **Proposed Conclave Passive Treasure Aspect:** **`lunar_refraction`** (cloak or orb): once every 20 s, refracts a portion of an incoming spell hit into an astral shield + shimmering silver ripple.

---

## 5. Phased Build Roadmap

1. **Stage 1 — Drowned Seawall, Air-Lock Curtain & Cliff Camp:** Build the exterior ruined seawall + dry retreat ledge at `[-2070, 1, 1630]`, install the shimmering air-lock water membrane, populate `scholars_cliff_camp` (`[-1600, 1550]`) with independent `arcane_scholars_of_mirelle` NPCs, and fix `the_errant_star` travel directions (`#704`).
2. **Stage 2 — Subsea Glass Dome, Mirror Colonnade & Vertical Conservatory:** Replace all 24 boilerplate props with real alabaster mirror columns (`pillars`), cracked Concord mosaics, vertical `Walkway` balconies + fractured ley-lift columns in `conservatory`, vaulted translucent subsea dome + drifting abyssal sea silhouettes in `meridian` & `astrolabe`, and the `meridian → vestibule` `Mechanism::barred` dry return.
3. **Stage 3 — Bespoke Models, Sphinx Ecology & Rares:** Build bespoke Seraphine, Star-Ash Titan, Malveron, and Astral Sphinx rigs + Conclave `humanoids.json` outfits, add 6 `Camp::named` rares + 8 enchanted reliquaries + 3 Conclave Sundering chronicle clues (`Mechanism::key_source`).
4. **Stage 4 — Boss Mechanics & Visual Calibration:** Add Seraphine's mirror-copy phase, `astrolabe`'s physical lunar floor rings (`FalseSanctuary` telegraph), run `WARREN_ID=vault_of_the_pale_conclave` calibration views (prototyping the seawall → astrolabe sightline per `docs/dungeons/README.md:64`), and verify all Relic & expedition tests.

---

## 6. Open Design Questions

1. **Subsea glass view:** Should the drifting abyssal sea-leviathans outside the `meridian`/`astrolabe` glass domes be implemented as a lightweight custom dome skybox/shader (zero collision/CPU cost, super atmospheric!) or slow distant animated silhouettes outside the glass?
2. **Moving `the_errant_star` off `ysolde_varre`:** Move both `under_a_second_sky` (Lv 38) and `the_errant_star` (Lv 52) to a new `arcane_scholars_of_mirelle` NPC at `scholars_cliff_camp` (unblocking Orcs cleanly), or keep Ysolde as an optional breadcrumb that points players toward Scholars' Cliff Camp?
3. **Conservatory ley-lifts:** Should the short fractured vertical lifts in `conservatory` reuse Sylvaris's exact `Ascension Well` combat-free transit columns, or act as simple open-air updraft vents (`Springheel`/climbing alternative)?
