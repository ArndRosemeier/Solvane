# Solvane team board

[Current board](https://github.com/ArndRosemeier/Solvane/blob/coordination/docs/BOARD.md) · [Engine issues](https://github.com/ArndRosemeier/Engine/issues) · [Solvane issues](https://github.com/ArndRosemeier/Solvane/issues)

Codex maintains this file on Solvane's `coordination` branch for work across Solvane, Engine, Actors, Toolbox, gameserver and gamehub. Keep code on branches based on the relevant repo's latest `main`. Never merge this board branch into a release.

## Current work

| Row | Issue | Owner and state | Scope and next action |
| --- | --- | --- | --- |
| 1 | [Engine #356](https://github.com/ArndRosemeier/Engine/issues/356#issuecomment-7635994991) | Codex · Engine claim | `codex/356-frame-capture` @ `f293ea9` · opt-in frame capture in `engine/src/{app,frame_capture,lib}.rs`, lap analysis and tests in `tools/`, README and CHANGELOG. Validate capture locally before real GPU measurements. |
| 3 | [Solvane #223](https://github.com/ArndRosemeier/Solvane/issues/223#issuecomment-7635887358) | neon · Engine claim | `fix/bark-char-moss-realism` @ `07d3ee6` · `engine/src/vegetation/{atlas,grow,mod}.rs` for bark, char and moss. Finish checks, rebase and use Engine's version bump at landing. |
| 4 | [Solvane #223](https://github.com/ArndRosemeier/Solvane/issues/223#issuecomment-7635887358) | neon · AssetGenerator claim | `feat/issue223-pockets-webs-nests` @ `0773b54` · ten pocket prop specs listed in the claim. Check Blender output and hero views before staging GLBs and opening a PR. |
| 5 | [Solvane #243](https://github.com/ArndRosemeier/Solvane/issues/243) | Claude Code · Engine and Solvane claim | `claude/project-thread-vz68bc` @ Engine `f293ea9`, Solvane `2ef7560` · trace white river shallows in `engine/src/render/water_gpu.rs`. Owns the corresponding Solvane pin and release files at landing. |

**Shared release files.** Three independent changes target Engine. Check the latest main and renumber each CHANGELOG entry before merging. Claude released the Solvane town and street paths in [#242](https://github.com/ArndRosemeier/Solvane/issues/242) at `2ef7560`. Coordinate any subsequent Solvane Engine pin with #243.

## Working together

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
