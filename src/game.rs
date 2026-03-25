// Copyright 2026 - Olivier FAURE
// SPDX-License-Identifier: MIT

use std::collections::HashMap;

use rand::seq::SliceRandom;

use crate::grid;

const MINE_COUNT: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TileState {
    Hidden,
    Flagged,
    Revealed,
}

#[derive(Debug)]
pub struct Tile {
    pub state: TileState,
    // We count this for all tiles, including mines, to simplify the logic. For mines we can ignore this count.
    pub neighbor_mines: u8,
    pub is_mine: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RevealResult {
    HasMine,
    NoMine,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FlagResult {
    Flagged,
    Unflagged,
    AlreadyRevealed,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QueryResult {
    Hidden,
    Flagged,
    Empty,
    Number(u8),
    Mine,
}

pub struct Game {
    pub tiles: HashMap<char, Tile>,
    pub game_over: bool,
}

impl Game {
    pub fn new() -> Self {
        let keys = grid::all_keys();
        let neighbors = grid::neighbor_map();

        // Place mines randomly
        let mut mine_keys = keys.clone();
        let mut rng = rand::rng();
        mine_keys.shuffle(&mut rng);
        let mines: Vec<char> = mine_keys.into_iter().take(MINE_COUNT).collect();

        // Build tiles
        let mut tiles: HashMap<char, Tile> = HashMap::new();
        for &key in &keys {
            let neighbor_mines = neighbors[&key].iter().filter(|n| mines.contains(n)).count() as u8;
            tiles.insert(
                key,
                Tile {
                    state: TileState::Hidden,
                    neighbor_mines,
                    is_mine: mines.contains(&key),
                },
            );
        }

        Game {
            tiles,
            game_over: false,
        }
    }

    pub fn query(&self, key: char) -> QueryResult {
        let tile = &self.tiles[&key];
        match tile.state {
            TileState::Hidden => QueryResult::Hidden,
            TileState::Flagged => QueryResult::Flagged,
            TileState::Revealed if tile.is_mine => QueryResult::Mine,
            TileState::Revealed if tile.neighbor_mines == 0 => QueryResult::Empty,
            TileState::Revealed => QueryResult::Number(tile.neighbor_mines),
        }
    }

    /// Reveal a tile. Returns the result and does NOT do flood fill (step 5).
    pub fn reveal(&mut self, key: char) -> RevealResult {
        let tile = &self.tiles[&key];
        if tile.state == TileState::Revealed {
            return RevealResult::NoMine;
        }

        self.tiles.get_mut(&key).unwrap().state = TileState::Revealed;

        let tile = &self.tiles[&key];
        if tile.is_mine {
            self.game_over = true;
            RevealResult::HasMine
        } else if tile.neighbor_mines == 0 {
            RevealResult::NoMine
        } else {
            RevealResult::NoMine
        }
    }

    pub fn flag(&mut self, key: char) -> FlagResult {
        let tile = &self.tiles[&key];
        match tile.state {
            TileState::Revealed => FlagResult::AlreadyRevealed,
            TileState::Hidden => {
                self.tiles.get_mut(&key).unwrap().state = TileState::Flagged;
                FlagResult::Flagged
            }
            TileState::Flagged => {
                self.tiles.get_mut(&key).unwrap().state = TileState::Hidden;
                FlagResult::Unflagged
            }
        }
    }

    pub fn is_won(&self) -> bool {
        self.tiles
            .values()
            .all(|tile| tile.state == TileState::Revealed || tile.is_mine)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_game_has_correct_mine_count() {
        let game = Game::new();
        let mine_count = game.tiles.values().filter(|t| t.is_mine).count();
        assert_eq!(mine_count, MINE_COUNT);
    }

    #[test]
    fn test_all_tiles_start_hidden() {
        let game = Game::new();
        assert!(game.tiles.values().all(|t| t.state == TileState::Hidden));
    }

    #[test]
    fn test_query_hidden() {
        let game = Game::new();
        // All tiles start hidden
        for &key in grid::all_keys().iter() {
            assert!(matches!(game.query(key), QueryResult::Hidden));
        }
    }

    #[test]
    fn test_flag_toggle() {
        let mut game = Game::new();
        let key = 'A';
        assert!(matches!(game.flag(key), FlagResult::Flagged));
        assert!(matches!(game.query(key), QueryResult::Flagged));
        assert!(matches!(game.flag(key), FlagResult::Unflagged));
        assert!(matches!(game.query(key), QueryResult::Hidden));
    }

    #[test]
    fn test_reveal_non_mine() {
        let mut game = Game::new();
        // Find a non-mine tile
        let key = game
            .tiles
            .iter()
            .find(|(_, t)| !t.is_mine)
            .map(|(&k, _)| k)
            .unwrap();
        let result = game.reveal(key);
        assert!(!game.game_over);
        assert!(matches!(result, RevealResult::NoMine));
    }

    #[test]
    fn test_reveal_mine_game_over() {
        let mut game = Game::new();
        let mine_key = game
            .tiles
            .iter()
            .find(|(_, t)| t.is_mine)
            .map(|(&k, _)| k)
            .unwrap();
        let result = game.reveal(mine_key);
        assert!(game.game_over);
        assert!(matches!(result, RevealResult::HasMine));
    }

    #[test]
    fn test_win_condition() {
        let mut game = Game::new();
        // Reveal all non-mine tiles
        let non_mines: Vec<char> = game
            .tiles
            .iter()
            .filter(|(_, t)| !t.is_mine)
            .map(|(&k, _)| k)
            .collect();
        for key in non_mines {
            game.reveal(key);
        }
        assert!(game.is_won());
    }
}
