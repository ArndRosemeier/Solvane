# The keeper's window

Follow the broken white balusters to the gap in the west rail. Look between the two timber rails for a keeper crossing one amber window.

[Route concepts](concept/README.md) · [Site survey](../../docs/dungeons/underways-survey.md) · [Scene checks](../../docs/SCENE_QUALITY.md) · [Playable geometry](../../data/dungeons/underways.json)

The lower left concept sets three targets. The red brick has fallen away unevenly. An older pale balustrade frames the break. The only warm light in the drop has a moving shadow. The prototype uses an existing timber gantry, a tower rising from the chamber floor and a single emissive arch. The original survey measured a temporary empty chamber. The playable approach moved the eye onto the gantry. The new sightline runs 94.67 m west and 121.6 m down, about 154.1 m in all.

**GPU review pending.** No captures, timings or comparisons have been made here. Check the falling water and crab from the rail. Walk to the actual signal room via the Buried City and compare its view with the lower camera. The distant figure needs to stay legible with the shutter moving.

## Repeat the views

Use [the run procedure](../../docs/TESTING.md) with a fresh verify output folder and disposable saves. Record both repository revisions, the GPU, measured pixel dimensions and when the terrain settles. Use Veridia, Underways seed 1. Run the built game from `game/` with the following PowerShell settings.

```powershell
$env:SOLVANE_START = 'cinderwick:market'
$env:SOLVANE_SHOT = 'landscape'
$env:SOLVANE_MUTE = '1'
$env:SOLVANE_HOUR = '16.8'
$env:SOLVANE_CLOCK = 'stop'
$env:SOLVANE_WEATHER = 'clear'
$env:ENGINE_WIDTH = '1280'
$env:ENGINE_HEIGHT = '720'
$env:ENGINE_FIXED_DT = '0.016666667'
$approach = '-1453.5,-24.4,3452,-1455.9,-25,3442'
$break = '-1454.65,-24.4,3444,-1455.9,-25,3442'
$down = '-1455.33,-24.4,3442,-1550,-146,3442'
$up = '-1549.95,-146,3442,-1455.33,-24.4,3442'
$env:SOLVANE_TOUR = (@($approach,$approach,$break) + (@($down) * 13) + @($up,$up)) -join ';'
$env:ENGINE_VERIFY_FRAMES = '1120'
$env:ENGINE_VERIFY_SHOTS = '115,175,215,235,255,355,455,475,495,715,895,1075'
```

| Frames at 60 Hz | Look for |
| --- | --- |
| 115 | The white interruption on the west rail reads on the walk north. Both ends of the deck meet rock. |
| 175 | Look for visible joints, damaged stone and a clear walking lane past the brickwork. |
| 215–895 | Track the keeper across the arch and back. The two crossings should be visible without zoom, a lighting override or an opponent waking in the drop. |
| 1075 | Identify the same gap from below. Check whether rock or the deck hides the upper mark. |

The keeper takes 12 seconds per cycle and passes the centre at seconds 4 and 8 of the host clock. Loading can offset the capture frames. At 720p and 70° vertical field of view, the 3 m opening spans about 10 pixels. The projected height of the keeper is only about 4 pixels. Sideways motion and contrast matter most. Save raw frames locally. Compare the same camera and phase before and after each change.

## Walk it too

Unset `SOLVANE_TOUR`. Walk the inspection passage with the normal camera and belt lantern. Try the west rail with short and tall characters, then cross back with a companion. Watch for a timber rail covering the signal as the eye height changes. Return to the surface during a crossing and check that nothing shines through the street. Repeat after reloading and with a guest still on the gantry. Check draw counts, memory and `hitch.log` on the round trip. If the light disappears behind the timber at ordinary height, review the gap and camera clearance before changing the brightness.

The tour alone cannot earn the sketch. Stand at the broken rail and look down through the gap until **One lit window** appears. Open the journal, switch between Sketch and Quests and check the title and drawing at 720p. Have a guest look away at the same spot. Check that each character keeps their own result after rejoining.

Repeat from the signal room first on a second character. Look up to the white rail, then visit the rail and look down. Both orders should complete the two-view sketch. Check the [district references](concept/README.md) from the approaches to the Below Market and the flood engine.

For a separate court comparison use `-1485,-20.4,3530,-1479.85,-20.75,3530` for the spoon throne and `-1486,-20.4,3533,-1486,-21.45,3536.75` for the outlet. Repeat after trading the ring and releasing the cheese. Look for the blue ring on the king’s spoon and a legible bell mark on the repair.

The local geometry and visibility tests run with `cargo test --locked -p solvane_game --lib dungeon::underways`. They check the lines through the two rail faces, the unlit floor below the signal, the moving mesh and the surface visibility switch. Judging the shot still requires the live view.


## Salt cellar

Use the [cellar concepts](concept/salt-cellar.md) and [hunt procedure](../../docs/TESTING.md#the-escaped-apprentice). From the dry bend, face west down the last passage. Compare the view from `-1545,-20.4,3564,-1557,-20.9,3564` with the flank view from `-1553,-20.4,3559,-1557,-20.8,3564`. Check that the warning stays visible across the floor and that the charge ends at the crystals when it strikes salt. Repeat during normal play with a guest and inspect the first attack in `hitch.log`.
