import os
import re
import logging
import toml
import filetype
from pathlib import PosixPath, Path

# Config parameters
directories = []
preserve_file_name = False
organize_locally = True

# Organizing purposes
images = []
videos = []
documents = []
random = []

def main():
    # Retrieve user config directory
    xdg_config_dir = os.environ.get("XDG_CONFIG_HOME")

    if xdg_config_dir == None:
        logging.exception("Could not find user config directory. is XDG_CONFIG_HOME variable set?")
    
    # Get config file
    try:
        config_file = open(xdg_config_dir + "/organizer.toml")
    except:
        logging.exception("Config file not found")

    # Read config file parse its parameters
    config = toml.load(config_file)

    global directories
    global preserve_file_name
    global organize_locally

    directories = []

    for path in config['directories']:
        directory = PosixPath(path)

        if directory.exists():
            directories.append(directory)
        else:
            print(path + " is not a directory or could not be identified as one")

    if not directories:
        logging.exception("No directories found")

    preserve_file_name = config['preserve_file_name']
    organize_locally = config['organize_locally']

    config_file.close()

    # Start scanning for files and do its thing
    for directory in directories:
        separate_files(directory)

def separate_files(directory):
    global images
    global videos
    global documents
    global random

    for entry in directory.iterdir():
        if not entry.is_file():
            continue
        
        file_kind = filetype.guess(entry)

        if file_kind is None:
            logging.warn("Could not determine type of " + entry)
            pass
        elif file_kind.extension in ("webm", "mp4", "mkv", "mov"):
            organize(entry, file_kind.extension, "videos")
        elif file_kind.extension in ("png", "jpg", "webp"):
            organize(entry, file_kind.extension, "images")
        elif file_kind.extension in ("odt", "docx", "pdf"):
            organize(entry, file_kind.extension, "documents")
        else:
            organize(entry, file_kind.extension, "random")

def organize(file, extension, kind):
    working_dir = Path(file).parent
    destiny_dir = None
    file_name = None
    counter = 0

    if organize_locally == False:
        pass
    else:
        destiny_dir = working_dir / kind

    if not destiny_dir.exists:
        os.makedirs(destiny_dir)

    if preserve_file_name == True:
        file_name = "{}.{}".format(Path(file).stem, extension)
    else:
        file_name = "{}.{}".format(Path(file).stem, extension)

    Path(file).rename(destiny_dir / file_name)

if __name__ == "__main__":
    main()
