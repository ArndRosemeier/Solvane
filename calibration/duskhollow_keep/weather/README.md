# Duskhollow Keep Storm Weather Verification (Issue #204)

Verification shots captured with `Engine/tools/verify.py continent` against `data/world/veridia/weather.json` and `game/src/weather.rs` (muted, `SOLVANE_MUTE=1`).

## Shots

1. **Duskhollow Keep site (`[2150, 1850]`), 23:00, `SOLVANE_WEATHER=storm`**
   - `keep_storm_dark.png` (frame 6, pre-flash): brooding midnight overcast, `weather_spot = "duskhollow_keep"`, `weather_rain = 0.95`, `weather_wetness = 0.97`.
   - `keep_storm_flash.png` (frame 10, mid-flash): cool blue-white cloud backlighting (`weather_lightning_peak = 0.895`, `weather_lightning_strikes = 1`), forked lightning bolt, visible rain streaks catching the flash, and wet ground reflection.
   - Command:
     ```bash
     SOLVANE_MUTE=1 CONT_QUALITY=low ENGINE_FIXED_DT=0.05 CONT_VIEW=place \
       CONT_EYE="2150,1850,4.5" CONT_LOOK="2280,1980,55.0" CONT_HOUR=23 \
       SOLVANE_WEATHER=storm \
       python3 ../Engine/tools/verify.py continent --manifest-path Cargo.toml \
         --debug --width 800 --height 450 --frames 12 --shots 6,10
     ```

2. **Across Duskhollow Fen (`[1796, 1496]`, 500.6 m SW looking NE toward `[2150, 1850]`), 23:00, natural weather (no override)**
   - `fen_to_keep_quiet.png` (frame 10, quiet): observer stands outside the Keep's `250 m + 180 m = 430 m` smoothstep fade (`weather_spot = "none"`, untouched Duskhollow Fen drizzle `weather_rain = 0.345`).
   - `fen_to_keep_distant_flash.png` (frame 33, distant flash): natural Keep storm strike at `t = 2.85 s` backlights the distant clouds over Duskhollow Keep with a forked bolt (`weather_lightning = 0.444`, `weather_lightning_strikes = 1`) while the foreground fen silhouette stays dark.
   - Command:
     ```bash
     SOLVANE_MUTE=1 CONT_QUALITY=low ENGINE_FIXED_DT=0.09 CONT_VIEW=place \
       CONT_EYE="1796,1496,5.5" CONT_LOOK="2080,1860,130.0" CONT_HOUR=23 \
       python3 ../Engine/tools/verify.py continent --manifest-path Cargo.toml \
         --debug --width 800 --height 450 --frames 33 --shots 10,32
     ```
