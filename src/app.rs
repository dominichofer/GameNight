use gamenight::load_embedded_library;
use gamenight::matcher::{match_games, GameNightQuery, MatchedGame};
use gamenight::models::{slugify, Complexity, Friend, Game, Library};
use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::html;
use leptos::prelude::*;
use std::collections::HashSet;
use wasm_bindgen::JsCast;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Matcher,
    Library,
}

impl Tab {
    fn id(self) -> &'static str {
        match self {
            Tab::Matcher => "tab-matcher",
            Tab::Library => "tab-library",
        }
    }

    fn panel_id(self) -> &'static str {
        match self {
            Tab::Matcher => "panel-matcher",
            Tab::Library => "panel-library",
        }
    }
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

    let add_game_trigger_ref = NodeRef::<html::Button>::new();
    let matcher_tab_ref = NodeRef::<html::Button>::new();
    let library_tab_ref = NodeRef::<html::Button>::new();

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
            let _ = win.history().and_then(|h| {
                h.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&share_url))
            });
            let clipboard = win.navigator().clipboard();
            let _ = clipboard.write_text(&share_url);
            toast_msg.set(Some("Invite link copied to clipboard!".into()));
        }
    };

    let on_tab_keydown = move |ev: KeyboardEvent| {
        let target_tab = match ev.key().as_str() {
            "ArrowRight" | "ArrowLeft" => {
                if active_tab.get_untracked() == Tab::Matcher {
                    Some(Tab::Library)
                } else {
                    Some(Tab::Matcher)
                }
            }
            "Home" => Some(Tab::Matcher),
            "End" => Some(Tab::Library),
            _ => None,
        };
        if let Some(next) = target_tab {
            ev.prevent_default();
            active_tab.set(next);
            match next {
                Tab::Matcher => {
                    if let Some(el) = matcher_tab_ref.get() {
                        let _ = el.focus();
                    }
                }
                Tab::Library => {
                    if let Some(el) = library_tab_ref.get() {
                        let _ = el.focus();
                    }
                }
            }
        }
    };

    let close_modal_and_restore_focus = Callback::new(move |_| {
        show_add_modal.set(false);
        if let Some(trigger) = add_game_trigger_ref.get() {
            let _ = trigger.focus();
        }
    });

    let friends_for_matcher = lib_snapshot.friends.clone();
    let friends_for_library = lib_snapshot.friends.clone();
    let total_library_count = lib_snapshot.games.len();

    view! {
        <a class="skip-link" href="#main-content">"Skip to main content"</a>

        <div class="container">
            <header class="topbar">
                <div class="brand">
                    <span class="eyebrow">{lib_snapshot.settings.group_name.clone()}</span>
                    <h1>"GameNight"</h1>
                </div>
                <div class="topbar-actions">
                    <button
                        type="button"
                        class="btn btn-secondary"
                        on:click=copy_share_link
                    >
                        "Share Setup"
                    </button>
                    <button
                        node_ref=add_game_trigger_ref
                        type="button"
                        class="btn btn-primary"
                        aria-haspopup="dialog"
                        aria-expanded=move || if show_add_modal.get() { "true" } else { "false" }
                        on:click=move |_| show_add_modal.set(true)
                    >
                        "+ Add Game"
                    </button>
                </div>
            </header>

            <Show when=move || toast_msg.get().is_some()>
                <div
                    class="toast"
                    role="status"
                    aria-live="polite"
                    aria-atomic="true"
                >
                    <span class="toast-text">{move || toast_msg.get().unwrap_or_default()}</span>
                    <button
                        type="button"
                        class="toast-dismiss"
                        aria-label="Dismiss notification"
                        on:click=move |_| toast_msg.set(None)
                    >
                        "✕"
                    </button>
                </div>
            </Show>

            <div
                class="tabs"
                role="tablist"
                aria-label="GameNight views"
                on:keydown=on_tab_keydown
            >
                <button
                    node_ref=matcher_tab_ref
                    type="button"
                    role="tab"
                    id=Tab::Matcher.id()
                    aria-controls=Tab::Matcher.panel_id()
                    aria-selected=move || if active_tab.get() == Tab::Matcher { "true" } else { "false" }
                    tabindex=move || if active_tab.get() == Tab::Matcher { "0" } else { "-1" }
                    attr:data-active=move || (active_tab.get() == Tab::Matcher).then_some("")
                    class=move || if active_tab.get() == Tab::Matcher { "tab active" } else { "tab" }
                    on:click=move |_| active_tab.set(Tab::Matcher)
                >
                    "Plan Game Night"
                </button>
                <button
                    node_ref=library_tab_ref
                    type="button"
                    role="tab"
                    id=Tab::Library.id()
                    aria-controls=Tab::Library.panel_id()
                    aria-selected=move || if active_tab.get() == Tab::Library { "true" } else { "false" }
                    tabindex=move || if active_tab.get() == Tab::Library { "0" } else { "-1" }
                    attr:data-active=move || (active_tab.get() == Tab::Library).then_some("")
                    class=move || if active_tab.get() == Tab::Library { "tab active" } else { "tab" }
                    on:click=move |_| active_tab.set(Tab::Library)
                >
                    {format!("Full Library ({total_library_count})")}
                </button>
            </div>

            <main id="main-content" tabindex="-1">
                <Show when=move || active_tab.get() == Tab::Matcher>
                    <div
                        class="tab-panel"
                        role="tabpanel"
                        id=Tab::Matcher.panel_id()
                        aria-labelledby=Tab::Matcher.id()
                    >
                        <section class="panel" aria-labelledby="heading-players">
                            <div class="panel-header">
                                <h2 id="heading-players">"1. Who is joining?"</h2>
                                <div class="player-badge" aria-live="polite" aria-atomic="true">
                                    {move || {
                                        let count = total_players.get();
                                        if count == 1 {
                                            "1 player total".to_string()
                                        } else {
                                            format!("{count} players total")
                                        }
                                    }}
                                </div>
                            </div>

                            <div class="friend-chips" role="group" aria-label="Select friends attending">
                                {friends_for_matcher.iter().map(|friend| {
                                    let fname = friend.name.clone();
                                    let fname_click = fname.clone();
                                    let fname_label = fname.clone();
                                    let color = friend.color.clone();
                                    let is_selected = Memo::new(move |_| attending.get().contains(&fname));

                                    view! {
                                        <button
                                            type="button"
                                            class=move || if is_selected.get() { "chip selected" } else { "chip" }
                                            style=format!("--chip-color: {};", color)
                                            aria-pressed=move || if is_selected.get() { "true" } else { "false" }
                                            attr:data-selected=move || is_selected.get().then_some("")
                                            on:click=move |_| {
                                                attending.update(|set| {
                                                    if !set.remove(&fname_click) {
                                                        set.insert(fname_click.clone());
                                                    }
                                                });
                                            }
                                        >
                                            <span class="dot" aria-hidden="true"></span>
                                            {fname_label}
                                        </button>
                                    }
                                }).collect_view()}

                                <div class="guest-stepper" role="group" aria-label="Extra guests">
                                    <span class="guest-label" id="guest-label">"+ Guests:"</span>
                                    <button
                                        type="button"
                                        class="step-btn"
                                        aria-label="Decrease guests"
                                        disabled=move || extra_guests.get() == 0
                                        on:click=move |_| extra_guests.update(|g| *g = g.saturating_sub(1))
                                    >"−"</button>
                                    <strong
                                        class="guest-count"
                                        aria-live="polite"
                                        aria-labelledby="guest-label"
                                    >{move || extra_guests.get()}</strong>
                                    <button
                                        type="button"
                                        class="step-btn"
                                        aria-label="Increase guests"
                                        on:click=move |_| extra_guests.update(|g| *g = g.saturating_add(1))
                                    >"+"</button>
                                </div>
                            </div>

                            <div class="quick-links">
                                <button
                                    type="button"
                                    class="link-btn"
                                    on:click=move |_| {
                                        let all: HashSet<String> = library.with_value(|l| {
                                            l.friends.iter().map(|f| f.name.clone()).collect()
                                        });
                                        attending.set(all);
                                    }
                                >"Select all"</button>
                                <button
                                    type="button"
                                    class="link-btn"
                                    on:click=move |_| {
                                        attending.set(HashSet::new());
                                        extra_guests.set(0);
                                    }
                                >"Clear"</button>
                            </div>
                        </section>

                        <section class="panel" aria-labelledby="heading-constraints">
                            <h2 id="heading-constraints">"2. Constraints"</h2>
                            <div class="constraints-grid">
                                <div class="control-group">
                                    <span class="control-label" id="label-playtime">"Max Playtime"</span>
                                    <div
                                        class="pill-row"
                                        role="radiogroup"
                                        aria-labelledby="label-playtime"
                                        on:keydown=move |ev| {
                                            let opts = [Some(30u16), Some(60), Some(90), Some(120), Some(180), None];
                                            handle_radiogroup_keydown(ev, &opts, max_time);
                                        }
                                    >
                                        {[(Some(30), "30m"), (Some(60), "60m"), (Some(90), "90m"), (Some(120), "2h"), (Some(180), "3h"), (None, "Any")].into_iter().map(|(val, label)| {
                                            let is_active = move || max_time.get() == val;
                                            view! {
                                                <button
                                                    type="button"
                                                    role="radio"
                                                    aria-checked=move || if is_active() { "true" } else { "false" }
                                                    tabindex=move || if is_active() { "0" } else { "-1" }
                                                    attr:data-active=move || is_active().then_some("")
                                                    class=move || if is_active() { "pill active" } else { "pill" }
                                                    on:click=move |_| max_time.set(val)
                                                >{label}</button>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>

                                <div class="control-group">
                                    <span class="control-label" id="label-complexity">"Complexity"</span>
                                    <div
                                        class="pill-row"
                                        role="radiogroup"
                                        aria-labelledby="label-complexity"
                                        on:keydown=move |ev| {
                                            let opts = [None, Some(Complexity::Light), Some(Complexity::Medium), Some(Complexity::Heavy)];
                                            handle_radiogroup_keydown(ev, &opts, complexity_filter);
                                        }
                                    >
                                        {[(None, "Any"), (Some(Complexity::Light), "Light"), (Some(Complexity::Medium), "Medium"), (Some(Complexity::Heavy), "Heavy")].into_iter().map(|(val, label)| {
                                            let is_active = move || complexity_filter.get() == val;
                                            view! {
                                                <button
                                                    type="button"
                                                    role="radio"
                                                    aria-checked=move || if is_active() { "true" } else { "false" }
                                                    tabindex=move || if is_active() { "0" } else { "-1" }
                                                    attr:data-active=move || is_active().then_some("")
                                                    class=move || if is_active() { "pill active" } else { "pill" }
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

                        <section class="results-section" aria-labelledby="heading-results">
                            <div class="results-header">
                                <h2 id="heading-results" aria-live="polite" aria-atomic="true">
                                    {move || format!("Eligible Games ({})", matched_games.get().len())}
                                </h2>
                            </div>

                            <Show
                                when=move || { total_players.get() > 0 }
                                fallback=|| view! {
                                    <div class="empty-state" role="status">
                                        "Select who is coming to game night above to see what you can play!"
                                    </div>
                                }
                            >
                                <Show
                                    when=move || !matched_games.get().is_empty()
                                    fallback=|| view! {
                                        <div class="empty-state" role="status">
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
                                                    .map(|c| c.owner.name.as_str())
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
                    </div>
                </Show>

                <Show when=move || active_tab.get() == Tab::Library>
                    <div
                        class="tab-panel"
                        role="tabpanel"
                        id=Tab::Library.panel_id()
                        aria-labelledby=Tab::Library.id()
                    >
                        <section class="panel" aria-label="Filter library">
                            <div class="library-controls">
                                <div class="search-wrapper">
                                    <label class="sr-only" for="library-search">"Search games"</label>
                                    <input
                                        id="library-search"
                                        class="search-input"
                                        type="search"
                                        placeholder="Search games..."
                                        prop:value=move || library_search.get()
                                        on:input=move |ev| library_search.set(event_target_value(&ev))
                                    />
                                    <Show when=move || !library_search.get().is_empty()>
                                        <button
                                            type="button"
                                            class="search-clear"
                                            aria-label="Clear search"
                                            on:click=move |_| library_search.set(String::new())
                                        >"✕"</button>
                                    </Show>
                                </div>
                                <div class="control-group">
                                    <span class="control-label sr-only" id="label-owner-filter">"Filter by owner"</span>
                                    <div
                                        class="pill-row"
                                        role="radiogroup"
                                        aria-labelledby="label-owner-filter"
                                        on:keydown=move |ev| {
                                            let mut opts: Vec<Option<String>> = vec![None];
                                            library.with_value(|lib| {
                                                for f in &lib.friends {
                                                    opts.push(Some(f.name.clone()));
                                                }
                                            });
                                            handle_radiogroup_keydown(ev, &opts, library_owner_filter);
                                        }
                                    >
                                        <button
                                            type="button"
                                            role="radio"
                                            aria-checked=move || if library_owner_filter.get().is_none() { "true" } else { "false" }
                                            tabindex=move || if library_owner_filter.get().is_none() { "0" } else { "-1" }
                                            attr:data-active=move || library_owner_filter.get().is_none().then_some("")
                                            class=move || if library_owner_filter.get().is_none() { "pill active" } else { "pill" }
                                            on:click=move |_| library_owner_filter.set(None)
                                        >"Everyone"</button>
                                        {friends_for_library.iter().map(|f| {
                                            let fname = f.name.clone();
                                            let fname_cmp = f.name.clone();
                                            let fname_tab = f.name.clone();
                                            let fname_data = f.name.clone();
                                            let fname_cls = f.name.clone();
                                            let fname_label = f.name.clone();
                                            view! {
                                                <button
                                                    type="button"
                                                    role="radio"
                                                    aria-checked=move || if library_owner_filter.get().as_deref() == Some(fname_cmp.as_str()) { "true" } else { "false" }
                                                    tabindex=move || if library_owner_filter.get().as_deref() == Some(fname_tab.as_str()) { "0" } else { "-1" }
                                                    attr:data-active=move || (library_owner_filter.get().as_deref() == Some(fname_data.as_str())).then_some("")
                                                    class=move || if library_owner_filter.get().as_deref() == Some(fname_cls.as_str()) { "pill active" } else { "pill" }
                                                    on:click=move |_| library_owner_filter.set(Some(fname.clone()))
                                                >{fname_label}</button>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            </div>
                        </section>

                        <p class="sr-only" aria-live="polite" aria-atomic="true">
                            {move || format!("Showing {} games", filtered_library_games.get().len())}
                        </p>

                        <Show
                            when=move || !filtered_library_games.get().is_empty()
                            fallback=|| view! {
                                <div class="empty-state" role="status">
                                    "No games match your search or owner filter."
                                </div>
                            }
                        >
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
                    </div>
                </Show>
            </main>

            <Show when=move || show_add_modal.get()>
                <AddGameModal
                    library=library.get_value()
                    on_close=close_modal_and_restore_focus
                />
            </Show>
        </div>
    }
}

fn handle_radiogroup_keydown<T>(ev: KeyboardEvent, options: &[T], signal: RwSignal<T>)
where
    T: PartialEq + Clone + Send + Sync + 'static,
{
    if options.is_empty() {
        return;
    }
    let current = signal.get_untracked();
    let idx = options.iter().position(|o| o == &current).unwrap_or(0);
    let len = options.len();

    let next_idx = match ev.key().as_str() {
        "ArrowRight" | "ArrowDown" => Some((idx + 1) % len),
        "ArrowLeft" | "ArrowUp" => Some((idx + len - 1) % len),
        "Home" => Some(0),
        "End" => Some(len - 1),
        _ => None,
    };

    if let Some(ni) = next_idx {
        ev.prevent_default();
        signal.set(options[ni].clone());
        if let Some(group) = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        {
            if let Ok(radios) = group.query_selector_all("[role=\"radio\"]") {
                if let Some(node) = radios.item(ni as u32) {
                    if let Ok(el) = node.dyn_into::<web_sys::HtmlElement>() {
                        let _ = el.focus();
                    }
                }
            }
        }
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
        <article
            class=if matched.is_best_count { "game-card best-match" } else { "game-card" }
            attr:data-best=matched.is_best_count.then_some("")
        >
            <div class="card-top">
                <h3>{g.title}</h3>
                <span class="complexity-badge">{g.complexity.label()}</span>
            </div>

            <div class="meta-row">
                <span class="tabular">{format!("{}-{} players", g.min_players, matched.effective_max_players)}</span>
                <span aria-hidden="true">"•"</span>
                <span class="tabular">{format!("~{} min", g.playtime_mins)}</span>
                {(!best_str.is_empty()).then(|| view! {
                    <span aria-hidden="true">"•"</span>
                    <span class="tabular">{format!("Best @ {}", best_str)}</span>
                })}
            </div>

            {matched.is_best_count.then(|| view! {
                <div class="best-banner">
                    <span aria-hidden="true">"★ "</span>
                    "Sweet spot for tonight's player count"
                </div>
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
                                <span class="dot" aria-hidden="true"></span>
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
                <span class="tabular">{format!("{}-{} players", game.min_players, game.max_players)}</span>
                <span aria-hidden="true">"•"</span>
                <span class="tabular">{format!("~{} min", game.playtime_mins)}</span>
            </div>
            <div class="owners-list">
                {game.copies.into_iter().map(|copy| {
                    let owner = friends.iter().find(|f| f.name == copy.owner);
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
                                <span class="dot" aria-hidden="true"></span>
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
fn AddGameModal(library: Library, on_close: Callback<()>) -> impl IntoView {
    let default_owner = library
        .friends
        .first()
        .map(|f| f.name.clone())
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

    let modal_ref = NodeRef::<html::Div>::new();
    let title_input_ref = NodeRef::<html::Input>::new();

    Effect::new(move |_| {
        if let Some(input) = title_input_ref.get() {
            let _ = input.focus();
        }
    });

    let on_modal_keydown = move |ev: KeyboardEvent| {
        if ev.key() == "Escape" {
            ev.prevent_default();
            ev.stop_propagation();
            on_close.run(());
            return;
        }
        if ev.key() == "Tab" {
            if let Some(dialog_el) = modal_ref.get() {
                trap_focus_in_element(&dialog_el, &ev);
            }
        }
    };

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
        <div
            class="modal-backdrop"
            attr:data-open=""
            on:click=move |_| on_close.run(())
        >
            <div
                node_ref=modal_ref
                class="modal"
                role="dialog"
                aria-modal="true"
                aria-labelledby="add-game-title"
                aria-describedby="add-game-desc"
                attr:data-open=""
                on:click=|ev: MouseEvent| ev.stop_propagation()
                on:keydown=on_modal_keydown
            >
                <div class="modal-header">
                    <div>
                        <h2 id="add-game-title">"Add a Game"</h2>
                        <p id="add-game-desc" class="modal-subtitle">"Fill in the details to generate a GitHub Issue request."</p>
                    </div>
                    <button
                        type="button"
                        class="close-btn"
                        aria-label="Close dialog"
                        on:click=move |_| on_close.run(())
                    >"✕"</button>
                </div>

                <div class="form-grid">
                    <label for="game-title">
                        "Game Title *"
                        <input
                            node_ref=title_input_ref
                            id="game-title"
                            type="text"
                            required
                            aria-required="true"
                            placeholder="e.g. Dune: Imperium"
                            prop:value=move || title.get()
                            on:input=move |ev| title.set(event_target_value(&ev))
                        />
                    </label>

                    <label for="game-owner">
                        "Owner"
                        <select
                            id="game-owner"
                            on:change=move |ev| owner.set(event_target_value(&ev))
                        >
                            {library.friends.iter().map(|f| {
                                let fname = f.name.clone();
                                let fname_label = f.name.clone();
                                view! { <option value=fname>{fname_label}</option> }
                            }).collect_view()}
                        </select>
                    </label>

                    <label for="game-min-players">
                        "Min Players"
                        <input
                            id="game-min-players"
                            type="number"
                            min="1"
                            prop:value=move || min_players.get()
                            on:input=move |ev| min_players.set(event_target_value(&ev))
                        />
                    </label>

                    <label for="game-max-players">
                        "Max Players"
                        <input
                            id="game-max-players"
                            type="number"
                            min="1"
                            prop:value=move || max_players.get()
                            on:input=move |ev| max_players.set(event_target_value(&ev))
                        />
                    </label>

                    <label for="game-best-players">
                        "Best at (comma-separated)"
                        <input
                            id="game-best-players"
                            type="text"
                            placeholder="3, 4"
                            prop:value=move || best_players.get()
                            on:input=move |ev| best_players.set(event_target_value(&ev))
                        />
                    </label>

                    <label for="game-playtime">
                        "Playtime (mins)"
                        <input
                            id="game-playtime"
                            type="number"
                            min="5"
                            prop:value=move || playtime.get()
                            on:input=move |ev| playtime.set(event_target_value(&ev))
                        />
                    </label>

                    <label for="game-complexity">
                        "Complexity"
                        <select
                            id="game-complexity"
                            on:change=move |ev| complexity.set(event_target_value(&ev))
                        >
                            <option value="light">"Light"</option>
                            <option value="medium" selected>"Medium"</option>
                            <option value="heavy">"Heavy"</option>
                        </select>
                    </label>

                    <label for="game-override-max">
                        "Expansion Max Players (optional)"
                        <input
                            id="game-override-max"
                            type="number"
                            min="1"
                            placeholder="e.g. 6"
                            prop:value=move || override_max.get()
                            on:input=move |ev| override_max.set(event_target_value(&ev))
                        />
                    </label>

                    <label class="full-width" for="game-notes">
                        "Copy Notes / Expansions"
                        <input
                            id="game-notes"
                            type="text"
                            placeholder="e.g. Includes Rise of Ix expansion"
                            prop:value=move || notes.get()
                            on:input=move |ev| notes.set(event_target_value(&ev))
                        />
                    </label>
                </div>

                <div class="modal-actions">
                    <button
                        type="button"
                        class="btn btn-secondary"
                        on:click=move |_| on_close.run(())
                    >
                        "Cancel"
                    </button>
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

fn trap_focus_in_element(container: &web_sys::Element, ev: &KeyboardEvent) {
    let selector = "a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex=\"-1\"])";
    let Ok(nodes) = container.query_selector_all(selector) else {
        return;
    };
    let len = nodes.length();
    if len == 0 {
        return;
    }
    let first = nodes
        .item(0)
        .and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok());
    let last = nodes
        .item(len - 1)
        .and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok());

    let active = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.active_element());

    if ev.shift_key() {
        let on_first = match (&active, &first) {
            (Some(a), Some(f)) => a.is_same_node(Some(f)),
            _ => false,
        };
        if on_first || active.is_none() {
            ev.prevent_default();
            if let Some(l) = last {
                let _ = l.focus();
            }
        }
    } else {
        let on_last = match (&active, &last) {
            (Some(a), Some(l)) => a.is_same_node(Some(l)),
            _ => false,
        };
        if on_last {
            ev.prevent_default();
            if let Some(f) = first {
                let _ = f.focus();
            }
        }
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
                    for name in v.split(',') {
                        if lib.friend_by_name(name).is_some() {
                            state.attending.insert(name.to_string());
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
