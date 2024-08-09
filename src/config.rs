use std::fs::read_to_string;
use std::io::Error;
use std::path::PathBuf;
use xdg::BaseDirectories;
use toml::from_str;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
#[allow(non_camel_case_types)]
pub enum Naming {
    mixed,
    numbers,
    letters,
    lowercase,
    uppercase,
}

#[derive(Debug, Deserialize)]
pub struct Config {
    pub directory: Option<PathBuf>,
    pub naming: Naming,
}

impl Config {
    pub fn load() -> Result<Config, Error>
    {
        // Get XDG base directories
        let xdg: BaseDirectories = BaseDirectories::new().expect("Failed to get XDG base directories");

        // Get config file
        let config_file: PathBuf = xdg.get_config_file("organizer/organizer.toml");

        // Read config file
        let config_file_content: String = read_to_string(config_file).expect("Failed to read config file");
        
        // Parse config file
        let config = from_str(&config_file_content).unwrap();

        //Return config file
        Ok(config)
    }
}