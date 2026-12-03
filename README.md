# VIDEO COMPRESSION AUTOMATION

Command-line utility that monitors a directory or directories for completes video recordings and automatically passes them through `HandBrakeCLI`.

## Why

OBS produces big video files which are difficult to share. HandBrake is a video compresser which reduces the video size without visible quality change. The proposed utility will automate the process of compressing those videos.

## How

1. Watch the user-defined directories in which OBS writes videos
2. Wait until OBS finishes writing the file

- OBS locks the file during the recording
- The file system sends `FILE CREATE` or `FILE UPDATE` events
- The utility listens to those events within the directory
- When the utility attempts to open the file, the file system rejects it
- It means that the file is not yet ready to be post-processed
- Repeat until the utility opens the file

3. Pass the file through `HandBrakeCLI`

- Choose or create a custom HandBrake preset
- Add the file to the processing queue
- The queue sequentially processes files using the chosen preset
- Write the file to the user-define out directory (ensure tge name won't collide with existing files)
- Keep the original file

CLI commands
`obs-comp -i <in-dir1, in-dir2...> -o <out-dir> -p <HandBrake preset>`

## Tech Stack

- Language: Rust
- Crates:
  - `notify` (listen to filesystem events)
  - `log` + `simple-log` (logs)

## Logs

The utility will record what it has done with the files, for example:

- Initializing the program with input and output directories...
- New file detected. Watching...
- File opened. Processing...
- File processed

It will include enough information about the video files. It will also log any encountered error.

It will create only one file at `%LOCALAPPDATA%/obs-comp` (Windows).
