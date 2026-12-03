use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub enum CliError {
    HelpInterrupted,
    MultipleOutDirs,
    NoOutDir,
    NoInDirs,
}

#[derive(Debug, PartialEq)]
pub struct Args {
    pub in_dirs: Vec<PathBuf>,
    pub out_dir: PathBuf,
    pub preset: &'static str, // Passed to HandBrake as is
}

impl Args {
    pub fn from_env() -> Result<Self, CliError> {
        let args = std::env::args().skip(1);

        Self::parse(args)
    }

    pub fn from_str(str: &str) -> Result<Self, CliError> {
        let args: Vec<String> = str.split_whitespace().map(String::from).collect();

        Self::parse(args.into_iter())
    }

    fn parse<I: Iterator<Item = String> + ExactSizeIterator>(args: I) -> Result<Self, CliError> {
        let args = args.into_iter();

        let mut in_dirs: Vec<PathBuf> = Vec::with_capacity(1);
        let mut out_dir: PathBuf = PathBuf::new();

        let mut in_dirs_count = 0;
        let mut out_dirs_count = 0;

        let mut is_in_dir = false;
        let mut is_out_dir = false;

        if args.len() == 0 {
            print_help();
            return Err(CliError::HelpInterrupted);
        }

        for arg in args {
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
                        in_dirs_count += 1;
                    } else if is_out_dir {
                        out_dir = arg.into();
                        out_dirs_count += 1;
                    }
                }
            }
        }

        if in_dirs_count == 0 {
            return Err(CliError::NoInDirs);
        }

        if out_dirs_count == 0 {
            return Err(CliError::NoOutDir);
        }

        if out_dirs_count > 1 {
            return Err(CliError::MultipleOutDirs);
        }

        Ok(Self {
            in_dirs,
            out_dir,
            preset: "my-preset",
        })
    }
}

fn print_help() {
    println!(
        r#"Usage:
obs-hb -i <PATH(S)> -o <PATH> -p <PRESET>

-h --help This message
-i        Input directory(ies), whitespace-separated
-o        Output directory
-p        HandBrakeCLI preset
        "#
    );
}

#[cfg(test)]
mod tests {
    use super::{Args, CliError};

    #[test]
    fn test_no_args() {
        let args = Args::from_str("");
        assert_eq!(args, Err(CliError::HelpInterrupted))
    }

    #[test]
    fn test_no_in_dirs() {
        let args = Args::from_str("-o out");
        assert_eq!(args, Err(CliError::NoInDirs))
    }

    #[test]
    fn test_no_out_dir() {
        let args = Args::from_str("-i in");
        assert_eq!(args, Err(CliError::NoOutDir))
    }

    #[test]
    fn test_multiple_out_dirs() {
        let args = Args::from_str("-i in1 in 2 -o out1 out2");
        assert_eq!(args, Err(CliError::MultipleOutDirs));

        let args = Args::from_str("-i in1 in 2 -o out1 -o out2");
        assert_eq!(args, Err(CliError::MultipleOutDirs));

        let args = Args::from_str("-i in1 -o out1 -i in2 -o out2");
        assert_eq!(args, Err(CliError::MultipleOutDirs));
    }

    #[test]
    fn test_valid_args() {
        let args = Args::from_str("-i in1 -o out -i in2");
        assert_eq!(
            args,
            Ok(Args {
                in_dirs: vec!["in1".into(), "in2".into()],
                out_dir: "out".into(),
                preset: "my-preset"
            })
        )
    }
}
