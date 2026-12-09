use std::{env, fs, io::Write, path::PathBuf};

const APP_NAME: &str = "obs-hb";

#[derive(Debug)]
pub enum LogError {
    EnvGet,
    DirCreate,
    LogInit,
}

#[cfg(target_os = "windows")]
fn log_file() -> Result<PathBuf, LogError> {
    let local_app_data = env::var("LOCALAPPDATA").map_err(|_| LogError::EnvGet)?;
    let log_dir = PathBuf::from(local_app_data).join(APP_NAME);

    fs::create_dir_all(&log_dir).map_err(|_| LogError::DirCreate)?;

    let file_name = format!("{APP_NAME}.log");

    Ok(log_dir.join(file_name))
}

#[cfg(target_os = "linux")]
fn log_file() -> Result<PathBuf, LogError> {
    let state_dir = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))
        .ok_or(LogError::EnvGet)?;

    let log_dir = state_dir.join(APP_NAME);

    fs::create_dir_all(&log_dir).map_err(|_| LogError::DirCreate)?;

    let file_name = format!("{APP_NAME}.log");

    Ok(log_dir.join(file_name))
}

pub fn init_logging() -> Result<(), LogError> {
    let log_file = log_file()?;

    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_file)
        .map_err(|_| LogError::LogInit)?;

    writeln!(file).map_err(|_| LogError::LogInit)?;

    let config = simplelog::ConfigBuilder::new()
        .set_time_format_rfc3339()
        .build();

    simplelog::WriteLogger::init(simplelog::LevelFilter::Info, config, file)
        .map_err(|_| LogError::LogInit)?;

    Ok(())
}
