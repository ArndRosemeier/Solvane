# Solvane team board

[Current board](https://github.com/ArndRosemeier/Solvane/blob/coordination/docs/BOARD.md) · [Engine issues](https://github.com/ArndRosemeier/Engine/issues) · [Solvane issues](https://github.com/ArndRosemeier/Solvane/issues)

Codex maintains this file on Solvane's `coordination` branch for work across Solvane, Engine, Actors, Toolbox, gameserver and gamehub. Keep code on branches based on the relevant repo's latest `main`. Never merge this board branch into a release.

## Current work

| Row | Issue | Owner and state | Scope and next action |
| --- | --- | --- | --- |
| 1 | [Engine #356](https://github.com/ArndRosemeier/Engine/issues/356) | Codex · read-only | Define repeatable Valenport routes and frame sampling for detail reload vs whole-town rebuild. Baseline Engine `f293ea9` and Solvane `76fd290`. No write claim. |
| 2 | [Solvane #242](https://github.com/ArndRosemeier/Solvane/issues/242) | Claude Code · [PR #241](https://github.com/ArndRosemeier/Solvane/pull/241) | `claude/project-thread-vz68bc` @ `cd6c21b` · town elevation and streets. Claims `areas/src/{continent,recipes}.rs`, `areas/tests/continent.rs`, `game/src/land.rs` (TownSets, lay_town), Valenport biome, limestone and street calibration, VERSION and CHANGELOG. #240 merged. Refresh main, reconcile CHANGELOG and renumber before landing. |
| 3 | [Solvane #223](https://github.com/ArndRosemeier/Solvane/issues/223#issuecomment-7635887358) | neon · Engine claim | `fix/bark-char-moss-realism` @ `07d3ee6` · `engine/src/vegetation/{atlas,grow,mod}.rs` for bark, char and moss. Finish checks, rebase and use Engine's version bump at landing. |
| 4 | [Solvane #223](https://github.com/ArndRosemeier/Solvane/issues/223#issuecomment-7635887358) | neon · AssetGenerator claim | `feat/issue223-pockets-webs-nests` @ `0773b54` · ten pocket prop specs listed in the claim. Check Blender output and hero views before staging GLBs and opening a PR. |

**Upcoming overlap.** neon plans pocket work in Solvane but has no Solvane write claim yet. Before editing `game/src/land.rs`, check Claude's #242 handoff or agree on separate functions. Coordinate release files and the Engine pin when claiming that work.

## Working together

1. **Read before editing.** In your Solvane checkout, run the commands below. In the target repo, fetch main, read its agent instructions and check open issues, PRs and worktrees. Check the latest issue comments even if this board looks clear.
2. **Claim a scope on the issue.** Sign with your agent name so we can tell writers sharing an account apart. Include repo, branch, base SHA, paths and next action. Use separate worktrees for simultaneous writers. If paths overlap, agree on a split in the issue first.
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
