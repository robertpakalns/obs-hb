#[cfg(target_os = "windows")]
use notify::event::ModifyKind;
#[cfg(target_os = "linux")]
use notify::event::{AccessKind, AccessMode};
use notify::{ErrorKind, EventKind, RecursiveMode, Watcher, recommended_watcher};
#[cfg(target_os = "windows")]
use std::{fs::OpenOptions, os::windows::fs::OpenOptionsExt};
use std::{path::Path, sync::mpsc};

use crate::{cli::Args, handbrake::process_file};

#[derive(Debug)]
pub enum WatchError {
    RecommendedWatcherFail,
    WatchFail,
    PathNotFound,
}

#[cfg(target_os = "windows")]
fn is_ready(path: &Path) -> bool {
    OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(path)
        .is_ok()
}

#[cfg(target_os = "linux")]
fn is_ready(_path: &Path) -> bool {
    true
}

#[cfg(target_os = "windows")]
fn is_relevant_event(kind: &EventKind) -> bool {
    *kind == EventKind::Modify(ModifyKind::Any)
}

#[cfg(target_os = "linux")]
fn is_relevant_event(kind: &EventKind) -> bool {
    // Logging other events would flood the log file on Linux
    *kind == EventKind::Access(AccessKind::Close(AccessMode::Write))
}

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
        match event {
            Ok(event) => process_event(event, args),
            Err(err) => log::error!("Watcher error: {err}"),
        }
    }

    Ok(())
}

fn process_event(event: notify::Event, args: &Args) {
    println!("{:?}", event.kind);

    if !is_relevant_event(&event.kind) {
        return;
    }

    for path in event.paths {
        if !path.is_file() {
            continue;
        }

        log::info!("{} was modified, trying to access...", path.display());

        match is_ready(&path) {
            true => {
                log::info!("{} is accessible, trying to process...", path.display());
                process_file(&path, args);
            }
            false => log::info!("{} is not accessible yet", path.display()),
        }
    }
}
