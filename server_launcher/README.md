# The server in a window

`start-server.bat` (one folder up) opens a window for the standalone server (`solvane --server`): its name, its
port, the difficulty, how many monsters roam and how fast everyone levels, then **Start**. It needs Python 3.9 or
newer from python.org and no packages.

- `launcher.pyw`: the window (tkinter). `server.py`: finding the game, the settings, the running server and what its
  console lines mean. `choices.json`: the settings on offer; a Rust test keeps them the same as what the server takes.
- **Which game it runs:** the one beside this folder (player build), else `target/release/solvane.exe` of this
  checkout, built by `start.bat`, else the one Play-Solvane installed. It never builds or updates anything, so it is
  the same version as the game last started from there. Players can only join with the same version.
- **Settings** are kept in `%APPDATA%\Solvane\server-launcher.json`, the world in `%APPDATA%\Solvane\server`.
- **Port:** 8492/UDP. If friends outside your network cannot join, forward it on the router. Windows may ask once
  whether Solvane may use the network: allow it.
- Closing the window saves the world and stops the server; so does the server itself when the window dies
  (`--quit-with-console`).
- Pictures: `banner_*.png` are the website's cover and logo, made by `tools/server_banner.py`.
- Tests: `python3 -B server_launcher/test_server.py` (part of `tools/check.py`).
