//! The window's close button: Save and quit during play, quit at once
//! anywhere else.
//!
//! Engine lets a game take the close button over (`World::set_handle_close`)
//! and keeps that choice through `World::reset`. So a play that went back to
//! the menu left the button taken, with nobody in the menu to answer it, and
//! a play frame that never reaches the game menu (loading, travel) held a
//! click nobody read. Close handling is therefore on only where the game
//! menu, which saves, answers it: off in the menu and off from the start of
//! each play frame until the menu turns it on again.

use engine::prelude::*;

/// What a click on the close button asks for now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseNow {
    Nothing,
    /// Outside play nothing needs saving.
    Quit,
    /// The game menu saves the character, then quits.
    SaveAndQuit,
}

/// A click the game took over, held for the game menu of a play.
#[derive(Debug, Default)]
pub struct CloseButton {
    held: bool,
}

impl CloseButton {
    /// The start of a frame: a click since the last one, which that frame
    /// left to the game.
    pub fn clicked(&mut self, clicked: bool) {
        self.held |= clicked;
    }

    /// Outside play (title, front end, a world being made).
    pub fn outside_play(&mut self) -> CloseNow {
        match std::mem::take(&mut self.held) {
            true => CloseNow::Quit,
            false => CloseNow::Nothing,
        }
    }

    /// The game menu of a play, ready to save.
    pub fn at_menu(&mut self) -> CloseNow {
        match std::mem::take(&mut self.held) {
            true => CloseNow::SaveAndQuit,
            false => CloseNow::Nothing,
        }
    }

    /// The start of a play frame: take a click the last frame left to the
    /// game, and hand the button back to Engine (the next click quits at
    /// once) until the game menu takes it with [`Self::menu`].
    pub fn play_frame_starts(&mut self, world: &mut World) {
        self.clicked(world.take_close_requested());
        world.set_handle_close(false);
    }

    /// The game menu: take the button over (`handle`: false in demos) and
    /// say whether a click asks to Save and quit now.
    pub fn menu(&mut self, world: &mut World, handle: bool) -> bool {
        world.set_handle_close(handle);
        self.at_menu() == CloseNow::SaveAndQuit
    }

    /// A frame outside play: a click left over from a play quits, and the
    /// button goes back to Engine, which closes the window at once.
    pub fn not_playing(&mut self, world: &mut World) {
        self.clicked(world.take_close_requested());
        world.set_handle_close(false);
        if self.outside_play() == CloseNow::Quit {
            world.request_exit();
        }
    }
}

#[test]
fn a_click_waits_for_the_menu_in_play_and_quits_outside_it() {
    let mut b = CloseButton::default();
    // Play: frames that never reach the menu (loading, travel) keep it.
    b.clicked(true);
    b.clicked(false);
    b.clicked(false);
    assert_eq!(b.at_menu(), CloseNow::SaveAndQuit);
    assert_eq!(b.at_menu(), CloseNow::Nothing, "one click, one save");
    // Back in the menu: a click quits there, saving nothing.
    b.clicked(true);
    assert_eq!(b.outside_play(), CloseNow::Quit);
    assert_eq!(b.outside_play(), CloseNow::Nothing);
    assert_eq!(b.at_menu(), CloseNow::Nothing);
}

