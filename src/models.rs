use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Library {
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub friends: Vec<Friend>,
    #[serde(default)]
    pub games: Vec<Game>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_group_name")]
    pub group_name: String,
    #[serde(default)]
    pub repo: String,
}

fn default_group_name() -> String {
    "Board Game Group".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Friend {
    pub name: String,
    #[serde(default)]
    pub github: String,
    #[serde(default = "default_color")]
    pub color: String,
}

fn default_color() -> String {
    "#6366f1".to_string()
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Complexity {
    Light,
    Medium,
    Heavy,
}

impl Complexity {
    pub fn label(&self) -> &'static str {
        match self {
            Complexity::Light => "Light",
            Complexity::Medium => "Medium",
            Complexity::Heavy => "Heavy",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Game {
    pub id: String,
    pub title: String,
    pub min_players: u8,
    pub max_players: u8,
    #[serde(default)]
    pub best_players: Vec<u8>,
    pub playtime_mins: u16,
    pub complexity: Complexity,
    #[serde(default)]
    pub copies: Vec<GameCopy>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GameCopy {
    pub owner: String,
    #[serde(default)]
    pub override_max_players: Option<u8>,
    #[serde(default)]
    pub notes: String,
}

impl Library {
    pub fn from_toml(raw: &str) -> Result<Self, String> {
        let lib: Library = toml::from_str(raw).map_err(|e| format!("TOML parse error: {e}"))?;
        lib.validate()?;
        Ok(lib)
    }

    pub fn validate(&self) -> Result<(), String> {
        let mut friend_names = HashSet::new();
        for f in &self.friends {
            if f.name.trim().is_empty() {
                return Err("Friend name cannot be empty".into());
            }
            if !friend_names.insert(f.name.as_str()) {
                return Err(format!("Duplicate friend name: {}", f.name));
            }
        }

        let mut game_ids = HashSet::new();
        for g in &self.games {
            if g.id.trim().is_empty() || g.title.trim().is_empty() {
                return Err(format!("Game id and title must not be empty ({})", g.id));
            }
            if !game_ids.insert(g.id.as_str()) {
                return Err(format!("Duplicate game id: {}", g.id));
            }
            if g.min_players == 0 || g.min_players > g.max_players {
                return Err(format!(
                    "Invalid player range for '{}': {}-{}",
                    g.title, g.min_players, g.max_players
                ));
            }
            if g.copies.is_empty() {
                return Err(format!("Game '{}' must have at least one copy", g.title));
            }
            for copy in &g.copies {
                if !friend_names.contains(copy.owner.as_str()) {
                    return Err(format!(
                        "Game '{}' references unknown owner '{}'",
                        g.title, copy.owner
                    ));
                }
                if let Some(max_ov) = copy.override_max_players {
                    if max_ov < g.min_players {
                        return Err(format!(
                            "Copy of '{}' owned by '{}' has override_max_players < min_players",
                            g.title, copy.owner
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    pub fn friend_by_name(&self, name: &str) -> Option<&Friend> {
        self.friends.iter().find(|f| f.name == name)
    }
}

pub fn slugify(input: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in input.chars().flat_map(|c| c.to_lowercase()) {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}
