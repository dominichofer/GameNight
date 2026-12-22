pub mod matcher;
pub mod models;

pub const RAW_LIBRARY_TOML: &str = include_str!("../data/library.toml");

pub fn load_embedded_library() -> models::Library {
    models::Library::from_toml(RAW_LIBRARY_TOML).expect("embedded data/library.toml must be valid")
}
