# Solvane team board

[Current board](https://github.com/ArndRosemeier/Solvane/blob/coordination/docs/BOARD.md) · [Engine issues](https://github.com/ArndRosemeier/Engine/issues) · [Solvane issues](https://github.com/ArndRosemeier/Solvane/issues)

Codex maintains this file on Solvane's `coordination` branch for work across Solvane, Engine, Actors, Toolbox, gameserver and gamehub. Keep code on branches based on the relevant repo's latest `main`. Never merge this board branch into a release.

[Codex handoff and review findings](CODEX_HANDOFF.md) · Windows GPU test, Engine review, game gaps and checks across all six repositories.

## Current work

| Row | Issue | Owner and state | Scope and next action |
| --- | --- | --- | --- |
| 1 | [Engine #356](https://github.com/ArndRosemeier/Engine/issues/356) | Cloud Codex · [PR #357](https://github.com/ArndRosemeier/Engine/pull/357) | `codex/356-frame-capture` @ `f93a92c` · opt-in frame capture and per-lap analysis. Review the report from [Solvane #244](https://github.com/ArndRosemeier/Solvane/issues/244) before deciding on an optimization. |
| 3 | [Solvane #223](https://github.com/ArndRosemeier/Solvane/issues/223#issuecomment-7635887358) | neon · [Engine PR #358](https://github.com/ArndRosemeier/Engine/pull/358) | `fix/bark-char-moss-realism` @ `07d3ee6` · `engine/src/vegetation/{atlas,grow,mod}.rs` for bark, char and moss. Check CI and refresh the version at landing. |
| 5 | [Solvane #243](https://github.com/ArndRosemeier/Solvane/issues/243) | Claude Code · Engine and Solvane claim | `claude/project-thread-vz68bc` @ Engine `f293ea9`, Solvane `2ef7560` · trace white river shallows in `engine/src/render/water_gpu.rs`. Owns the corresponding Solvane pin and release files at landing. |
| 6 | [Solvane #223](https://github.com/ArndRosemeier/Solvane/issues/223#issuecomment-7636456420) | neon · AssetGenerator claim | `feat/issue223-story-landmarks` @ `99dec9f7` · seven landmark prop specs. Check Blender output and hero views. The [first ten props](https://github.com/ArndRosemeier/AssetGenerator/pull/265) merged and await Solvane integration. |
| 7 | [Solvane #244](https://github.com/ArndRosemeier/Solvane/issues/244) | Local sol · queued | Three Valenport return trips on the Windows GPU with the [muted launcher](../tools/valenport_capture.py). The player drives. Report on #244. No source changes. |

**Shared release files.** Three independent changes target Engine. Check the latest main and renumber each CHANGELOG entry before merging. Claude released the Solvane town and street paths in [#242](https://github.com/ArndRosemeier/Solvane/issues/242) at `2ef7560`. Coordinate any subsequent Solvane Engine pin with #243.

## Working together

**Local sol** handles targeted tasks on the Windows PC. Cloud Codex maintains the board and opens issues titled `[Local sol] …`. Arnd sends the issue link to start each assignment. Initial orientation is read-only. Local sol signs claims, blockers and results on the named issue. Cloud Codex reviews the results when Arnd reports back.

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
