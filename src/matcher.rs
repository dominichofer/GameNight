use crate::models::{Complexity, Friend, Game, GameCopy, Library};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameNightQuery {
    pub attending_ids: HashSet<String>,
    pub extra_guests: u8,
    pub max_playtime_mins: Option<u16>,
    pub complexity: Option<Complexity>,
    pub best_only: bool,
}

impl GameNightQuery {
    pub fn total_players(&self) -> u8 {
        (self.attending_ids.len() as u8).saturating_add(self.extra_guests)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailableCopy {
    pub owner: Friend,
    pub effective_max_players: u8,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchedGame {
    pub game: Game,
    pub available_copies: Vec<AvailableCopy>,
    pub is_best_count: bool,
    pub effective_max_players: u8,
}

pub fn match_games(library: &Library, query: &GameNightQuery) -> Vec<MatchedGame> {
    let total_players = query.total_players();
    if total_players == 0 {
        return Vec::new();
    }

    let mut results = Vec::new();

    for game in &library.games {
        if let Some(max_time) = query.max_playtime_mins {
            if game.playtime_mins > max_time {
                continue;
            }
        }
        if let Some(c) = query.complexity {
            if game.complexity != c {
                continue;
            }
        }

        let available_copies: Vec<AvailableCopy> = game
            .copies
            .iter()
            .filter(|copy| query.attending_ids.contains(&copy.owner))
            .filter_map(|copy| resolve_copy(library, game, copy))
            .filter(|ac| total_players >= game.min_players && total_players <= ac.effective_max_players)
            .collect();

        if available_copies.is_empty() {
            continue;
        }

        let is_best_count = game.best_players.contains(&total_players);
        if query.best_only && !is_best_count {
            continue;
        }

        let effective_max_players = available_copies
            .iter()
            .map(|c| c.effective_max_players)
            .max()
            .unwrap_or(game.max_players);

        results.push(MatchedGame {
            game: game.clone(),
            available_copies,
            is_best_count,
            effective_max_players,
        });
    }

    results.sort_by(|a, b| {
        b.is_best_count
            .cmp(&a.is_best_count)
            .then_with(|| a.game.playtime_mins.cmp(&b.game.playtime_mins))
            .then_with(|| a.game.title.cmp(&b.game.title))
    });

    results
}

fn resolve_copy(library: &Library, game: &Game, copy: &GameCopy) -> Option<AvailableCopy> {
    let owner = library.friend_by_name(&copy.owner)?.clone();
    let effective_max_players = copy.override_max_players.unwrap_or(game.max_players);
    Some(AvailableCopy {
        owner,
        effective_max_players,
        notes: copy.notes.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::load_embedded_library;

    #[test]
    fn embedded_library_is_valid() {
        let lib = load_embedded_library();
        assert!(!lib.friends.is_empty());
        assert!(!lib.games.is_empty());
    }

    #[test]
    fn filters_by_attendance_ownership_and_expansions() {
        let lib = load_embedded_library();

        let mut attending = HashSet::new();
        attending.insert("sam".to_string());
        attending.insert("jamie".to_string());

        let q = GameNightQuery {
            attending_ids: attending,
            extra_guests: 4,
            max_playtime_mins: Some(90),
            complexity: None,
            best_only: false,
        };

        let matches = match_games(&lib, &q);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].game.id, "wingspan");
        assert_eq!(matches[0].available_copies.len(), 1);
        assert_eq!(matches[0].available_copies[0].owner.name, "sam");
    }
}
