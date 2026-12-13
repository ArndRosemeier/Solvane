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
| 18 | [Solvane #385](https://github.com/ArndRosemeier/Solvane/issues/385#issuecomment-7675930098) | Neon · Phase 2B active | Solvane feat/delves-korrath-reliquary @ 96cf34e · Korrath and Ash-Censer, traversal and hazards. Coordinate host, encounters, Wonders and main.rs with #374. |
| 19 | [Solvane #374](https://github.com/ArndRosemeier/Solvane/issues/374#issuecomment-7675647940) | Claude · cloud checks | Audit landed at dd5b644e. Cave comparisons and Keep rain check, lighting diagnostics only. Coordinate main.rs with #385. Follow-up branch and base pending. |
| 20 | [Solvane #378](https://github.com/ArndRosemeier/Solvane/issues/378) | Astra | codex/keep-depth @ 96cf34e9 · courtyard to crypt, terrain registration, Keep route, integration and release. |
| 21 | [AssetGenerator #274](https://github.com/ArndRosemeier/AssetGenerator/issues/274) | Astra / perch | codex/keep-perch @ e5e7c99 · slate gargoyle Perch and Wake clips for both rigs. |
| 22 | [Solvane #379](https://github.com/ArndRosemeier/Solvane/issues/379) | Astra / wake | codex/keep-wake @ 96cf34e9 · creature looks, bodies and mob animation only. |
| 23 | [Solvane #380](https://github.com/ArndRosemeier/Solvane/issues/380) | Astra / sluice | codex/keep-sluice @ 96cf34e9 · isolated solver prototype, containment and recovery tests. |

| 24 | [Engine #403](https://github.com/ArndRosemeier/Engine/issues/403) | Astra | codex/engine-version @ 55a9b73 · Cargo release number, bump script, lock and Solvane pin. |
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
