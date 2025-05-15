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
    
    # Grab only files then check for its type and organize them accordingly
    for entry in directory.iterdir():
        if not entry.is_file():
            continue
        
        file_kind = filetype.guess(entry)

        if file_kind is None:
            # logging.warn("Could not determine type of " + entry + ". Skipping it")
            pass
        elif file_kind.extension in ("webm", "mp4", "mkv", "mov"):
            organize(entry, file_kind.extension, "videos")
        elif file_kind.extension in ("png", "jpg", "webp"):
            organize(entry, file_kind.extension, "images")
        elif file_kind.extension in ("odt", "docx", "pdf"):
            organize(entry, file_kind.extension, "documents")
        else:
            organize(entry, file_kind.extension, "random")

# Organizze the files and do its magic
def organize(file, extension, kind):
    destiny_directory = None
    counter = 0
    file_name = None

    # Set where to store the files and how to name them accordingly to config file
    if organize_locally == False:
        pass
    else:
        destiny_directory = Path(file).parent / kind

    if preserve_file_name == True:
        file_name = "{}.{}".format(Path(file).stem, extension)

    # Check if the destiny directory exists    
    if not destiny_directory.exists:
        os.makedirs(destiny_directory)

    # Check if there is already a file with the new name
    while True:
        file_name = "{}.{}".format(counter, extension)
        tmp = destiny_directory / file_name

        # NOTE: for some reason using Pathlib exist() method shows that the file exists even thought that is not true so im using the os library until that behavior is fixed 
        if os.path.exists(tmp):
            counter += 1
        else:
            Path(file).rename(tmp)
            break

if __name__ == "__main__":
    main()
