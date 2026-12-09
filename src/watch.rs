use notify::{
    ErrorKind, EventKind, RecursiveMode, Watcher, event::ModifyKind, recommended_watcher,
};
#[cfg(target_os = "windows")]
use std::os::windows::fs::OpenOptionsExt;
use std::{fs::OpenOptions, path::Path, sync::mpsc};

use crate::{cli::Args, handbrake::process_file};

#[derive(Debug)]
pub enum WatchError {
    RecommendedWatcherFail,
    WatchFail,
    PathNotFound,
}

#[cfg(target_os = "windows")]
fn is_free(path: &Path) -> std::io::Result<()> {
    OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(path)
        .map(|_| ())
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
            if !path.is_file() {
                continue;
            }

            log::info!("{} was modified, trying to access...", path.display());

            match is_free(&path) {
                Ok(()) => {
                    log::info!("{} is accessible, trying to process...", path.display());
                    process_file(&path, args);
                }
                Err(_) => log::info!("{} is not accessible yet", path.display()),
            }
        }
    }
}
