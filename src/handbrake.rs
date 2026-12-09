use std::{
    fs::create_dir_all,
    path::PathBuf,
    process::{Command, Stdio},
};

use crate::cli::Args;

pub fn process_file(file: &PathBuf, args: &Args) {
    if let Err(err) = create_dir_all(&args.out_dir) {
        log::error!("Failed to create output directory: {err}");
        return;
    }

    let Some(filename) = file.file_name() else {
        log::error!("Invalid file path: {}", file.display());
        return;
    };

    let filename = filename.to_string_lossy().into_owned();
    let out_path = args.out_dir.join(filename);

    let mut cmd = Command::new("HandBrakeCLI");
    cmd.arg("-i").arg(file).arg("-o").arg(&out_path);

    if let Some(preset) = &args.preset {
        cmd.arg("--preset").arg(preset);
    }

    // Passing preset import without a preset will do nothing
    if let Some(preset_import) = &args.preset_import {
        cmd.arg("--preset-import-file").arg(preset_import);
    }

    match cmd.stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
        Ok(_) => log::info!(
            "{} was processed successfully: {}",
            file.display(),
            out_path.display()
        ),
        Err(err) => log::error!("Error while running HandBrakeCLI: {err}"),
    };
}
