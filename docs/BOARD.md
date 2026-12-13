# Solvane team board

[Current board](https://github.com/ArndRosemeier/Solvane/blob/coordination/docs/BOARD.md) · [Engine issues](https://github.com/ArndRosemeier/Engine/issues) · [Solvane issues](https://github.com/ArndRosemeier/Solvane/issues)

Codex maintains this file on Solvane's `coordination` branch for work across Solvane, Engine, Actors, Toolbox, gameserver and gamehub. Keep code on branches based on the relevant repo's latest `main`. Never merge this board branch into a release.

[Codex handoff and review findings](CODEX_HANDOFF.md) · Windows GPU test, Engine review, game gaps and checks across all six repositories.

Clothing references · [Results](clothing/Clothing-results.md) · [Earlier review](clothing/Actors-clipping-review.md) · [Matched leg poses and next check](https://github.com/ArndRosemeier/Solvane/issues/264)

## Current work

| Row | Issue | Owner and state | Scope and next action |
| --- | --- | --- | --- |
| 1 | [Engine #356](https://github.com/ArndRosemeier/Engine/issues/356#issuecomment-7638444008) | Cloud Codex · [PR #357](https://github.com/ArndRosemeier/Engine/pull/357) | Capture PR at `e4a145a` (0.295), CI green. [Three returns](https://github.com/ArndRosemeier/Solvane/issues/244#issuecomment-7638272009) on `f93a92c` showed full renderer syncs. Keep the original capture for the combined comparison. |
| 9 | [Solvane #248](https://github.com/ArndRosemeier/Solvane/issues/248) | On hold | Retain #244 files and steering branch. Arnd will start the next assignment when ready for a combined comparison. |
| 10 | [Engine #356](https://github.com/ArndRosemeier/Engine/issues/356#issuecomment-7638812257) | Cloud Codex · [PR #359](https://github.com/ArndRosemeier/Engine/pull/359) | Ground cache reuse, fewer detail sets sorted, restored close-ups. `0bea25f` passed CI. Paths released. [Benchmark branch](https://github.com/ArndRosemeier/Engine/compare/f93a92c...8defe2b) for later comparison only. |

| 33 | [Solvane #383](https://github.com/ArndRosemeier/Solvane/issues/383) | Local Astra | codex/vault-keep @ e7dc3d8e · Warren, gate, integration, release and checks. |
| 34 | [Solvane #383](https://github.com/ArndRosemeier/Solvane/issues/383) | Astra / stone | codex/vault-stone @ e7dc3d8e · Ossuary masonry, still aisle and door art. |
| 35 | [Solvane #383](https://github.com/ArndRosemeier/Solvane/issues/383) | Astra / baron | codex/vault-baron @ e7dc3d8e · Boss, quests, faction and loot. |
| 36 | [Solvane #380](https://github.com/ArndRosemeier/Solvane/issues/380) | Astra / flow | codex/vault-flow @ e7dc3d8e · Local water solver and surface. |
| 38 | [Solvane #406](https://github.com/ArndRosemeier/Solvane/issues/406) | Astra / rules | codex/rune-rules @ e7dc3d8e · Rune data, scaling and rolls. |
| 39 | [Solvane #406](https://github.com/ArndRosemeier/Solvane/issues/406) | Astra / host | codex/rune-host @ e7dc3d8e · Host, learning, save, party. |
| 40 | [Solvane #406](https://github.com/ArndRosemeier/Solvane/issues/406) | Astra / ui | codex/rune-ui @ e7dc3d8e · Book, bags, vendor previews. |
| 41 | [Solvane #406](https://github.com/ArndRosemeier/Solvane/issues/406) | Astra / grades | codex/rune-grades @ e7dc3d8e · Integration, checks and release. |
| 42 | [Solvane #407](https://github.com/ArndRosemeier/Solvane/issues/407) | Local Astra | codex/rune-grades @ 166789e4 · HUD and world con colours. |
| 43 | [Solvane #409](https://github.com/ArndRosemeier/Solvane/issues/409) | Local Astra | codex/reserve-curve @ 166789e4 · Class resource recovery, checks and release. |
| 44 | [Solvane #409](https://github.com/ArndRosemeier/Solvane/issues/409) | Astra / steel | codex/burn-steel @ 166789e4 · Warrior, monk, rogue, ranger data. |
| 45 | [Solvane #409](https://github.com/ArndRosemeier/Solvane/issues/409) | Astra / grace | codex/burn-grace @ 166789e4 · Cleric, shaman, druid, paladin, bard data. |
| 46 | [Solvane #409](https://github.com/ArndRosemeier/Solvane/issues/409) | Astra / shade | codex/burn-shade @ 166789e4 · Shadowknight, necromancer, enchanter, magician data. |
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
