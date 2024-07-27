// extern crate file_format;

use std::fs::{read_dir, rename, DirEntry, ReadDir};
use inotify::{EventMask, WatchMask, Inotify};

struct DestDir{
    image_dir: String,
    video_dir: String,
    audio_dir: String,
    undefined_dir: String,
}

fn main()
{
    let mut inotify: Inotify = Inotify::init().expect("Failed to initialize inotify");

    let watch_dir: &str = "/home/rotary/Downloads/";

    inotify
        .watches().add(
            watch_dir,
            WatchMask::ALL_EVENTS
        ).expect("Failed to add inotify watch");

    println!("Watching current directory for activity");

    let mut buffer = [0u8; 4096];

    loop {
        let events = inotify.read_events_blocking(&mut buffer).expect("Failed to read inotify events");

        for event in events {
            match event.mask {
                EventMask::CREATE => {
                    let dir: ReadDir = read_dir(watch_dir).unwrap();
                    get_files(dir)
                },
                EventMask::CLOSE_NOWRITE => {
                    let dir: ReadDir = read_dir(watch_dir).unwrap();
                    get_files(dir)
                },
                EventMask::CLOSE_WRITE => {
                    let dir: ReadDir = read_dir(watch_dir).unwrap();
                    get_files(dir)
                },
                EventMask::DELETE => {
                    let dir: ReadDir = read_dir(watch_dir).unwrap();
                    get_files(dir)
                },
                EventMask::DELETE_SELF => {
                    let dir: ReadDir = read_dir(watch_dir).unwrap();
                    get_files(dir)
                },
                EventMask::MODIFY => {
                    let dir: ReadDir = read_dir(watch_dir).unwrap();
                    get_files(dir)
                },
                EventMask::MOVE_SELF => {
                    let dir: ReadDir = read_dir(watch_dir).unwrap();
                    get_files(dir)
                },
                EventMask::MOVED_FROM => {
                    let dir: ReadDir = read_dir(watch_dir).unwrap();
                    get_files(dir)
                },
                EventMask::MOVED_TO => {
                    let dir: ReadDir = read_dir(watch_dir).unwrap();
                    get_files(dir)
                },
                _ => {let null = 0;},
            }
        }
    }

    // watcher(watch_dir, inotify);
}

// fn watcher(watch_dir: &str, mut inotify: Inotify)
// {
//     inotify
//         .watches().add(
//             watch_dir,
//             WatchMask::ALL_EVENTS
//         ).expect("Failed to add inotify watch");

//     println!("Watching current directory for activity");

//     let mut buffer = [0u8; 4096];

//     loop {
//         let events = inotify.read_events_blocking(&mut buffer).expect("Failed to read inotify events");

//         for event in events {
//             match event.mask {
//                 EventMask::CREATE => {
//                     let dir: ReadDir = read_dir(watch_dir).unwrap();
//                     get_files(dir)
//                 },
//                 EventMask::CLOSE_NOWRITE => {
//                     let dir: ReadDir = read_dir(watch_dir).unwrap();
//                     get_files(dir)
//                 },
//                 EventMask::CLOSE_WRITE => {
//                     let dir: ReadDir = read_dir(watch_dir).unwrap();
//                     get_files(dir)
//                 },
//                 EventMask::DELETE => {
//                     let dir: ReadDir = read_dir(watch_dir).unwrap();
//                     get_files(dir)
//                 },
//                 EventMask::DELETE_SELF => {
//                     let dir: ReadDir = read_dir(watch_dir).unwrap();
//                     get_files(dir)
//                 },
//                 EventMask::MODIFY => {
//                     let dir: ReadDir = read_dir(watch_dir).unwrap();
//                     get_files(dir)
//                 },
//                 EventMask::MOVE_SELF => {
//                     let dir: ReadDir = read_dir(watch_dir).unwrap();
//                     get_files(dir)
//                 },
//                 EventMask::MOVED_FROM => {
//                     let dir: ReadDir = read_dir(watch_dir).unwrap();
//                     get_files(dir)
//                 },
//                 EventMask::MOVED_TO => {
//                     let dir: ReadDir = read_dir(watch_dir).unwrap();
//                     get_files(dir)
//                 },
//                 _ => println!("Error {:?}", event.name)
//             }
//         }
//     }
// }

fn get_files(dir: ReadDir)
{
    let mut files: Vec<DirEntry> = vec![];

    for file in dir {
        if file.as_ref().unwrap().path().is_file() {
            files.push(file.unwrap());
        }
    }

    organize(files);
}

fn organize(files: Vec<DirEntry>)
{
    let dest_dirs: DestDir = DestDir {
        image_dir: "/home/rotary/Templates/images/".to_owned(),
        video_dir: "/home/rotary/Templates/videos/".to_owned(),
        audio_dir: "/home/rotary/Templates/audio/".to_owned(),
        undefined_dir: "/home/rotary/Templates/undefined/".to_owned(),
    };

    for file in files {
        match file_format::FileFormat::from_file(file.path()).expect("Error getting file extension").extension() {
            // Image
            "png"|"webp"|"jpg"|"jpeg" => rename(
                file.path(), 
                dest_dirs.image_dir.to_string() + file.file_name().to_str().unwrap()
            ).expect("Error moving images"),

            // Gif
            "gif" => rename(
                file.path(), 
                "/home/rotary/Templates/gifs/".to_string() + file.file_name().to_str().unwrap()
            ).expect("Error moving gifs"),

            // Video
            "mp4"|"mkv"|"webm"|"mov"|"avi"|"mpeg"|"ebml" => rename(
                file.path(), 
                dest_dirs.video_dir.to_string() + file.file_name().to_str().unwrap()
            ).expect("Error moving videos"),

            // Audio
            "ogg"|"mp3"|"opus"|"wav" => rename(
                file.path(), 
                dest_dirs.audio_dir.to_string() + file.file_name().to_str().unwrap()
            ).expect("Error moving audios"),

            // Undefined
            _ => rename(
                file.path(), 
                dest_dirs.undefined_dir.to_string() + file.file_name().to_str().unwrap()
            ).expect("Error moving undefined files"),
        }
    }
}