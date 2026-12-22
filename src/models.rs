use serde::de;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::{BTreeSet, HashSet};
use std::fmt;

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

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerCount {
    pub counts: Vec<u8>,
    pub open_from: Option<u8>,
}

impl PlayerCount {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let mut counts = BTreeSet::new();
        let mut open_from: Option<u8> = None;

        for token in raw.split(',') {
            let part = token.trim();
            if part.is_empty() {
                continue;
            }
            if let Some((start_s, end_s)) = part.split_once('-') {
                let start = start_s
                    .trim()
                    .parse::<u8>()
                    .map_err(|_| format!("Invalid player count start in '{part}'"))?;
                if start == 0 {
                    return Err(format!("Player count must be >= 1 in '{part}'"));
                }
                let end_trimmed = end_s.trim();
                if let Some(open_s) = end_trimmed.strip_suffix('+') {
                    let open_start = open_s
                        .trim()
                        .parse::<u8>()
                        .map_err(|_| format!("Invalid player count end in '{part}'"))?;
                    if open_start < start {
                        return Err(format!("Invalid player range '{part}': start > end"));
                    }
                    for n in start..open_start {
                        counts.insert(n);
                    }
                    open_from = Some(match open_from {
                        Some(prev) => prev.min(open_start),
                        None => open_start,
                    });
                } else {
                    let end = end_trimmed
                        .parse::<u8>()
                        .map_err(|_| format!("Invalid player count end in '{part}'"))?;
                    if end < start {
                        return Err(format!("Invalid player range '{part}': start > end"));
                    }
                    for n in start..=end {
                        counts.insert(n);
                    }
                }
            } else if let Some(open_s) = part.strip_suffix('+') {
                let start = open_s
                    .trim()
                    .parse::<u8>()
                    .map_err(|_| format!("Invalid player count '{part}'"))?;
                if start == 0 {
                    return Err(format!("Player count must be >= 1 in '{part}'"));
                }
                open_from = Some(match open_from {
                    Some(prev) => prev.min(start),
                    None => start,
                });
            } else {
                let n = part
                    .parse::<u8>()
                    .map_err(|_| format!("Invalid player count '{part}'"))?;
                if n == 0 {
                    return Err(format!("Player count must be >= 1 in '{part}'"));
                }
                counts.insert(n);
            }
        }

        if let Some(m) = open_from {
            counts.retain(|&n| n < m);
        }

        if counts.is_empty() && open_from.is_none() {
            return Err(format!("Player count specification cannot be empty: '{raw}'"));
        }

        Ok(Self {
            counts: counts.into_iter().collect(),
            open_from,
        })
    }

    pub fn supports(&self, n: u8) -> bool {
        self.counts.contains(&n) || self.open_from.is_some_and(|m| n >= m)
    }

    pub fn is_empty(&self) -> bool {
        self.counts.is_empty() && self.open_from.is_none()
    }

    pub fn to_spec_string(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        let mut i = 0;
        while i < self.counts.len() {
            let start = self.counts[i];
            let mut end = start;
            while i + 1 < self.counts.len() && self.counts[i + 1] == end + 1 {
                i += 1;
                end = self.counts[i];
            }
            if let Some(open) = self.open_from {
                if end + 1 == open {
                    parts.push(format!("{start}+"));
                    return parts.join(", ");
                }
            }
            if start == end {
                parts.push(format!("{start}"));
            } else {
                parts.push(format!("{start}-{end}"));
            }
            i += 1;
        }
        if let Some(open) = self.open_from {
            parts.push(format!("{open}+"));
        }
        parts.join(", ")
    }

    pub fn label(&self) -> String {
        let spec = self.to_spec_string();
        if spec == "1" {
            "1 player".to_string()
        } else {
            format!("{spec} players")
        }
    }
}

impl fmt::Display for PlayerCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_spec_string())
    }
}

impl Serialize for PlayerCount {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_spec_string())
    }
}

impl<'de> Deserialize<'de> for PlayerCount {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        PlayerCount::parse(&s).map_err(de::Error::custom)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Game {
    pub title: String,
    pub players: PlayerCount,
    #[serde(default)]
    pub players_best: Vec<u8>,
    pub playtime: [u16; 2],
    pub complexity: Complexity,
    #[serde(default)]
    pub owners: Vec<String>,
}

impl Game {
    pub fn players_label(&self) -> String {
        self.players.label()
    }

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
            if g.players.is_empty() {
                return Err(format!("Invalid player count for '{}'", g.title));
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
