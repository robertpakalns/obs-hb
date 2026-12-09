use notify::{
    ErrorKind, EventKind, RecursiveMode, Watcher, event::ModifyKind, recommended_watcher,
};
use std::{fs::OpenOptions, os::windows::fs::OpenOptionsExt, path::Path, sync::mpsc};

use crate::{cli::Args, handbrake::process_file};

#[derive(Debug)]
pub enum WatchError {
    RecommendedWatcherFail,
    WatchFail,
    PathNotFound,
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

pub fn watch_dir(path: &Path, args: &Args) -> Result<(), WatchError> {
    let (tx, rx) = mpsc::channel::<notify::Result<notify::Event>>();

    let mut watcher = recommended_watcher(tx).map_err(|_| WatchError::RecommendedWatcherFail)?;

    watcher
        .watch(path, RecursiveMode::NonRecursive)
        .map_err(|err| match err.kind {
            ErrorKind::PathNotFound => WatchError::PathNotFound,
            _ => WatchError::WatchFail,
        })?;

    for event in rx {
        if let Ok(event) = event {
            process_event(event, args);
        } else {
            // log
        }
    }

    Ok(())
}

fn process_event(event: notify::Event, args: &Args) {
    if let EventKind::Modify(ModifyKind::Any) = event.kind {
        for path in event.paths {
            log::info!("{path:?} modified, trying to access...");

            if !path.is_file() {
                continue;
            }

            match is_free(&path) {
                Ok(is_free) => {
                    if is_free {
                        log::info!("{path:?} is accessible, trying to process...");
                        process_file(&path, args);
                    } else {
                        log::info!("{path:?} is not accessible yet");
                    }
                }
                Err(_) => log::info!("{path:?} is not accessible yet"),
            }
        }
    }
}
