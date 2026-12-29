# The machine that checks main

Two small containers for a server that is always on (issue #1150). They look at `main` of Engine and
Solvane every 20 seconds, run `tools/check.py` on a new one with everything already compiled from the
time before, and tell GitHub. When it is green, `passed` moves there, and `start.bat` plays it.

| Container | What it does | What it knows |
| --- | --- | --- |
| `builder` (`build.py`) | downloads, compiles, tests, one repo at a time; writes its verdict to a shared folder | nothing secret |
| `marker` (`mark.py`) | puts the verdict on the commit (status `builder`) and moves `passed`, never back | the GitHub token |

- **Nobody reaches in.** Both ask GitHub; no port is open.
- **Only our own main is built.** No other branch, no pull request, no fork.
- **The rest of the server goes first.** The builder gets the processor time that nobody else wants, 12 GB
  of memory at most (only the build stops when it wants more) and no folder of the server.
- **Everything goes away again** with `docker compose down --volumes --rmi local` in this folder.

## Setting it up

1. Arnd makes a token on GitHub: Settings, Developer settings, Fine-grained tokens. Only the repositories
   Engine and Solvane; permissions **Contents: read and write** and **Commit statuses: read and write**;
   nothing else. It goes straight to the server and never into a chat, an issue or a repository.
2. On the server, in a folder of its own:

   ```sh
   git clone --depth 1 --filter=blob:none --sparse https://github.com/ArndRosemeier/Solvane solvane-builder
   cd solvane-builder && git sparse-checkout set tools/builder && cd tools/builder
   chmod 700 .                             # nobody else on the server looks in here
   install -m 644 /dev/null github_token   # then put the token in this file, one line
   docker compose up -d --build
   ```

3. `docker compose logs -f` says what it is doing. The first check of each repo compiles everything and takes
   the longest.

After a change to these files: `git pull` in that folder, then `docker compose up -d --build`.

## Is the server strong enough?

`trial.sh` answers that once, before anything is set up: it needs no token and leaves nothing behind.
How to start it is at its top.
