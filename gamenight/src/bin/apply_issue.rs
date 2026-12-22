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
