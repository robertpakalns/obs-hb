use std::path::PathBuf;

#[derive(Debug)]
pub enum CliError {
    HelpInterrupted,
}

#[derive(Debug)]
pub struct Args {
    pub in_dirs: Vec<PathBuf>,
    pub out_dirs: Vec<PathBuf>,
    pub preset: &'static str, // Passed to HandBrake as is
}

impl Args {
    pub fn new() -> Result<Self, CliError> {
        let mut args = std::env::args().skip(1);

        let mut in_dirs: Vec<PathBuf> = Vec::with_capacity(1);
        let mut out_dirs: Vec<PathBuf> = Vec::with_capacity(1);

        let mut is_in_dir = false;
        let mut is_out_dir = false;

        if args.len() == 0 {
            print_help();
            return Err(CliError::HelpInterrupted);
        }

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-h" => {
                    print_help();
                    return Err(CliError::HelpInterrupted);
                }
                "-i" => {
                    is_in_dir = true;
                    is_out_dir = false;
                }
                "-o" => {
                    is_out_dir = true;
                    is_in_dir = false
                }
                _ => {
                    if is_in_dir {
                        in_dirs.push(arg.into());
                    } else if is_out_dir {
                        out_dirs.push(arg.into());
                    }
                }
            }
        }

        Ok(Self {
            in_dirs,
            out_dirs,
            preset: "my-preset",
        })
    }
}

fn print_help() {
    println!(
        r#"Usage:
obs-hb -i <PATH> -o <PATH> -p <PRESET>

-h --help This page
-i        Input directory(ies), whitespace-separated
-o        Output directory
-p        HandBrakeCLI preset
        "#
    );
}
