use std::fs::{read_dir, DirEntry, ReadDir, rename};
use file_format::FileFormat;

struct DestDir{
    image_dir: String,
    video_dir: String,
    audio_dir: String,
    undefined_dir: String,
}

fn main() {
    let dir: ReadDir = read_dir("/home/rotary/Downloads").unwrap();

    get_files(dir);
}

fn get_files(dir: ReadDir) {
    let mut files: Vec<DirEntry> = vec![];

    for file in dir {
        if file.as_ref().unwrap().path().is_file() {
            files.push(file.unwrap());
        }
    }

    organize(files);
}

fn organize(files: Vec<DirEntry>) {
    let dest_dirs: DestDir = DestDir {
        image_dir: "/home/rotary/Templates/images/".to_owned(),
        video_dir: "/home/rotary/Templates/videos/".to_owned(),
        audio_dir: "/home/rotary/Templates/audio/".to_owned(),
        undefined_dir: "/home/rotary/Templates/undefined/".to_owned(),
    };

    for file in files {
        match FileFormat::from_file(file.path()).expect("Error getting file extension").extension() {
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