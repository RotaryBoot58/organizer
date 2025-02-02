from pathlib import Path, PosixPath
import filetype

path = PosixPath("/home/rotary/downloads")
file_list = []
images = ['images', 1]
videos = ['videos', 1]
audios = ['audios', 1]
documents = ['documents', 1]
random = ['random', 1]

def main():
    for entry in path.iterdir():
        if entry.is_file():
            file_list.append(entry.as_posix())

    for file in file_list:
        file_kind = filetype.guess(file)
        
        if file_kind is None:
            pass
        elif file_kind.extension in ("webm", "mp4", "mkv", "mov"):
            rename(file, file_kind.extension, videos)
        elif file_kind.extension in ("png", "jpg", "webp"):
            rename(file, file_kind.extension, images)
        elif file_kind.extension in ("opus", "mp3", "ogg"):
            rename(file, file_kind.extension, audios)
        elif file_kind.extension in ("odt", "docx", "pdf"):
            rename(file, file_kind.extension, documents)
        else:
            rename(file, file_kind.extension, random)

def rename(file, extension, file_category):
    destiny_dir = path / "organizer"
    file_name = "{}_{}.{}".format(file_category[1], Path(file).stem, extension)

    Path(file).rename(
        Path(destiny_dir / file_category[0] / file_name)
    )

    file_category[1] = file_category[1] + 1

if __name__ == "__main__":
    main()
