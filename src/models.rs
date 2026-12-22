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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Playtime {
    pub min: u16,
    pub max: Option<u16>,
}

impl Playtime {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let s = raw.trim();
        if s.is_empty() {
            return Err("Playtime specification cannot be empty".into());
        }
        if let Some((start_s, end_s)) = s.split_once('-') {
            let min = start_s
                .trim()
                .trim_end_matches('\'')
                .parse::<u16>()
                .map_err(|_| format!("Invalid playtime start in '{s}'"))?;
            if min == 0 {
                return Err(format!("Playtime must be >= 1 in '{s}'"));
            }
            let end_trimmed = end_s.trim().trim_end_matches('\'');
            if end_trimmed.ends_with('+') {
                Ok(Self { min, max: None })
            } else {
                let max = end_trimmed
                    .parse::<u16>()
                    .map_err(|_| format!("Invalid playtime end in '{s}'"))?;
                if max < min {
                    return Err(format!("Invalid playtime range '{s}': start > end"));
                }
                Ok(Self {
                    min,
                    max: Some(max),
                })
            }
        } else if let Some(min_s) = s.strip_suffix('+') {
            let min = min_s
                .trim()
                .trim_end_matches('\'')
                .parse::<u16>()
                .map_err(|_| format!("Invalid playtime '{s}'"))?;
            if min == 0 {
                return Err(format!("Playtime must be >= 1 in '{s}'"));
            }
            Ok(Self { min, max: None })
        } else {
            let min = s
                .trim_end_matches('\'')
                .parse::<u16>()
                .map_err(|_| format!("Invalid playtime '{s}'"))?;
            if min == 0 {
                return Err(format!("Playtime must be >= 1 in '{s}'"));
            }
            Ok(Self {
                min,
                max: Some(min),
            })
        }
    }

    pub fn to_spec_string(&self) -> String {
        match self.max {
            None => format!("{}+", self.min),
            Some(max) if max == self.min => format!("{}", self.min),
            Some(max) => format!("{}-{}", self.min, max),
        }
    }

    pub fn label(&self) -> String {
        format!("{} min", self.to_spec_string())
    }

    pub fn fits_within(&self, max_mins: u16) -> bool {
        self.max.is_some_and(|m| m <= max_mins)
    }

    pub fn matches_bucket(&self, bucket_min: u16, bucket_max: Option<u16>) -> bool {
        match bucket_max {
            None => self.max.is_none(),
            Some(b_max) => match self.max {
                None => self.min <= bucket_min,
                Some(g_max) => self.min <= b_max && g_max >= bucket_min,
            },
        }
    }

    pub fn sort_key(&self) -> u16 {
        self.max.unwrap_or(u16::MAX)
    }
}

impl fmt::Display for Playtime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_spec_string())
    }
}

impl Serialize for Playtime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_spec_string())
    }
}

impl<'de> Deserialize<'de> for Playtime {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Playtime::parse(&s).map_err(de::Error::custom)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Game {
    pub title: String,
    pub players: PlayerCount,
    #[serde(default)]
    pub players_best: Vec<u8>,
    pub playtime: Playtime,
    pub complexity: Complexity,
    #[serde(default)]
    pub owners: Vec<String>,
}

impl Game {
    pub fn players_label(&self) -> String {
        self.players.label()
    }

    pub fn playtime_label(&self) -> String {
        self.playtime.label()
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
            if g.playtime.min == 0 || g.playtime.max.is_some_and(|m| m < g.playtime.min) {
                return Err(format!(
                    "Invalid playtime range for '{}': {}",
                    g.title, g.playtime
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
