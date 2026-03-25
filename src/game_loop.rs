// Copyright 2026 - Olivier FAURE
// SPDX-License-Identifier: MIT

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::game::Game;
use crate::game::{FlagResult, QueryResult, RevealResult};
use crate::grid::is_grid_key;

pub fn game_loop() -> bool {
    let mut game = Game::new();

    // We use \r throughout the function because otherwise, new lines in raw mode will
    // only move the cursor down, not to the beginning of the line.

    println!("");
    println!("New game started. 26 tiles, 5 mines. Good luck!\r");

    loop {
        let ev = event::read().expect("Failed to read event");
        let Event::Key(KeyEvent {
            code,
            modifiers,
            kind: KeyEventKind::Press,
            ..
        }) = ev
        else {
            continue;
        };

        // Ctrl+Q to quit
        if code == KeyCode::Char('q') && modifiers.contains(KeyModifiers::CONTROL) {
            break;
        }
        // Ctrl+C to quit
        if code == KeyCode::Char('c') && modifiers.contains(KeyModifiers::CONTROL) {
            break;
        }

        // Esc to restart
        if code == KeyCode::Char('\x1b') || code == KeyCode::Esc {
            // Return true: start a new game
            return true;
        }

        // Extract the letter key
        let key = match code {
            KeyCode::Char(c) if is_grid_key(c) => c.to_ascii_uppercase(),
            _ => continue,
        };

        let alt_key = modifiers.contains(KeyModifiers::ALT);
        let shift_key = modifiers.contains(KeyModifiers::SHIFT);

        if game.game_over && (alt_key || shift_key) {
            println!("Game over.\r");
            continue;
        }
        if alt_key {
            // Alt+key: flag
            let result = game.flag(key);
            match result {
                FlagResult::Flagged => println!("Flag added\r"),
                FlagResult::Unflagged => println!("Flag removed\r"),
                FlagResult::AlreadyRevealed => (),
            }
            println!("{}\r", format_query(key, &game.query(key)));
        } else if shift_key {
            // Shift+key: reveal
            let result = game.reveal(key);
            if result == RevealResult::HasMine {
                println!("BOOM! {key} was a mine. Game over.\r");
                println!("Press Esc to play again, Ctrl+Q to quit.\r");
            } else {
                println!("{}\r", format_query(key, &game.query(key)));
            }

            if game.is_won() {
                println!("");
                println!("You win! All safe tiles revealed.\r");
                println!("Press Esc to play again, Ctrl+Q to quit.\r");
            }
        } else {
            // Bare press: query
            println!("{}\r", format_query(key, &game.query(key)));
        };
    }

    false
}

fn format_query(key: char, result: &QueryResult) -> String {
    let desc = match result {
        QueryResult::Hidden => "Hidden".to_string(),
        QueryResult::Flagged => "Flag".to_string(),
        QueryResult::Empty => "Empty".to_string(),
        QueryResult::Number(n) => format!("{n} mines nearby"),
        QueryResult::Mine => "Mine".to_string(),
    };
    format!("{key}: {desc}")
}
