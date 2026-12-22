use gamenight::load_embedded_library;
use gamenight::matcher::{match_games, GameNightQuery, MatchedGame};
use gamenight::models::{Complexity, Library};
use leptos::ev::{KeyboardEvent, MouseEvent, SubmitEvent};
use leptos::html;
use leptos::prelude::*;
use std::collections::HashSet;
use wasm_bindgen::JsCast;

#[component]
pub fn App() -> impl IntoView {
    let library = StoredValue::new(load_embedded_library());
    let lib_snapshot = library.get_value();

    let initial_url = parse_initial_url(&lib_snapshot);

    let attending = RwSignal::new(initial_url.attending);
    let guests: RwSignal<Vec<String>> = RwSignal::new(initial_url.guests);
    let guest_input = RwSignal::new(String::new());
    let show_guest_input = RwSignal::new(false);
    let guest_input_ref = NodeRef::<html::Input>::new();
    let complexity_filter: RwSignal<HashSet<Complexity>> = RwSignal::new(
        [Complexity::Light, Complexity::Medium, Complexity::Heavy]
            .into_iter()
            .collect(),
    );

    let show_add_modal = RwSignal::new(false);
    let toast_msg: RwSignal<Option<String>> = RwSignal::new(None);

    let add_guest_trigger_ref = NodeRef::<html::Button>::new();
    let add_game_trigger_ref = NodeRef::<html::Button>::new();

    let total_players = Memo::new(move |_| attending.get().len() as u8);

    let matched_games = Memo::new(move |_| {
        let q = GameNightQuery {
            attending_ids: attending.get(),
            extra_guests: 0,
            max_playtime_mins: None,
            complexities: complexity_filter.get(),
            best_only: false,
        };
        library.with_value(|lib| match_games(lib, &q))
    });

    let copy_share_link = move |_| {
        let selected = attending.get();
        let who: Vec<String> = library.with_value(|lib| {
            lib.friends
                .iter()
                .filter(|f| selected.contains(&f.name))
                .map(|f| f.name.clone())
                .collect()
        });
        let guest_names: Vec<String> = guests
            .get()
            .into_iter()
            .filter(|g| selected.contains(g))
            .collect();
        let share_url = build_share_url(&who, &guest_names);

        if let Some(win) = web_sys::window() {
            let _ = win.history().and_then(|h| {
                h.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&share_url))
            });
            let clipboard = win.navigator().clipboard();
            let _ = clipboard.write_text(&share_url);
            toast_msg.set(Some("Invite link copied to clipboard!".into()));
        }
    };

    let close_modal_and_restore_focus = Callback::new(move |_| {
        show_add_modal.set(false);
        if let Some(trigger) = add_game_trigger_ref.get() {
            let _ = trigger.focus();
        }
    });

    let add_guest = move |ev: SubmitEvent| {
        ev.prevent_default();
        let name = guest_input.get_untracked().trim().to_string();
        if name.is_empty() {
            return;
        }
        let existing_friend = library.with_value(|lib| {
            lib.friends
                .iter()
                .find(|f| f.name.eq_ignore_ascii_case(&name))
                .map(|f| f.name.clone())
        });
        if let Some(friend_name) = existing_friend {
            attending.update(|set| {
                set.insert(friend_name);
            });
        } else {
            let mut canonical = name.clone();
            guests.update(|list| {
                if let Some(existing) = list.iter().find(|g| g.eq_ignore_ascii_case(&name)) {
                    canonical = existing.clone();
                } else {
                    list.push(name);
                }
            });
            attending.update(|set| {
                set.insert(canonical);
            });
        }
        guest_input.set(String::new());
        if let Some(input) = guest_input_ref.get() {
            let _ = input.focus();
        }
    };

    Effect::new(move |_| {
        if show_guest_input.get() {
            if let Some(input) = guest_input_ref.get() {
                let _ = input.focus();
            }
        }
    });

    let on_guest_input_keydown = move |ev: KeyboardEvent| {
        if ev.key() == "Escape" {
            ev.prevent_default();
            guest_input.set(String::new());
            show_guest_input.set(false);
            if let Some(btn) = add_guest_trigger_ref.get() {
                let _ = btn.focus();
            }
        }
    };

    let friends_for_matcher = lib_snapshot.friends.clone();

    view! {
        <a class="skip-link" href="#main-content">"Skip to main content"</a>

        <div class="container">
            <header class="topbar">
                <div class="brand">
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

            <main id="main-content" tabindex="-1">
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
                                            {fname_label}
                                        </button>
                                    }
                                }).collect_view()}

                                <For
                                    each=move || guests.get()
                                    key=|g| g.clone()
                                    children=move |guest_name| {
                                        let gname = guest_name.clone();
                                        let gname_click = guest_name.clone();
                                        let gname_label = guest_name.clone();
                                        let is_selected = Memo::new(move |_| attending.get().contains(&gname));
                                        view! {
                                            <button
                                                type="button"
                                                class=move || if is_selected.get() { "chip selected" } else { "chip" }
                                                style="--chip-color: var(--accent);"
                                                aria-pressed=move || if is_selected.get() { "true" } else { "false" }
                                                attr:data-selected=move || is_selected.get().then_some("")
                                                on:click=move |_| {
                                                    attending.update(|set| {
                                                        if !set.remove(&gname_click) {
                                                            set.insert(gname_click.clone());
                                                        }
                                                    });
                                                }
                                            >
                                                {gname_label}
                                            </button>
                                        }
                                    }
                                />
                                <Show
                                    when=move || show_guest_input.get()
                                    fallback=move || view! {
                                        <button
                                            node_ref=add_guest_trigger_ref
                                            type="button"
                                            class="chip chip-add"
                                            aria-label="Add guest"
                                            title="Add guest"
                                            on:click=move |_| show_guest_input.set(true)
                                        >
                                            "+"
                                        </button>
                                    }
                                >
                                    <form class="chip chip-input-wrap" on:submit=add_guest>
                                        <label class="sr-only" for="guest-name-input">"Guest name"</label>
                                        <input
                                            node_ref=guest_input_ref
                                            id="guest-name-input"
                                            class="chip-input"
                                            type="text"
                                            placeholder="Guest name..."
                                            prop:value=move || guest_input.get()
                                            on:input=move |ev| guest_input.set(event_target_value(&ev))
                                            on:keydown=on_guest_input_keydown
                                            on:blur=move |_| {
                                                if guest_input.get_untracked().trim().is_empty() {
                                                    show_guest_input.set(false);
                                                }
                                            }
                                        />
                                    </form>
                                </Show>
                            </div>
                        </section>

                        <section class="panel" aria-labelledby="heading-complexity">
                            <h2 id="heading-complexity">"2. Complexity"</h2>
                            <div class="control-group">
                                <span class="control-label sr-only" id="label-complexity">"Complexity"</span>
                                <div
                                    class="pill-row"
                                    role="group"
                                    aria-labelledby="label-complexity"
                                >
                                    {[(Complexity::Light, "Light"), (Complexity::Medium, "Medium"), (Complexity::Heavy, "Heavy")].into_iter().map(|(val, label)| {
                                        let is_active = move || complexity_filter.get().contains(&val);
                                        view! {
                                            <button
                                                type="button"
                                                aria-pressed=move || if is_active() { "true" } else { "false" }
                                                attr:data-active=move || is_active().then_some("")
                                                class=move || if is_active() { "pill active" } else { "pill" }
                                                on:click=move |_| {
                                                    complexity_filter.update(|set| {
                                                        if !set.remove(&val) {
                                                            set.insert(val);
                                                        }
                                                    });
                                                }
                                            >{label}</button>
                                        }
                                    }).collect_view()}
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
                                            "No games match these filters. Try adjusting complexity or adding another friend's collection!"
                                        </div>
                                    }
                                >
                                    <div class="card-grid">
                                        <For
                                            each=move || matched_games.get()
                                            key=|m| {
                                                let owners = m.available_owners
                                                    .iter()
                                                    .map(|o| o.name.as_str())
                                                    .collect::<Vec<_>>()
                                                    .join(",");
                                                format!("{}-{}-{}", m.game.title, m.is_best_count, owners)
                                            }
                                            children=move |matched| view! { <MatchedGameCard matched=matched /> }
                                        />
                                    </div>
                                </Show>
                            </Show>
                        </section>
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

#[component]
fn MatchedGameCard(matched: MatchedGame) -> impl IntoView {
    let g = matched.game;
    let players_label = g.players_label();
    let playtime = g.playtime_label();
    let best_str = g
        .players_best
        .iter()
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(", ");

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
                <span class="tabular">{players_label}</span>
                <span aria-hidden="true">"•"</span>
                <span class="tabular">{playtime}</span>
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
                {matched.available_owners.into_iter().map(|owner| {
                    view! {
                        <span class="owner-pill" style=format!("--chip-color: {};", owner.color)>
                            {owner.name}
                        </span>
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
    let players = RwSignal::new("2-4".to_string());
    let best_players = RwSignal::new("3, 4".to_string());
    let min_playtime = RwSignal::new("30".to_string());
    let max_playtime = RwSignal::new("60".to_string());
    let complexity = RwSignal::new("medium".to_string());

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
        let p = players.get().trim().to_string();
        let min_t = min_playtime.get().trim().parse::<u16>().unwrap_or(30);
        let max_t = max_playtime.get().trim().parse::<u16>().unwrap_or(min_t);
        let best_list: Vec<String> = best_players
            .get()
            .split(',')
            .filter_map(|s| s.trim().parse::<u8>().ok())
            .map(|n| n.to_string())
            .collect();

        format!(
            "[[games]]\ntitle = \"{}\"\nplayers = \"{}\"\nplayers_best = [{}]\nplaytime = [{min_t}, {max_t}]\ncomplexity = \"{}\"\nowners = [\"{}\"]\n",
            escape_toml(&t),
            escape_toml(&p),
            best_list.join(", "),
            complexity.get(),
            escape_toml(&owner.get()),
        )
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

                    <label for="game-players">
                        "Players"
                        <input
                            id="game-players"
                            type="text"
                            placeholder="e.g. 2-6, 2, 4, or 2+"
                            prop:value=move || players.get()
                            on:input=move |ev| players.set(event_target_value(&ev))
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

                    <label for="game-min-playtime">
                        "Min Playtime (mins)"
                        <input
                            id="game-min-playtime"
                            type="number"
                            min="5"
                            prop:value=move || min_playtime.get()
                            on:input=move |ev| min_playtime.set(event_target_value(&ev))
                        />
                    </label>

                    <label for="game-max-playtime">
                        "Max Playtime (mins)"
                        <input
                            id="game-max-playtime"
                            type="number"
                            min="5"
                            prop:value=move || max_playtime.get()
                            on:input=move |ev| max_playtime.set(event_target_value(&ev))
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
    guests: Vec<String>,
}

fn parse_initial_url(lib: &Library) -> UrlState {
    let mut state = UrlState {
        attending: HashSet::new(),
        guests: Vec::new(),
    };
    let mut has_selection_param = false;
    if let Some(win) = web_sys::window() {
        if let Ok(search) = win.location().search() {
            let query = search.trim_start_matches('?');
            for pair in query.split('&') {
                if let Some((k, v)) = pair.split_once('=') {
                    match k {
                        "who" => {
                            has_selection_param = true;
                            for name in v.split(',') {
                                if lib.friend_by_name(name).is_some() {
                                    state.attending.insert(name.to_string());
                                }
                            }
                        }
                        "guests" => {
                            has_selection_param = true;
                            for raw in v.split(',') {
                                let name = raw.trim();
                                if !name.is_empty()
                                    && !state.guests.iter().any(|g| g.eq_ignore_ascii_case(name))
                                {
                                    state.guests.push(name.to_string());
                                    state.attending.insert(name.to_string());
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    if !has_selection_param {
        for f in &lib.friends {
            state.attending.insert(f.name.clone());
        }
    }
    state
}

fn build_share_url(who: &[String], guests: &[String]) -> String {
    let mut params = Vec::new();
    if !who.is_empty() {
        let mut sorted = who.to_vec();
        sorted.sort();
        params.push(format!("who={}", sorted.join(",")));
    }
    if !guests.is_empty() {
        let encoded: Vec<String> = guests.iter().map(|g| encode_uri(g)).collect();
        params.push(format!("guests={}", encoded.join(",")));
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
