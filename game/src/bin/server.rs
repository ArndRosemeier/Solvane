//! `solvane-server`: the standalone Solvane server, a world with no window
//! that players join with Join game. It is the game itself started with
//! `--server` (`main.rs`, `server_mode.rs`); this starts the `solvane`
//! beside it with the same arguments (`solvane-server --help`).

use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let game = match std::env::current_exe() {
        Ok(me) => me.with_file_name(if cfg!(windows) {
            "solvane.exe"
        } else {
            "solvane"
        }),
        Err(e) => {
            eprintln!("solvane-server: cannot find where it is installed: {e}");
            return ExitCode::FAILURE;
        }
    };
    match Command::new(&game)
        .arg("--server")
        .args(std::env::args_os().skip(1))
        .status()
    {
        Ok(s) if s.success() => ExitCode::SUCCESS,
        Ok(s) => ExitCode::from(s.code().map_or(1, |c| c.clamp(1, 255) as u8)),
        Err(e) => {
            eprintln!("solvane-server: cannot start {}: {e}", game.display());
            ExitCode::FAILURE
        }
    }
}
