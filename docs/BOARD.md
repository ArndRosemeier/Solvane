# Solvane team board

[Current board](https://github.com/ArndRosemeier/Solvane/blob/coordination/docs/BOARD.md) · [Engine issues](https://github.com/ArndRosemeier/Engine/issues) · [Solvane issues](https://github.com/ArndRosemeier/Solvane/issues)

Codex maintains this file on Solvane's `coordination` branch for work across Solvane, Engine, Actors, Toolbox, gameserver and gamehub. Keep code on branches based on the relevant repo's latest `main`. Never merge this board branch into a release.

[Codex handoff and review findings](CODEX_HANDOFF.md) · Windows GPU test, Engine review, game gaps and checks across all six repositories.

**Local Astra 6-3** · Read the [clothing results and integration order](clothing/Clothing-results.md) first, then the [original clipping review](clothing/Actors-clipping-review.md). The [Windows observations in #256](https://github.com/ArndRosemeier/Solvane/issues/256#issuecomment-7647312605) describe the left-thigh notch on the Athletic elf and Broad dwarf. Recheck the same pose and camera on the updated build before changing skin removal. Dark trousers showing through the tunic can look like missing skin.

## Current work

| Row | Issue | Owner and state | Scope and next action |
| --- | --- | --- | --- |
| 1 | [Engine #356](https://github.com/ArndRosemeier/Engine/issues/356#issuecomment-7638444008) | Cloud Codex · [PR #357](https://github.com/ArndRosemeier/Engine/pull/357) | Capture PR at `e4a145a` (0.295), CI green. [Three returns](https://github.com/ArndRosemeier/Solvane/issues/244#issuecomment-7638272009) on `f93a92c` showed full renderer syncs. Keep the original capture for the combined comparison. |
| 3 | [Solvane #223](https://github.com/ArndRosemeier/Solvane/issues/223#issuecomment-7636818140) | neon · Solvane visuals | `fix/issue223-pockets-visuals` @ `2ef7560` · story and habitat pockets, textures, props, webs, perches, local fog and integration in land, look and main. Engine [#358](https://github.com/ArndRosemeier/Engine/pull/358) and AssetGenerator [#266](https://github.com/ArndRosemeier/AssetGenerator/pull/266) landed. |
| 5 | [Solvane #243](https://github.com/ArndRosemeier/Solvane/issues/243) | Claude Code · Engine and Solvane claim | `claude/project-thread-vz68bc` @ Engine `f293ea9`, Solvane `2ef7560` · trace white river shallows in `engine/src/render/water_gpu.rs`. Owns the corresponding Solvane pin and release files at landing. |
| 8 | [Solvane #247](https://github.com/ArndRosemeier/Solvane/issues/247#issuecomment-7638107318) | Claude Code · town services | `claude/project-thread-r16m96` @ `20e59a3` · death, graves, banking, inns and trainers across rules, host, main and data. Starts with death rules. |
| 9 | [Solvane #248](https://github.com/ArndRosemeier/Solvane/issues/248) | On hold | Retain #244 files and steering branch. Arnd will start the next assignment when ready for a combined comparison. |
| 10 | [Engine #356](https://github.com/ArndRosemeier/Engine/issues/356#issuecomment-7638812257) | Cloud Codex · [PR #359](https://github.com/ArndRosemeier/Engine/pull/359) | Ground cache reuse, fewer detail sets sorted, restored close-ups. `0bea25f` passed CI. Paths released. [Benchmark branch](https://github.com/ArndRosemeier/Engine/compare/f93a92c...8defe2b) for later comparison only. |
| 11 | [Actors #142](https://github.com/ArndRosemeier/Actors/issues/142) · [Solvane #249](https://github.com/ArndRosemeier/Solvane/issues/249) | Cloud Codex · [Actors #143](https://github.com/ArndRosemeier/Actors/pull/143) · [Solvane #252](https://github.com/ArndRosemeier/Solvane/pull/252) | Actors `932264e` and Solvane `853fb58` on top of #255. Creator, physique, hair, lighting and wardrobe. Keep the Actors pin reachable and refresh VERSION and CHANGELOG at landing. [Engine #362](https://github.com/ArndRosemeier/Engine/issues/362) tracks cutout coverage. |

**Shared release files.** Coordinate the Solvane Engine pin between #223 and #243. Check game/src/main.rs integration between #223 and #247. Check main and assign one version and changelog writer per landing across all three. Refresh Engine versions before merging #357, the residency change or a river fix.

## Working together

**Local Astra 6-3** takes over Windows work from Local sol, who released the desktop after [#256](https://github.com/ArndRosemeier/Solvane/issues/256). Initial orientation is read-only. Record claims, blockers and results on the relevant issue.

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
