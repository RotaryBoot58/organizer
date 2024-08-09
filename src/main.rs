use std::fs::{DirEntry, ReadDir, rename, read_dir};
use std::path::PathBuf;

mod config;
use config::Config;
use inotify::{
    Inotify,
    Events,
    WatchMask,
    EventMask
};


// let dir: ReadDir = read_dir(config.directory).unwrap();

fn get_files(dir: PathBuf) -> Vec<DirEntry>
{
    // Read the given directory
    let dir: ReadDir = read_dir(&dir).expect("Failed to read directory");

    // Empty array/vec of files
    let mut file_list: Vec<DirEntry> = Vec::new();

    // Get every file in given dir and pushes it to file_list
    for file in dir {
        if file.as_ref().unwrap().metadata().unwrap().is_file() {
            file_list.push(
                file.unwrap()
            );
        }
    };

    // Return the array/vec of files
    file_list
}

fn main()
{
    // Load config
    let config = &Config::load().unwrap();

    // Start inotify instance
    let mut inotify: Inotify = Inotify::init().expect("Failed to initialize inotify");

    // Add a inotify watch instance
    inotify.watches().add(
        config.directory.to_path_buf(),
        WatchMask::ALL_EVENTS
    ).expect("Failed to add inotify watch");

    let mut buffer = [0u8; 4096];

    loop {
        let events: Events = inotify.read_events_blocking(&mut buffer).expect("Failed to read inotify events");
        for event in events {
            match event.mask {
                EventMask::CREATE|EventMask::DELETE|EventMask::MODIFY|EventMask::MOVED_FROM|EventMask::MOVED_TO => {
                    get_files(config.directory.to_path_buf());
                },
                _ => {let _null = 0;},
            }
        }
    }
}