use crate::models::{Complexity, Friend, Game, Library};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameNightQuery {
    pub attending_ids: HashSet<String>,
    pub extra_guests: u8,
    pub max_playtime_mins: Option<u16>,
    pub complexities: HashSet<Complexity>,
    pub player_counts: Option<HashSet<u8>>,
    pub best_only: bool,
}

impl GameNightQuery {
    pub fn total_players(&self) -> u8 {
        (self.attending_ids.len() as u8).saturating_add(self.extra_guests)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchedGame {
    pub game: Game,
    pub available_owners: Vec<Friend>,
    pub is_best_count: bool,
}

pub fn match_games(library: &Library, query: &GameNightQuery) -> Vec<MatchedGame> {
    let total_players = query.total_players();
    if total_players == 0 {
        return Vec::new();
    }

    let mut results = Vec::new();

    for game in &library.games {
        match &query.player_counts {
            Some(counts) => {
                if !counts.iter().any(|&c| game.players.supports(c)) {
                    continue;
                }
            }
            None => {
                if !game.players.supports(total_players) {
                    continue;
                }
            }
        }
        if let Some(max_time) = query.max_playtime_mins {
            if !game.playtime.fits_within(max_time) {
                continue;
            }
        }
        if !query.complexities.contains(&game.complexity) {
            continue;
        }

        let available_owners: Vec<Friend> = game
            .owners
            .iter()
            .filter(|owner| query.attending_ids.contains(*owner))
            .filter_map(|owner| library.friend_by_name(owner).cloned())
            .collect();

        if available_owners.is_empty() {
            continue;
        }

        let is_best_count = game.players_best.contains(&total_players);
        if query.best_only && !is_best_count {
            continue;
        }

        results.push(MatchedGame {
            game: game.clone(),
            available_owners,
            is_best_count,
        });
    }

    results.sort_by(|a, b| {
        b.is_best_count
            .cmp(&a.is_best_count)
            .then_with(|| a.game.playtime.sort_key().cmp(&b.game.playtime.sort_key()))
            .then_with(|| a.game.title.cmp(&b.game.title))
    });

    results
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
    fn filters_by_attendance_ownership_and_player_count() {
        let lib = load_embedded_library();

        let mut attending = HashSet::new();
        attending.insert("Regina".to_string());
        attending.insert("Jenny".to_string());

        let q = GameNightQuery {
            attending_ids: attending,
            extra_guests: 3,
            max_playtime_mins: Some(90),
            complexities: [Complexity::Light, Complexity::Medium, Complexity::Heavy]
                .into_iter()
                .collect(),
            player_counts: None,
            best_only: false,
        };

        let matches = match_games(&lib, &q);
        assert_eq!(matches.len(), 2);
        // SCOUT is best at 5 players, so it comes first
        assert_eq!(matches[0].game.title, "SCOUT");
        assert!(matches[0].is_best_count);
        assert_eq!(matches[0].available_owners.len(), 1);
        assert_eq!(matches[0].available_owners[0].name, "Jenny");

        assert_eq!(matches[1].game.title, "Wingspan");
        assert!(!matches[1].is_best_count);
        assert_eq!(matches[1].available_owners.len(), 1);
        assert_eq!(matches[1].available_owners[0].name, "Regina");
    }
}
