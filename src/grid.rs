// Copyright 2026 - Olivier FAURE
// SPDX-License-Identifier: MIT

use std::collections::HashMap;

/// The QWERTY letter layout as rows. Each key gets a (col, row) position.
const ROWS: &[&[char]] = &[
    &['Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P'],
    &['A', 'S', 'D', 'F', 'G', 'H', 'J', 'K', 'L'],
    &['Z', 'X', 'C', 'V', 'B', 'N', 'M'],
];

/// All 30 letter keys in the grid.
pub fn all_keys() -> Vec<char> {
    ROWS.iter().flat_map(|row| row.iter().copied()).collect()
}

/// Build a map from each key to its (col, row) position.
fn positions() -> HashMap<char, (i32, i32)> {
    let mut map = HashMap::new();
    for (row_idx, row) in ROWS.iter().enumerate() {
        for (col_idx, &key) in row.iter().enumerate() {
            map.insert(key, (col_idx as i32, row_idx as i32));
        }
    }
    map
}

/// Build a neighbor map for all keys. Two keys are neighbors if their
/// positions differ by at most 1 in each axis (8-directional adjacency).
pub fn neighbor_map() -> HashMap<char, Vec<char>> {
    let pos = positions();
    let mut neighbors: HashMap<char, Vec<char>> = HashMap::new();
    let keys = all_keys();
    for &key in &keys {
        let (kx, ky) = pos[&key];
        let mut adj = Vec::new();
        for &other in &keys {
            if other == key {
                continue;
            }
            let (ox, oy) = pos[&other];
            if (kx - ox).abs() <= 1 && (ky - oy).abs() <= 1 {
                adj.push(other);
            }
        }
        neighbors.insert(key, adj);
    }
    neighbors
}

/// Returns true if the given character is a valid grid key.
pub fn is_grid_key(c: char) -> bool {
    c.is_ascii_alphabetic() && ROWS.iter().any(|row| row.contains(&c.to_ascii_uppercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_keys_count() {
        assert_eq!(all_keys().len(), 26);
    }

    #[test]
    fn test_w_neighbors() {
        let nm = neighbor_map();
        let mut w_neighbors = nm[&'W'].clone();
        w_neighbors.sort();
        let mut expected = vec!['Q', 'E', 'A', 'S', 'D'];
        expected.sort();
        assert_eq!(w_neighbors, expected);
    }

    #[test]
    fn test_s_neighbors() {
        let nm = neighbor_map();
        let mut s_neighbors = nm[&'S'].clone();
        s_neighbors.sort();
        // S is at (1,1). Neighbors: (0,0)=Q, (1,0)=W, (2,0)=E, (0,1)=A, (2,1)=D, (0,2)=Z, (1,2)=X, (2,2)=C
        let mut expected = vec!['Q', 'W', 'E', 'A', 'D', 'Z', 'X', 'C'];
        expected.sort();
        assert_eq!(s_neighbors, expected);
    }

    #[test]
    fn test_corner_q_neighbors() {
        let nm = neighbor_map();
        let mut q_neighbors = nm[&'Q'].clone();
        q_neighbors.sort();
        let mut expected = vec!['W', 'A', 'S'];
        expected.sort();
        assert_eq!(q_neighbors, expected);
    }

    #[test]
    fn test_is_grid_key() {
        assert!(is_grid_key('a'));
        assert!(is_grid_key('Z'));
        assert!(!is_grid_key('1'));
        assert!(!is_grid_key(' '));
    }
}
