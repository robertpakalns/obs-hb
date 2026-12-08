use std::{fs::create_dir_all, path::PathBuf, process::Command};

use crate::cli::Args;

pub fn process_file(file: &PathBuf, args: &Args) {
    if let Err(err) = create_dir_all(&args.out_dir) {
        eprintln!("Failed to create output directory: {err}");
        return;
    }

    let Some(filename) = file.file_name() else {
        eprintln!("Invalid file path: {}", file.display());
        return;
    };

    let filename = filename.to_string_lossy().into_owned();
    let out_path = args.out_dir.join(filename);

    match Command::new("HandBrakeCLI")
        .arg("-i")
        .arg(file)
        .arg("-o")
        .arg(out_path)
        .spawn()
    {
        Ok(_) => println!("ok"),
        Err(err) => eprintln!("{err}"),
    };

    println!("{args:?}");
}
