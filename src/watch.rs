use notify::{
    ErrorKind, EventKind, RecursiveMode, Watcher,
    event::{CreateKind, ModifyKind},
    recommended_watcher,
};
use std::{path::PathBuf, sync::mpsc};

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
        println!("{event:?}");

        if let Ok(event) = event {
            match event.kind {
                EventKind::Create(CreateKind::File) => {
                    for path in event.paths {
                        println!("file created: {path:?}");
                    }
                }
                EventKind::Modify(ModifyKind::Any) => {
                    for path in event.paths {
                        println!("file modified: {path:?}. trying to access...");
                    }
                }
                _ => {}
            }
        } else {
            // WatchError::EventFail
            // log
        }
    }

    Ok(())
}
