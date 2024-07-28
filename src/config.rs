use std::{fs::read_to_string, path::PathBuf};
use xdg::BaseDirectories;
use toml::from_str;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    directory: String,
}

pub fn get_config() -> String
{
    let config_file: PathBuf = BaseDirectories::with_prefix("").expect("Failed to get config file").get_config_file("organizer.toml");

    let toml_str: String = read_to_string(config_file).expect("Failed to read config file");

    let config: Config = from_str(&toml_str).expect("Failed to deserialize config file");

    return config.directory;
}