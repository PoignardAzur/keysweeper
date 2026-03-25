// Copyright 2026 - Olivier FAURE
// SPDX-License-Identifier: MIT

mod game;
mod game_loop;
mod grid;

use crossterm::terminal;

fn main() {
    println!("=== KEYSWEEPER ===");
    println!("Press a letter key to query it. Shift+key to reveal. Alt+key to flag.");
    println!("Press Esc to restart, Ctrl+Q to quit.");

    terminal::enable_raw_mode().expect("Failed to enable raw mode");

    let mut start_new_game = true;
    while start_new_game {
        start_new_game = game_loop::game_loop();
    }

    terminal::disable_raw_mode().expect("Failed to disable raw mode");
}
