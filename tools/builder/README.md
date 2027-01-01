# The machine that checks main

Two small containers for a server that is always on (issue #1150). They look at `main` of Engine,
Solvane and Terrania every 20 seconds, run `tools/check.py` on a new one with everything already compiled from the
time before, and tell GitHub. When it is green, `passed` moves there, and `start.bat` plays it.

| Container | What it does | What it knows |
| --- | --- | --- |
| `builder` (`build.py`) | downloads, compiles, tests, one repo at a time; writes its verdict to a shared folder | no key; the code of Terrania, which is private |
| `marker` (`mark.py`) | puts the verdict on the commit (status `builder`; what failed as a comment) and moves `passed`, never back; fetches the private repos for `builder` | the GitHub token |

**Finished games.** When Terrania is green, `builder` runs its `tools/pack.py`, which makes the game for
Windows (`PACKED` in `build.py`), and `marker` puts the zip into the release `windows` of the repo, then
moves `passed`. The newest three stay. Terrania's `start.bat` plays them, so nobody compiles at home.

`python3 tools/merge.py check` waits for that status. A new main gets one within 20 seconds, also while
another is being checked; when none comes, the command says so and checks by itself.

- **Nobody reaches in.** Both ask GitHub; no port is open.
- **Only our own main is built.** No other branch, no pull request, no fork.
- **The rest of the server goes first.** The builder gets the processor time that nobody else wants, 12 GB
  of memory at most (only the build stops when it wants more) and no folder of the server.
- **Everything goes away again** with `docker compose down --volumes --rmi local` in this folder.

## Setting it up

1. On the server, in a folder of its own:

   ```sh
   git clone --depth 1 --filter=blob:none --sparse https://github.com/ArndRosemeier/Solvane solvane-builder
   cd solvane-builder && git sparse-checkout set tools/builder && cd tools/builder
   chmod 700 .                             # nobody else on the server looks in here
   install -m 644 /dev/null github_token   # empty for now
   docker compose up -d --build
   ```

   It starts to compile at once. The first check of each repo compiles everything and takes the longest.
2. Arnd makes a [token on GitHub](https://github.com/settings/personal-access-tokens/new?name=solvane-builder&expires_in=366&contents=write&statuses=write): only the
   repositories Engine, Solvane and Terrania; permissions **Contents: read and write** and **Commit statuses: read
   and write**; nothing else. It goes straight to the server and never into a chat, an issue or a
   repository. In a terminal on the server, in that folder; what one pastes is not shown:

   ```sh
   read -rs T && printf %s "$T" > github_token; unset T
   ```

   `marker` sees it within seconds. A new token goes in the same way; keep the file, only its text changes.
   Leave the file at mode 644: `marker` reads it as another user, and at 600 GitHub hears nothing any
   more (2026-12-29). The folder is 700, so nobody else on the server gets at it.
3. `docker compose logs --tail 20` says what it is doing.

A further repo: add it to the token on GitHub (its text stays the same) and to `REPOS` in both programs,
and to `PRIVATE` there when it is private.

After a change to these files: `git pull` in that folder, then `docker compose up -d --build`.

## Is the server strong enough?

`trial.sh` answers that once, before anything is set up: it needs no token and leaves nothing behind.
How to start it is at its top. Arnd's server (12 processors, 24 GB, 2026-12-29), 8 compilers at once:

| | from nothing | after a small change | most memory |
| --- | --- | --- | --- |
| Engine: compiles, tests | 112 s, 210 s | 19 s, 22 s | 3.9 GB |
| Solvane: compiles, tests | 176 s, 361 s | 20 s, 51 s | 7.0 GB |

The start of the game and Engine's steps for Windows and the web come on top.
Whole checks there: Engine 3 to 5 minutes, Solvane 6 (2026-12-29).
