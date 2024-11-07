from pathlib import Path, PosixPath
import filetype

class Organizer:
    def __init__(self, path):
        self.path = PosixPath(path)
        self.file_list = []
        self.images = []
        self.videos = []
        self.audios = []
        self.documents = []
        self.random = []
        self.video_format = ["webm", "mp4", "mkv", "mov"]

        Path(self.path / "organizer").mkdir(parents=True, exist_ok=True)
        Path(self.path / "organizer" / "images").mkdir(parents=True, exist_ok=True)
        Path(self.path / "organizer" / "videos").mkdir(parents=True, exist_ok=True)
        Path(self.path / "organizer" / "audios").mkdir(parents=True, exist_ok=True)
        Path(self.path / "organizer" / "documents").mkdir(parents=True, exist_ok=True)
        Path(self.path / "organizer" / "random").mkdir(parents=True, exist_ok=True)

    def get_files(self):
        for file in self.path.iterdir():
            if file.is_file():
                self.file_list.append(file.as_posix())

    def separate_files(self):
        for file in self.file_list:
            kind = filetype.guess(file)
            if kind == None:
                self.random.append(file)
            elif kind.extension in ("webm", "mp4", "mkv", "mov"):
                self.videos.append(file)
            elif kind.extension in ("png", "jpg", "webp"):
                self.images.append(file)
            elif kind.extension in ("opus", "mp3", "ogg"):
                self.audios.append(file)
            elif kind.extension in ("odt", "docx", "pdf"):
                self.documents.append(file)
            else:
                self.random.append(file)

    def organize(self):
        number = 1
        # PatPath(self.path / "videos" / str(number)).with_suffix("." + kind)
        # )h(self.random[22]).rename(            

        for file in self.audios:
            kind = filetype.guess(file).extension
            Path(file).rename(
                Path(self.path / "organizer" / "audios" / str(number)).with_suffix("." + kind)
            )
            number = number + 1

        for file in self.documents:
            kind = filetype.guess(file).extension
            Path(file).rename(
                Path(self.path / "organizer" / "documents" / str(number)).with_suffix("." + kind)
            )
            number = number + 1
        
        for file in self.images:
            kind = filetype.guess(file).extension
            Path(file).rename(
                Path(self.path / "organizer" / "images" / str(number)).with_suffix("." + kind)
            )
            number = number + 1

        for file in self.random:
            kind = filetype.guess(file).extension
            Path(file).rename(
                Path(self.path / "organizer" / "random" / str(number)).with_suffix("." + kind)
            )
            number = number + 1

        for file in self.videos:
            kind = filetype.guess(file).extension
            Path(file).rename(
                Path(self.path / "organizer" / "videos" / str(number)).with_suffix("." + kind)
            )
            number = number + 1

p1 = Organizer("/home/rotary/Documents/")
p1.get_files()
p1.separate_files()
p1.organize()