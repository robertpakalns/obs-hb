use std::{path::PathBuf, sync::mpsc};

use notify::{
    ErrorKind, EventKind, RecursiveMode, Watcher, event::CreateKind, recommended_watcher,
};

#[derive(Debug)]
pub enum WatchError {
    RecommendedWatcherFail,
    WatchFail,
    PathNotFound,
    EventFail,
}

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
            if event.kind == EventKind::Create(CreateKind::File) {
                for path in event.paths {
                    println!("file created: {path:?}");
                }
            }
        } else {
            // WatchError::EventFail
            // log
        }
    }

    Ok(())
}
