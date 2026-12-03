use std::path::PathBuf;

#[derive(Debug)]
pub struct Args {
    pub in_dirs: Vec<PathBuf>,
    pub out_dirs: Vec<PathBuf>,
    pub preset: &'static str, // Passed to HandBrake as is
}

impl Args {
    pub fn new() -> Self {
        let mut args = std::env::args().skip(1);

        let mut in_dirs: Vec<PathBuf> = Vec::with_capacity(1);
        let mut out_dirs: Vec<PathBuf> = Vec::with_capacity(1);

        let mut is_in_dir = false;
        let mut is_out_dir = false;

        while let Some(arg) = args.next() {
            match arg.as_str() {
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

        Self {
            in_dirs,
            out_dirs,
            preset: "my-preset",
        }
    }
}
