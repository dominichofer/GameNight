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
    pub title: String,
    pub players: [u8; 2],
    #[serde(default)]
    pub players_best: Vec<u8>,
    pub playtime: [u16; 2],
    pub complexity: Complexity,
    #[serde(default)]
    pub owners: Vec<String>,
}

impl Game {
    pub fn playtime_label(&self) -> String {
        if self.playtime[0] == self.playtime[1] {
            format!("{} min", self.playtime[0])
        } else {
            format!("{}-{} min", self.playtime[0], self.playtime[1])
        }
    }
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

        let mut game_titles = HashSet::new();
        for g in &self.games {
            if g.title.trim().is_empty() {
                return Err("Game title must not be empty".into());
            }
            if !game_titles.insert(g.title.as_str()) {
                return Err(format!("Duplicate game title: {}", g.title));
            }
            if g.players[0] == 0 || g.players[0] > g.players[1] {
                return Err(format!(
                    "Invalid player range for '{}': {}-{}",
                    g.title, g.players[0], g.players[1]
                ));
            }
            if g.playtime[0] == 0 || g.playtime[0] > g.playtime[1] {
                return Err(format!(
                    "Invalid playtime range for '{}': {}-{}",
                    g.title, g.playtime[0], g.playtime[1]
                ));
            }
            if g.owners.is_empty() {
                return Err(format!("Game '{}' must have at least one owner", g.title));
            }
            for owner in &g.owners {
                if !friend_names.contains(owner.as_str()) {
                    return Err(format!(
                        "Game '{}' references unknown owner '{}'",
                        g.title, owner
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn friend_by_name(&self, name: &str) -> Option<&Friend> {
        self.friends.iter().find(|f| f.name == name)
    }
}
