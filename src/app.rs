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

    let friends_for_matcher = lib_snapshot.friends.clone();
    let friends_for_library = lib_snapshot.friends.clone();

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
                        {friends_for_matcher.iter().map(|friend| {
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
                            {friends_for_library.iter().map(|f| {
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
