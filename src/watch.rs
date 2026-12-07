use notify::{
    ErrorKind, EventKind, RecursiveMode, Watcher,
    event::{CreateKind, ModifyKind},
    recommended_watcher,
};
use std::{
    fs::OpenOptions,
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc,
};

#[derive(Debug)]
pub enum WatchError {
    RecommendedWatcherFail,
    WatchFail,
    PathNotFound,
    EventFail,
}

const ERROR_SHARING_VIOLATION: i32 = 32;
const ERROR_LOCK_VIOLATION: i32 = 33;

#[cfg(target_os = "windows")]
fn is_free(path: &Path) -> std::io::Result<bool> {
    match OpenOptions::new().read(true).share_mode(0).open(path) {
        Ok(_) => Ok(true),
        Err(e) => match e.raw_os_error() {
            Some(ERROR_SHARING_VIOLATION) | Some(ERROR_LOCK_VIOLATION) => Ok(false),
            _ => Err(e),
        },
    }
}

#[cfg(target_os = "linux")]
fn is_free(path: &Path) -> std::io::Result<bool> {}

pub fn watch_dir(path: PathBuf) -> Result<(), WatchError> {
    let (tx, rx) = mpsc::channel::<notify::Result<notify::Event>>();

    let mut watcher = recommended_watcher(tx).map_err(|_| WatchError::RecommendedWatcherFail)?;

    watcher
        .watch(&path, RecursiveMode::NonRecursive)
        .map_err(|err| match err.kind {
            ErrorKind::PathNotFound => WatchError::PathNotFound,
            _ => WatchError::WatchFail,
        })?;

    for event in rx {
        if let Ok(event) = event {
            process_event(event);
        } else {
            // WatchError::EventFail
            // log
        }
    }

    Ok(())
}

fn process_event(event: notify::Event) {
    match event.kind {
        EventKind::Create(CreateKind::File) => {
            for path in event.paths {
                println!("file created: {path:?}");
            }
        }
        EventKind::Modify(ModifyKind::Any) => {
            for path in event.paths {
                // log "file modified; trying to access..."

                match is_free(&path) {
                    Ok(is_free) => {
                        if is_free == true {
                            // log "file is accessible"
                            println!("it's free!");

                            // process_file(&path);
                        } else {
                            // log "file is not accessible yet"
                        }
                    }
                    Err(err) => {
                        eprintln!("{err}");
                    }
                }
            }
        }
        _ => {}
    }
}

// fn process_file(in_path: &Path, out_path: &Path, preset: String) {
//     Command::new("where").arg("HandBrakeCLI").spawn().unwrap();
// }
