use std::process::Command;

use crate::cli::Args;

pub fn process_file(args: &Args) {
    // Command::new("where").arg("HandBrakeCLI").spawn().unwrap();

    println!("{args:?}");
}
