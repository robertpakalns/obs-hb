use std::{env, fs, io::Write, path::PathBuf};

const APP_NAME: &str = "obs-hb";

#[derive(Debug)]
pub enum LogError {
    EnvGet,
    DirCreate,
    LogBuild,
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
fn log_file() -> Result<PathBuf, LogError> {}

pub fn init_logging() -> Result<(), LogError> {
    let log_file = log_file()?;

    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_file)
        .map_err(|_| LogError::LogInit)?;

    writeln!(file).map_err(|_| LogError::LogInit)?;

    let config = simple_log::LogConfigBuilder::builder()
        .path(log_file.to_string_lossy().into_owned())
        .size(10 * 1024 * 1024)
        .roll_count(5)
        .level("info")
        .map_err(|_| LogError::LogBuild)?
        .output_file()
        .build();

    simple_log::new(config).map_err(|_| LogError::LogInit)?;

    Ok(())
}
