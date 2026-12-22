#!/usr/bin/env bash
set -euo pipefail

mkdir -p gamenight/.github/ISSUE_TEMPLATE
mkdir -p gamenight/.github/workflows
mkdir -p gamenight/data
mkdir -p gamenight/src/bin

cat << 'EOF' > gamenight/.gitignore
/target
/dist
apply_err.log
EOF

cat << 'EOF' > gamenight/Cargo.toml
[package]
name = "gamenight"
version = "0.1.0"
edition = "2021"
default-run = "gamenight"

[[bin]]
name = "gamenight"
path = "src/main.rs"

[[bin]]
name = "apply-issue"
path = "src/bin/apply_issue.rs"

[dependencies]
leptos = { version = "0.8", features = ["csr"] }
serde = { version = "1", features = ["derive"] }
toml = "0.8"
console_error_panic_hook = "0.1"
wasm-bindgen = "0.2"
web-sys = { version = "0.3", features = [
    "Window",
    "Location",
    "Navigator",
    "Clipboard",
    "History",
] }
EOF

cat << 'EOF' > gamenight/Trunk.toml
[build]
target = "index.html"
dist = "dist"

[watch]
watch = ["src", "data", "index.html", "styles.css"]
EOF

cat << 'EOF' > gamenight/index.html
<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>GameNight — Board Game Matcher</title>
    <link data-trunk rel="rust" data-bin="gamenight" />
    <link data-trunk rel="css" href="styles.css" />
  </head>
  <body></body>
</html>
EOF

cat << 'EOF' > gamenight/styles.css
:root {
  --bg: #0f172a;
  --surface: #1e293b;
  --surface-2: #273549;
  --border: #334155;
  --text: #f8fafc;
  --muted: #94a3b8;
  --accent: #6366f1;
  --accent-hover: #4f46e5;
  --best: #f59e0b;
}

* { box-sizing: border-box; }

body {
  margin: 0;
  font-family: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
  background: var(--bg);
  color: var(--text);
  line-height: 1.5;
}

.container {
  max-width: 960px;
  margin: 0 auto;
  padding: 1.5rem 1rem 4rem;
}

.topbar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 1rem;
  margin-bottom: 1.5rem;
}

.eyebrow {
  font-size: 0.75rem;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--muted);
}

h1 { margin: 0; font-size: 1.85rem; }
h2 { margin: 0 0 0.75rem; font-size: 1.1rem; }

.topbar-actions { display: flex; gap: 0.5rem; }

.btn {
  border: none;
  border-radius: 10px;
  padding: 0.6rem 1rem;
  font-weight: 600;
  cursor: pointer;
  text-decoration: none;
  font-size: 0.9rem;
  display: inline-flex;
  align-items: center;
}

.btn-primary { background: var(--accent); color: white; }
.btn-primary:hover { background: var(--accent-hover); }
.btn-secondary { background: var(--surface); color: var(--text); border: 1px solid var(--border); }

.tabs {
  display: flex;
  gap: 0.5rem;
  margin-bottom: 1.25rem;
}

.tab {
  background: transparent;
  color: var(--muted);
  border: 1px solid transparent;
  padding: 0.5rem 1rem;
  border-radius: 10px;
  font-weight: 600;
  cursor: pointer;
}

.tab.active {
  background: var(--surface);
  color: var(--text);
  border-color: var(--border);
}

.panel {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 14px;
  padding: 1.15rem;
  margin-bottom: 1rem;
}

.panel-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 0.75rem;
}

.panel-header h2 { margin: 0; }

.player-badge {
  background: var(--surface-2);
  padding: 0.25rem 0.75rem;
  border-radius: 999px;
  font-size: 0.85rem;
  font-weight: 600;
}

.friend-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  align-items: center;
}

.chip, .owner-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.45rem;
  border-radius: 999px;
  font-size: 0.9rem;
  font-weight: 600;
}

.chip {
  padding: 0.45rem 0.9rem;
  background: var(--surface-2);
  color: var(--text);
  border: 2px solid transparent;
  cursor: pointer;
}

.chip.selected {
  border-color: var(--chip-color, var(--accent));
  background: color-mix(in srgb, var(--chip-color, var(--accent)) 22%, var(--surface));
}

.dot {
  width: 9px;
  height: 9px;
  border-radius: 50%;
  background: var(--chip-color, var(--accent));
}

.guest-stepper {
  display: inline-flex;
  align-items: center;
  gap: 0.45rem;
  background: var(--surface-2);
  padding: 0.3rem 0.65rem;
  border-radius: 999px;
  font-size: 0.85rem;
}

.step-btn {
  width: 24px;
  height: 24px;
  border-radius: 50%;
  border: 1px solid var(--border);
  background: var(--surface);
  color: var(--text);
  cursor: pointer;
}

.quick-links {
  display: flex;
  gap: 1rem;
  margin-top: 0.75rem;
}

.link-btn {
  background: none;
  border: none;
  color: var(--muted);
  cursor: pointer;
  padding: 0;
  font-size: 0.82rem;
  text-decoration: underline;
}

.constraints-grid {
  display: grid;
  gap: 1rem;
}

.control-group label {
  display: block;
  font-size: 0.82rem;
  color: var(--muted);
  margin-bottom: 0.4rem;
}

.pill-row {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
}

.pill {
  background: var(--surface-2);
  color: var(--muted);
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 0.35rem 0.75rem;
  font-size: 0.85rem;
  font-weight: 600;
  cursor: pointer;
}

.pill.active {
  background: var(--accent);
  color: white;
  border-color: var(--accent);
}

.toggle {
  display: inline-flex !important;
  align-items: center;
  gap: 0.5rem;
  color: var(--text) !important;
  font-size: 0.9rem !important;
  cursor: pointer;
}

.card-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(270px, 1fr));
  gap: 0.9rem;
}

.game-card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 14px;
  padding: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.55rem;
}

.game-card.best-match {
  border-color: color-mix(in srgb, var(--best) 60%, var(--border));
}

.card-top {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 0.5rem;
}

.card-top h3 { margin: 0; font-size: 1.05rem; }

.complexity-badge {
  font-size: 0.75rem;
  padding: 0.15rem 0.5rem;
  border-radius: 6px;
  background: var(--surface-2);
  color: var(--muted);
}

.meta-row {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
  font-size: 0.85rem;
  color: var(--muted);
}

.best-banner {
  font-size: 0.78rem;
  color: var(--best);
  font-weight: 600;
}

.owners-list {
  display: flex;
  flex-direction: column;
  gap: 0.35rem;
  margin-top: auto;
  padding-top: 0.4rem;
  border-top: 1px solid var(--border);
}

.owner-row { font-size: 0.82rem; }
.owner-pill {
  padding: 0.15rem 0.55rem;
  background: var(--surface-2);
  font-size: 0.78rem;
}
.owner-note { color: var(--muted); }

.library-controls {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.search-input {
  width: 100%;
  padding: 0.6rem 0.85rem;
  border-radius: 10px;
  border: 1px solid var(--border);
  background: var(--bg);
  color: var(--text);
  font-size: 0.95rem;
}

.empty-state {
  text-align: center;
  padding: 2.5rem 1rem;
  color: var(--muted);
  background: var(--surface);
  border-radius: 14px;
  border: 1px dashed var(--border);
}

.toast {
  background: #065f46;
  color: #ecfdf5;
  padding: 0.65rem 1rem;
  border-radius: 10px;
  margin-bottom: 1rem;
  cursor: pointer;
  font-weight: 600;
}

.modal-backdrop {
  position: fixed;
  inset: 0;
  background: rgba(2, 6, 23, 0.75);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1rem;
  z-index: 50;
}

.modal {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 16px;
  padding: 1.25rem;
  width: 100%;
  max-width: 560px;
}

.modal-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 1rem;
}

.close-btn {
  background: none;
  border: none;
  color: var(--muted);
  font-size: 1.2rem;
  cursor: pointer;
}

.form-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 0.75rem;
}

.form-grid label {
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
  font-size: 0.82rem;
  color: var(--muted);
}

.form-grid input, .form-grid select {
  padding: 0.5rem 0.65rem;
  border-radius: 8px;
  border: 1px solid var(--border);
  background: var(--bg);
  color: var(--text);
  font-size: 0.9rem;
}

.full-width { grid-column: 1 / -1; }

.modal-actions {
  margin-top: 1.15rem;
  display: flex;
  justify-content: flex-end;
}

.hint { color: var(--muted); font-size: 0.85rem; margin: 0; }
EOF

cat << 'EOF' > gamenight/data/library.toml
[settings]
group_name = "Dice & Chill"
repo = "dominichofer/BoardGames"

[[friends]]
id = "alex"
name = "Alex"
github = ""
color = "#6366f1"

[[friends]]
id = "sam"
name = "Sam"
github = ""
color = "#ec4899"

[[friends]]
id = "jamie"
name = "Jamie"
github = ""
color = "#10b981"

[[friends]]
id = "taylor"
name = "Taylor"
github = ""
color = "#f59e0b"

[[games]]
id = "cascadia"
title = "Cascadia"
min_players = 1
max_players = 4
best_players = [2, 3]
playtime_mins = 45
complexity = "light"

[[games.copies]]
owner = "alex"
notes = ""

[[games]]
id = "wingspan"
title = "Wingspan"
min_players = 1
max_players = 5
best_players = [3, 4]
playtime_mins = 70
complexity = "medium"

[[games.copies]]
owner = "sam"
override_max_players = 6
notes = "Includes Oceania & Asia expansions"

[[games.copies]]
owner = "jamie"
notes = "Base game"

[[games]]
id = "scout"
title = "SCOUT"
min_players = 2
max_players = 5
best_players = [4, 5]
playtime_mins = 20
complexity = "light"

[[games.copies]]
owner = "taylor"
notes = ""

[[games]]
id = "brass-birmingham"
title = "Brass: Birmingham"
min_players = 2
max_players = 4
best_players = [3, 4]
playtime_mins = 120
complexity = "heavy"

[[games.copies]]
owner = "alex"
notes = "Deluxe edition"
EOF

cat << 'EOF' > gamenight/src/lib.rs
pub mod matcher;
pub mod models;

pub const RAW_LIBRARY_TOML: &str = include_str!("../data/library.toml");

pub fn load_embedded_library() -> models::Library {
    models::Library::from_toml(RAW_LIBRARY_TOML).expect("embedded data/library.toml must be valid")
}
EOF

cat << 'EOF' > gamenight/src/models.rs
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
    pub id: String,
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
        let mut friend_ids = HashSet::new();
        for f in &self.friends {
            if f.id.trim().is_empty() {
                return Err("Friend id cannot be empty".into());
            }
            if !friend_ids.insert(f.id.as_str()) {
                return Err(format!("Duplicate friend id: {}", f.id));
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
                if !friend_ids.contains(copy.owner.as_str()) {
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

    pub fn friend_by_id(&self, id: &str) -> Option<&Friend> {
        self.friends.iter().find(|f| f.id == id)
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
EOF

cat << 'EOF' > gamenight/src/matcher.rs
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
    let owner = library.friend_by_id(&copy.owner)?.clone();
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
        assert_eq!(matches[0].available_copies[0].owner.id, "sam");
    }
}
EOF

cat << 'EOF' > gamenight/src/main.rs
mod app;

use app::App;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
EOF

cat << 'EOF' > gamenight/src/app.rs
use gamenight::load_embedded_library;
use gamenight::matcher::{match_games, GameNightQuery, MatchedGame};
use gamenight::models::{slugify, Complexity, Friend, Game, Library};
use leptos::prelude::*;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Matcher,
    Library,
}

#[component]
pub fn App() -> impl IntoView {
    let library = StoredValue::new(load_embedded_library());
    let lib_snapshot = library.get_value();

    let initial_url = parse_initial_url(&lib_snapshot);

    let active_tab = RwSignal::new(Tab::Matcher);
    let attending = RwSignal::new(initial_url.attending);
    let extra_guests = RwSignal::new(initial_url.guests);
    let max_time: RwSignal<Option<u16>> = RwSignal::new(initial_url.time);
    let complexity_filter: RwSignal<Option<Complexity>> = RwSignal::new(None);
    let best_only = RwSignal::new(false);

    let library_search = RwSignal::new(String::new());
    let library_owner_filter: RwSignal<Option<String>> = RwSignal::new(None);

    let show_add_modal = RwSignal::new(false);
    let toast_msg: RwSignal<Option<String>> = RwSignal::new(None);

    let total_players = Memo::new(move |_| {
        (attending.get().len() as u8).saturating_add(extra_guests.get())
    });

    let matched_games = Memo::new(move |_| {
        let q = GameNightQuery {
            attending_ids: attending.get(),
            extra_guests: extra_guests.get(),
            max_playtime_mins: max_time.get(),
            complexity: complexity_filter.get(),
            best_only: best_only.get(),
        };
        library.with_value(|lib| match_games(lib, &q))
    });

    let filtered_library_games = Memo::new(move |_| {
        let term = library_search.get().trim().to_lowercase();
        let owner = library_owner_filter.get();
        library.with_value(|lib| {
            let mut games: Vec<Game> = lib
                .games
                .iter()
                .filter(|g| {
                    let matches_term =
                        term.is_empty() || g.title.to_lowercase().contains(&term);
                    let matches_owner = match &owner {
                        None => true,
                        Some(oid) => g.copies.iter().any(|c| &c.owner == oid),
                    };
                    matches_term && matches_owner
                })
                .cloned()
                .collect();
            games.sort_by(|a, b| a.title.cmp(&b.title));
            games
        })
    });

    let copy_share_link = move |_| {
        let who: Vec<String> = attending.get().into_iter().collect();
        let guests = extra_guests.get();
        let time = max_time.get();
        let share_url = build_share_url(&who, guests, time);

        if let Some(win) = web_sys::window() {
            let _ = win
                .history()
                .and_then(|h| h.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&share_url)));
            let clipboard = win.navigator().clipboard();
            let _ = clipboard.write_text(&share_url);
            toast_msg.set(Some("Invite link copied to clipboard!".into()));
        }
    };

    view! {
        <div class="container">
            <header class="topbar">
                <div>
                    <span class="eyebrow">{lib_snapshot.settings.group_name.clone()}</span>
                    <h1>"GameNight"</h1>
                </div>
                <div class="topbar-actions">
                    <button class="btn btn-secondary" on:click=copy_share_link>
                        "Share Setup"
                    </button>
                    <button class="btn btn-primary" on:click=move |_| show_add_modal.set(true)>
                        "+ Add Game"
                    </button>
                </div>
            </header>

            <Show when=move || toast_msg.get().is_some()>
                <div class="toast" on:click=move |_| toast_msg.set(None)>
                    {move || toast_msg.get().unwrap_or_default()}
                </div>
            </Show>

            <nav class="tabs">
                <button
                    class=move || if active_tab.get() == Tab::Matcher { "tab active" } else { "tab" }
                    on:click=move |_| active_tab.set(Tab::Matcher)
                >
                    "Plan Game Night"
                </button>
                <button
                    class=move || if active_tab.get() == Tab::Library { "tab active" } else { "tab" }
                    on:click=move |_| active_tab.set(Tab::Library)
                >
                    {format!("Full Library ({})", lib_snapshot.games.len())}
                </button>
            </nav>

            <Show when=move || active_tab.get() == Tab::Matcher>
                <section class="panel">
                    <div class="panel-header">
                        <h2>"1. Who is joining?"</h2>
                        <div class="player-badge">
                            {move || format!("{} players total", total_players.get())}
                        </div>
                    </div>

                    <div class="friend-chips">
                        {lib_snapshot.friends.iter().map(|friend| {
                            let fid = friend.id.clone();
                            let fid_click = fid.clone();
                            let name = friend.name.clone();
                            let color = friend.color.clone();
                            let is_selected = move || attending.get().contains(&fid);

                            view! {
                                <button
                                    class=move || if is_selected() { "chip selected" } else { "chip" }
                                    style=format!("--chip-color: {};", color)
                                    on:click=move |_| {
                                        attending.update(|set| {
                                            if !set.remove(&fid_click) {
                                                set.insert(fid_click.clone());
                                            }
                                        });
                                    }
                                >
                                    <span class="dot"></span>
                                    {name}
                                </button>
                            }
                        }).collect_view()}

                        <div class="guest-stepper">
                            <span>"+ Guests:"</span>
                            <button
                                class="step-btn"
                                on:click=move |_| extra_guests.update(|g| *g = g.saturating_sub(1))
                            >"-"</button>
                            <strong>{move || extra_guests.get()}</strong>
                            <button
                                class="step-btn"
                                on:click=move |_| extra_guests.update(|g| *g = g.saturating_add(1))
                            >"+"</button>
                        </div>
                    </div>

                    <div class="quick-links">
                        <button
                            class="link-btn"
                            on:click=move |_| {
                                let all: HashSet<String> = library.with_value(|l| {
                                    l.friends.iter().map(|f| f.id.clone()).collect()
                                });
                                attending.set(all);
                            }
                        >"Select all"</button>
                        <button
                            class="link-btn"
                            on:click=move |_| {
                                attending.set(HashSet::new());
                                extra_guests.set(0);
                            }
                        >"Clear"</button>
                    </div>
                </section>

                <section class="panel">
                    <h2>"2. Constraints"</h2>
                    <div class="constraints-grid">
                        <div class="control-group">
                            <label>"Max Playtime"</label>
                            <div class="pill-row">
                                {[(Some(30), "30m"), (Some(60), "60m"), (Some(90), "90m"), (Some(120), "2h"), (Some(180), "3h"), (None, "Any")].into_iter().map(|(val, label)| {
                                    view! {
                                        <button
                                            class=move || if max_time.get() == val { "pill active" } else { "pill" }
                                            on:click=move |_| max_time.set(val)
                                        >{label}</button>
                                    }
                                }).collect_view()}
                            </div>
                        </div>

                        <div class="control-group">
                            <label>"Complexity"</label>
                            <div class="pill-row">
                                {[(None, "Any"), (Some(Complexity::Light), "Light"), (Some(Complexity::Medium), "Medium"), (Some(Complexity::Heavy), "Heavy")].into_iter().map(|(val, label)| {
                                    view! {
                                        <button
                                            class=move || if complexity_filter.get() == val { "pill active" } else { "pill" }
                                            on:click=move |_| complexity_filter.set(val)
                                        >{label}</button>
                                    }
                                }).collect_view()}
                            </div>
                        </div>

                        <div class="control-group checkbox-group">
                            <label class="toggle">
                                <input
                                    type="checkbox"
                                    prop:checked=move || best_only.get()
                                    on:change=move |ev| best_only.set(event_target_checked(&ev))
                                />
                                <span>"Only show games \"Best\" at this exact player count"</span>
                            </label>
                        </div>
                    </div>
                </section>

                <section class="results-section">
                    <div class="results-header">
                        <h2>
                            {move || format!("Eligible Games ({})", matched_games.get().len())}
                        </h2>
                    </div>

                    <Show
                        when=move || { total_players.get() > 0 }
                        fallback=|| view! {
                            <div class="empty-state">
                                "Select who is coming to game night above to see what you can play!"
                            </div>
                        }
                    >
                        <Show
                            when=move || !matched_games.get().is_empty()
                            fallback=|| view! {
                                <div class="empty-state">
                                    "No games fit these exact constraints. Try adding more time or another friend's collection!"
                                </div>
                            }
                        >
                            <div class="card-grid">
                                <For
                                    each=move || matched_games.get()
                                    key=|m| {
                                        let owners = m.available_copies
                                            .iter()
                                            .map(|c| c.owner.id.as_str())
                                            .collect::<Vec<_>>()
                                            .join(",");
                                        format!("{}-{}-{}", m.game.id, m.is_best_count, owners)
                                    }
                                    children=move |matched| view! { <MatchedGameCard matched=matched /> }
                                />
                            </div>
                        </Show>
                    </Show>
                </section>
            </Show>

            <Show when=move || active_tab.get() == Tab::Library>
                <section class="panel">
                    <div class="library-controls">
                        <input
                            class="search-input"
                            type="text"
                            placeholder="Search games..."
                            prop:value=move || library_search.get()
                            on:input=move |ev| library_search.set(event_target_value(&ev))
                        />
                        <div class="pill-row">
                            <button
                                class=move || if library_owner_filter.get().is_none() { "pill active" } else { "pill" }
                                on:click=move |_| library_owner_filter.set(None)
                            >"Everyone"</button>
                            {lib_snapshot.friends.iter().map(|f| {
                                let fid = f.id.clone();
                                let fid_cmp = f.id.clone();
                                let fname = f.name.clone();
                                view! {
                                    <button
                                        class=move || if library_owner_filter.get().as_deref() == Some(fid_cmp.as_str()) { "pill active" } else { "pill" }
                                        on:click=move |_| library_owner_filter.set(Some(fid.clone()))
                                    >{fname}</button>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                </section>

                <div class="card-grid">
                    <For
                        each=move || filtered_library_games.get()
                        key=|g| g.id.clone()
                        children=move |game| {
                            let lib = library.get_value();
                            view! { <LibraryGameCard game=game friends=lib.friends /> }
                        }
                    />
                </div>
            </Show>

            <Show when=move || show_add_modal.get()>
                <AddGameModal
                    library=library.get_value()
                    show_modal=show_add_modal
                />
            </Show>
        </div>
    }
}

#[component]
fn MatchedGameCard(matched: MatchedGame) -> impl IntoView {
    let g = matched.game;
    let best_str = if g.best_players.is_empty() {
        String::new()
    } else {
        g.best_players
            .iter()
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    };

    view! {
        <article class=if matched.is_best_count { "game-card best-match" } else { "game-card" }>
            <div class="card-top">
                <h3>{g.title}</h3>
                <span class="complexity-badge">{g.complexity.label()}</span>
            </div>

            <div class="meta-row">
                <span>{format!("{}-{} players", g.min_players, matched.effective_max_players)}</span>
                <span>"•"</span>
                <span>{format!("~{} min", g.playtime_mins)}</span>
                {(!best_str.is_empty()).then(|| view! {
                    <span>"•"</span>
                    <span>{format!("Best @ {}", best_str)}</span>
                })}
            </div>

            {matched.is_best_count.then(|| view! {
                <div class="best-banner">"★ Sweet spot for tonight's player count"</div>
            })}

            <div class="owners-list">
                {matched.available_copies.into_iter().map(|copy| {
                    let note = if copy.notes.is_empty() {
                        String::new()
                    } else {
                        format!(" — {}", copy.notes)
                    };
                    view! {
                        <div class="owner-row">
                            <span class="owner-pill" style=format!("--chip-color: {};", copy.owner.color)>
                                <span class="dot"></span>
                                {copy.owner.name}
                            </span>
                            <span class="owner-note">{note}</span>
                        </div>
                    }
                }).collect_view()}
            </div>
        </article>
    }
}

#[component]
fn LibraryGameCard(game: Game, friends: Vec<Friend>) -> impl IntoView {
    view! {
        <article class="game-card">
            <div class="card-top">
                <h3>{game.title}</h3>
                <span class="complexity-badge">{game.complexity.label()}</span>
            </div>
            <div class="meta-row">
                <span>{format!("{}-{} players", game.min_players, game.max_players)}</span>
                <span>"•"</span>
                <span>{format!("~{} min", game.playtime_mins)}</span>
            </div>
            <div class="owners-list">
                {game.copies.into_iter().map(|copy| {
                    let owner = friends.iter().find(|f| f.id == copy.owner);
                    let name = owner.map(|f| f.name.clone()).unwrap_or(copy.owner);
                    let color = owner.map(|f| f.color.clone()).unwrap_or_else(|| "#64748b".into());
                    let note = if copy.notes.is_empty() {
                        String::new()
                    } else {
                        format!(" — {}", copy.notes)
                    };
                    view! {
                        <div class="owner-row">
                            <span class="owner-pill" style=format!("--chip-color: {};", color)>
                                <span class="dot"></span>
                                {name}
                            </span>
                            <span class="owner-note">{note}</span>
                        </div>
                    }
                }).collect_view()}
            </div>
        </article>
    }
}

#[component]
fn AddGameModal(library: Library, show_modal: RwSignal<bool>) -> impl IntoView {
    let default_owner = library
        .friends
        .first()
        .map(|f| f.id.clone())
        .unwrap_or_default();

    let title = RwSignal::new(String::new());
    let owner = RwSignal::new(default_owner);
    let min_players = RwSignal::new("2".to_string());
    let max_players = RwSignal::new("4".to_string());
    let best_players = RwSignal::new("3, 4".to_string());
    let playtime = RwSignal::new("60".to_string());
    let complexity = RwSignal::new("medium".to_string());
    let override_max = RwSignal::new(String::new());
    let notes = RwSignal::new(String::new());

    let repo_slug = detect_repo_slug(&library.settings.repo);

    let generated_toml = Memo::new(move |_| {
        let t = title.get().trim().to_string();
        let id = if t.is_empty() {
            "new-game".to_string()
        } else {
            slugify(&t)
        };
        let min_p = min_players.get().trim().parse::<u8>().unwrap_or(2);
        let max_p = max_players.get().trim().parse::<u8>().unwrap_or(4);
        let time_m = playtime.get().trim().parse::<u16>().unwrap_or(60);
        let best_list: Vec<String> = best_players
            .get()
            .split(',')
            .filter_map(|s| s.trim().parse::<u8>().ok())
            .map(|n| n.to_string())
            .collect();

        let mut out = format!(
            "[[games]]\nid = \"{id}\"\ntitle = \"{}\"\nmin_players = {min_p}\nmax_players = {max_p}\nbest_players = [{}]\nplaytime_mins = {time_m}\ncomplexity = \"{}\"\n\n[[games.copies]]\nowner = \"{}\"\n",
            escape_toml(&t),
            best_list.join(", "),
            complexity.get(),
            owner.get(),
        );
        if let Ok(ov) = override_max.get().trim().parse::<u8>() {
            out.push_str(&format!("override_max_players = {ov}\n"));
        }
        out.push_str(&format!("notes = \"{}\"\n", escape_toml(notes.get().trim())));
        out
    });

    let issue_url = Memo::new(move |_| {
        let t = title.get().trim().to_string();
        let issue_title = format!("[Add Game]: {t}");
        let body = format!(
            "Automated request submitted from GameNight web app.\n\n```toml\n{}```",
            generated_toml.get()
        );
        match &repo_slug {
            Some(repo) => format!(
                "https://github.com/{repo}/issues/new?labels=add-game&title={}&body={}",
                encode_uri(&issue_title),
                encode_uri(&body)
            ),
            None => String::new(),
        }
    });

    view! {
        <div class="modal-backdrop" on:click=move |_| show_modal.set(false)>
            <div class="modal" on:click=|ev| ev.stop_propagation()>
                <div class="modal-header">
                    <h2>"Add a Game"</h2>
                    <button class="close-btn" on:click=move |_| show_modal.set(false)>"✕"</button>
                </div>

                <div class="form-grid">
                    <label>
                        "Game Title *"
                        <input
                            type="text"
                            placeholder="e.g. Dune: Imperium"
                            prop:value=move || title.get()
                            on:input=move |ev| title.set(event_target_value(&ev))
                        />
                    </label>

                    <label>
                        "Owner"
                        <select on:change=move |ev| owner.set(event_target_value(&ev))>
                            {library.friends.iter().map(|f| {
                                let fid = f.id.clone();
                                let fname = f.name.clone();
                                view! { <option value=fid>{fname}</option> }
                            }).collect_view()}
                        </select>
                    </label>

                    <label>
                        "Min Players"
                        <input
                            type="number"
                            min="1"
                            prop:value=move || min_players.get()
                            on:input=move |ev| min_players.set(event_target_value(&ev))
                        />
                    </label>

                    <label>
                        "Max Players"
                        <input
                            type="number"
                            min="1"
                            prop:value=move || max_players.get()
                            on:input=move |ev| max_players.set(event_target_value(&ev))
                        />
                    </label>

                    <label>
                        "Best at (comma-separated)"
                        <input
                            type="text"
                            placeholder="3, 4"
                            prop:value=move || best_players.get()
                            on:input=move |ev| best_players.set(event_target_value(&ev))
                        />
                    </label>

                    <label>
                        "Playtime (mins)"
                        <input
                            type="number"
                            min="5"
                            prop:value=move || playtime.get()
                            on:input=move |ev| playtime.set(event_target_value(&ev))
                        />
                    </label>

                    <label>
                        "Complexity"
                        <select on:change=move |ev| complexity.set(event_target_value(&ev))>
                            <option value="light">"Light"</option>
                            <option value="medium" selected>"Medium"</option>
                            <option value="heavy">"Heavy"</option>
                        </select>
                    </label>

                    <label>
                        "Expansion Max Players (optional)"
                        <input
                            type="number"
                            placeholder="e.g. 6"
                            prop:value=move || override_max.get()
                            on:input=move |ev| override_max.set(event_target_value(&ev))
                        />
                    </label>

                    <label class="full-width">
                        "Copy Notes / Expansions"
                        <input
                            type="text"
                            placeholder="e.g. Includes Rise of Ix expansion"
                            prop:value=move || notes.get()
                            on:input=move |ev| notes.set(event_target_value(&ev))
                        />
                    </label>
                </div>

                <div class="modal-actions">
                    <Show
                        when=move || !issue_url.get().is_empty()
                        fallback=|| view! {
                            <p class="hint">
                                "Set `repo = \"owner/repo\"` in data/library.toml (or deploy to GitHub Pages) to enable 1-click GitHub Issue submission."
                            </p>
                        }
                    >
                        <a
                            class="btn btn-primary"
                            href=move || issue_url.get()
                            target="_blank"
                            rel="noopener noreferrer"
                        >
                            "Submit via GitHub Issue →"
                        </a>
                    </Show>
                </div>
            </div>
        </div>
    }
}

struct UrlState {
    attending: HashSet<String>,
    guests: u8,
    time: Option<u16>,
}

fn parse_initial_url(lib: &Library) -> UrlState {
    let mut state = UrlState {
        attending: HashSet::new(),
        guests: 0,
        time: None,
    };
    let Some(win) = web_sys::window() else {
        return state;
    };
    let Ok(search) = win.location().search() else {
        return state;
    };
    let query = search.trim_start_matches('?');
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            match k {
                "who" => {
                    for id in v.split(',') {
                        if lib.friend_by_id(id).is_some() {
                            state.attending.insert(id.to_string());
                        }
                    }
                }
                "guests" => {
                    if let Ok(g) = v.parse::<u8>() {
                        state.guests = g;
                    }
                }
                "time" => {
                    if let Ok(t) = v.parse::<u16>() {
                        state.time = Some(t);
                    }
                }
                _ => {}
            }
        }
    }
    state
}

fn build_share_url(who: &[String], guests: u8, time: Option<u16>) -> String {
    let mut params = Vec::new();
    if !who.is_empty() {
        let mut sorted = who.to_vec();
        sorted.sort();
        params.push(format!("who={}", sorted.join(",")));
    }
    if guests > 0 {
        params.push(format!("guests={guests}"));
    }
    if let Some(t) = time {
        params.push(format!("time={t}"));
    }
    let base = web_sys::window()
        .and_then(|w| w.location().href().ok())
        .unwrap_or_default();
    let base_clean = base.split('?').next().unwrap_or(&base);
    if params.is_empty() {
        base_clean.to_string()
    } else {
        format!("{base_clean}?{}", params.join("&"))
    }
}

fn detect_repo_slug(configured: &str) -> Option<String> {
    if !configured.trim().is_empty() {
        return Some(configured.trim().to_string());
    }
    let win = web_sys::window()?;
    let host = win.location().hostname().ok()?;
    let owner = host.strip_suffix(".github.io")?;
    let path = win.location().pathname().ok()?;
    let repo = path.trim_start_matches('/').split('/').next()?;
    if repo.is_empty() {
        None
    } else {
        Some(format!("{owner}/{repo}"))
    }
}

fn escape_toml(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn encode_uri(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}
EOF

cat << 'EOF' > gamenight/src/bin/apply_issue.rs
use gamenight::models::{Game, Library};
use serde::Deserialize;
use std::env;
use std::fs;
use std::path::Path;

#[derive(Deserialize)]
struct IncomingPayload {
    #[serde(default)]
    games: Vec<Game>,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let issue_body = env::var("ISSUE_BODY")
        .map_err(|_| "ISSUE_BODY env var is required".to_string())?;
    let actor = env::var("ISSUE_AUTHOR").unwrap_or_default().to_lowercase();
    let association = env::var("ISSUE_AUTHOR_ASSOC").unwrap_or_default();
    let is_approved_label = env::var("ISSUE_APPROVED").unwrap_or_default() == "true";

    let lib_path = Path::new("data/library.toml");
    let raw_lib = fs::read_to_string(lib_path)
        .map_err(|e| format!("Failed to read data/library.toml: {e}"))?;
    let mut library = Library::from_toml(&raw_lib)?;

    let is_known_friend = !actor.is_empty()
        && library
            .friends
            .iter()
            .any(|f| !f.github.is_empty() && f.github.to_lowercase() == actor);
    let is_trusted_assoc = matches!(association.as_str(), "OWNER" | "MEMBER" | "COLLABORATOR");

    if !is_known_friend && !is_trusted_assoc && !is_approved_label {
        return Err("UNAUTHORIZED: Waiting for repo owner to add the `approved` label.".into());
    }

    let toml_block = extract_toml_block(&issue_body)
        .ok_or_else(|| "No ```toml ... ``` block found in issue body.".to_string())?;

    let incoming: IncomingPayload = toml::from_str(&toml_block)
        .map_err(|e| format!("Invalid TOML block in issue: {e}"))?;

    if incoming.games.is_empty() {
        return Err("TOML block contained no [[games]] entries.".into());
    }

    let mut updated_raw = raw_lib.clone();

    for new_game in incoming.games {
        if let Some(existing) = library.games.iter_mut().find(|g| g.id == new_game.id) {
            for copy in new_game.copies {
                existing.copies.push(copy);
            }
            library.validate()?;
            updated_raw = toml::to_string_pretty(&library)
                .map_err(|e| format!("Failed to serialize library: {e}"))?;
        } else {
            if !updated_raw.ends_with('\n') {
                updated_raw.push('\n');
            }
            updated_raw.push('\n');
            updated_raw.push_str(toml_block.trim());
            updated_raw.push('\n');
            library = Library::from_toml(&updated_raw)?;
        }
    }

    fs::write(lib_path, updated_raw)
        .map_err(|e| format!("Failed to write data/library.toml: {e}"))?;

    println!("Successfully updated data/library.toml!");
    Ok(())
}

fn extract_toml_block(body: &str) -> Option<String> {
    let start_marker = "```toml";
    let start = body.find(start_marker)? + start_marker.len();
    let rest = &body[start..];
    let end = rest.find("```")?;
    Some(rest[..end].trim().to_string())
}
EOF

cat << 'EOF' > gamenight/.github/ISSUE_TEMPLATE/add-game.yml
name: Add Board Game
description: Add a game to the group's library
labels: ["add-game"]
body:
  - type: textarea
    id: toml_block
    attributes:
      label: Game TOML
      description: Paste the TOML block (or let the GameNight web app fill this in for you).
      value: |
        ```toml
        [[games]]
        id = "game-slug"
        title = "Game Title"
        min_players = 2
        max_players = 4
        best_players = [3, 4]
        playtime_mins = 60
        complexity = "medium"

        [[games.copies]]
        owner = "alex"
        notes = ""
        ```
    validations:
      required: true
EOF

cat << 'EOF' > gamenight/.github/workflows/deploy.yml
name: Build & Deploy to GitHub Pages

on:
  push:
    branches: [main]
  workflow_call:
  workflow_dispatch:

permissions:
  contents: read
  pages: write
  id-token: write

concurrency:
  group: "pages"
  cancel-in-progress: false

jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust & WASM target
        uses: dtolnay/rust-toolchain@stable
        with:
          targets: wasm32-unknown-unknown

      - uses: Swatinem/rust-cache@v2

      - name: Run library & matcher tests
        run: cargo test

      - name: Install Trunk
        uses: taiki-e/install-action@v2
        with:
          tool: trunk

      - name: Build WASM bundle
        run: trunk build --release --public-url "/${{ github.event.repository.name }}/"

      - name: Upload Pages artifact
        uses: actions/upload-pages-artifact@v3
        with:
          path: dist

  deploy:
    needs: build
    environment:
      name: github-pages
      url: ${{ steps.deployment.outputs.page_url }}
    runs-on: ubuntu-latest
    steps:
      - name: Deploy to GitHub Pages
        id: deployment
        uses: actions/deploy-pages@v4
EOF

cat << 'EOF' > gamenight/.github/workflows/add-game.yml
name: Process Add-Game Issue

on:
  issues:
    types: [opened, labeled]

permissions:
  contents: write
  issues: write
  pages: write
  id-token: write

jobs:
  apply:
    if: contains(github.event.issue.labels.*.name, 'add-game') && github.event.issue.state == 'open'
    runs-on: ubuntu-latest
    outputs:
      changed: ${{ steps.commit.outputs.changed }}
    steps:
      - uses: actions/checkout@v4

      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2

      - name: Apply issue to data/library.toml
        id: apply
        continue-on-error: true
        env:
          ISSUE_BODY: ${{ github.event.issue.body }}
          ISSUE_AUTHOR: ${{ github.event.issue.user.login }}
          ISSUE_AUTHOR_ASSOC: ${{ github.event.issue.author_association }}
          ISSUE_APPROVED: ${{ contains(github.event.issue.labels.*.name, 'approved') }}
        run: |
          cargo run --bin apply-issue 2> apply_err.log

      - name: Handle error or pending approval
        if: steps.apply.outcome == 'failure'
        env:
          GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          ISSUE_NUM: ${{ github.event.issue.number }}
        run: |
          ERR_MSG=$(cat apply_err.log)
          gh issue comment "$ISSUE_NUM" --body "Could not auto-apply yet:
          \`\`\`
          $ERR_MSG
          \`\`\`
          *(If this is a valid game from a friend without a linked GitHub handle, an owner can add the \`approved\` label to apply it.)*"
          exit 1

      - name: Commit & Push library.toml
        id: commit
        env:
          GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          ISSUE_NUM: ${{ github.event.issue.number }}
        run: |
          git config user.name "gamenight-bot"
          git config user.email "actions@users.noreply.github.com"
          git add data/library.toml
          if git diff --cached --quiet; then
            echo "changed=false" >> "$GITHUB_OUTPUT"
          else
            git commit -m "Add game from issue #$ISSUE_NUM"
            git push
            echo "changed=true" >> "$GITHUB_OUTPUT"
            gh issue comment "$ISSUE_NUM" --body "Added to \`data/library.toml\`! Deploying updated site to GitHub Pages now."
            gh issue close "$ISSUE_NUM"
          fi

  deploy:
    needs: apply
    if: needs.apply.outputs.changed == 'true'
    uses: ./.github/workflows/deploy.yml
EOF

if command -v zip >/dev/null 2>&1; then
  zip -r gamenight.zip gamenight >/dev/null
  echo "Created gamenight/ and gamenight.zip!"
else
  echo "Created gamenight/ (install 'zip' if you also want gamenight.zip)."
fi
