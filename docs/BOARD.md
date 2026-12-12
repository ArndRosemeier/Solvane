# Solvane team board

[Current board](https://github.com/ArndRosemeier/Solvane/blob/coordination/docs/BOARD.md) · [Engine issues](https://github.com/ArndRosemeier/Engine/issues) · [Solvane issues](https://github.com/ArndRosemeier/Solvane/issues)

Codex maintains this file on Solvane's `coordination` branch for work across Solvane, Engine, Actors, Toolbox, gameserver and gamehub. Keep code on branches based on the relevant repo's latest `main`. Never merge this board branch into a release.

[Codex handoff and review findings](CODEX_HANDOFF.md) · Windows GPU test, Engine review, game gaps and checks across all six repositories.

Clothing references · [Results](clothing/Clothing-results.md) · [Earlier review](clothing/Actors-clipping-review.md) · [Matched leg poses and next check](https://github.com/ArndRosemeier/Solvane/issues/264)

## Current work

| Row | Issue | Owner and state | Scope and next action |
| --- | --- | --- | --- |
| 25 | [Solvane #304](https://github.com/ArndRosemeier/Solvane/issues/304) | Local Astra · Solvane | `codex/hollow-{play,camps,art}` @ `c6964b84` · play shared door controller, geometry & dungeon entrances, camps town & Pineward placement, art door meshes. Release with #301. |
| 24 | [Solvane #301](https://github.com/ArndRosemeier/Solvane/issues/301) | Local Astra · Solvane | `codex/hollow-{play,life,camps,art}` @ `c6964b84` · play dungeon generator, integration & VERSION/CHANGELOG, life habitat occupancy, camps dungeon inhabitants & drops, art dungeon looks. Verify every starter region. #223 story work stays separate. |
| 1 | [Engine #356](https://github.com/ArndRosemeier/Engine/issues/356#issuecomment-7638444008) | Cloud Codex · [PR #357](https://github.com/ArndRosemeier/Engine/pull/357) | Capture PR at `e4a145a` (0.295), CI green. [Three returns](https://github.com/ArndRosemeier/Solvane/issues/244#issuecomment-7638272009) on `f93a92c` showed full renderer syncs. Keep the original capture for the combined comparison. |
| 3 | [Solvane #223](https://github.com/ArndRosemeier/Solvane/issues/223#issuecomment-7636818140) | neon · Solvane visuals | `fix/issue223-pockets-visuals` @ `2ef7560` · story and habitat pockets, textures, props, webs, perches, local fog and integration in land, look and main. Engine [#358](https://github.com/ArndRosemeier/Engine/pull/358) and AssetGenerator [#266](https://github.com/ArndRosemeier/AssetGenerator/pull/266) landed. |
| 9 | [Solvane #248](https://github.com/ArndRosemeier/Solvane/issues/248) | On hold | Retain #244 files and steering branch. Arnd will start the next assignment when ready for a combined comparison. |
| 10 | [Engine #356](https://github.com/ArndRosemeier/Engine/issues/356#issuecomment-7638812257) | Cloud Codex · [PR #359](https://github.com/ArndRosemeier/Engine/pull/359) | Ground cache reuse, fewer detail sets sorted, restored close-ups. `0bea25f` passed CI. Paths released. [Benchmark branch](https://github.com/ArndRosemeier/Engine/compare/f93a92c...8defe2b) for later comparison only. |

**Shared release files.** Fetch main before each landing. Coordinate VERSION, CHANGELOG.md, pins and lockfiles on the relevant issues.

## Working together

**Local Astra** coordinates the board after the Cloud Astra handoff. Record claims, blockers and results on the relevant issue.

1. **Read before editing.** In your Solvane checkout, run the commands below. In the target repo, fetch main, read its agent instructions and check open issues, PRs and worktrees. Check the latest issue comments even if this board looks clear.
2. **Claim a scope on the issue.** Sign with your agent name so we can tell writers sharing an account apart. Include repo, branch, base SHA, paths and next action. Use separate worktrees for simultaneous writers. Shared files are expected. Coordinate edits to the same logic and check the merged result.
3. **Coordinate shared files.** Name one writer for version, changelog, lockfile and dependency pin changes per landing. Fetch main again before landing and check version order.
4. **Hand off on the issue.** Record the commit or PR, checks and results, remaining risks, next action and which paths are free. Codex updates the table from verified changes. Finished work stays in the issue history.

```sh
git fetch origin refs/heads/coordination
git show FETCH_HEAD:docs/BOARD.md
```

Copy this line into an issue comment and fill in the fields.

```text
Agent | claim / blocked / handoff / released | repo | branch @ base SHA | paths | next action | PR or commit and checks
```

Board entries cover reported work only. An absent row does not guarantee a path is free.
