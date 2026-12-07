use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub enum CliError {
    HelpInterrupted,
    MultipleOutDirs,
    NoOutDir,
    NoInDirs,
    NoPreset,
    MultiplePresets,
    MultiplePresetImports,
}

enum NextToken {
    InDir,
    OutDir,
    Preset,
    PresetImport,
}

#[derive(Debug, PartialEq)]
pub struct Args {
    pub in_dirs: Vec<PathBuf>,
    pub out_dir: PathBuf,
    pub preset: String, // Passed to HandBrake as is
    pub preset_import: Option<PathBuf>,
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
        let mut preset = String::with_capacity(30);
        let mut preset_import: Option<PathBuf> = None;

        let mut in_dirs_count = 0;
        let mut out_dirs_count = 0;
        let mut preset_count = 0;
        let mut preset_import_count = 0;

        let mut next_token = NextToken::InDir;

        if args.len() == 0 {
            print_help();
            return Err(CliError::HelpInterrupted);
        }

        for arg in args {
            match arg.as_str() {
                "-h" | "--help" => {
                    print_help();
                    return Err(CliError::HelpInterrupted);
                }
                "-i" | "--input" => next_token = NextToken::InDir,
                "-o" | "--output" => next_token = NextToken::OutDir,
                "-p" | "--preset" => next_token = NextToken::Preset,
                "-w" | "--with-preset" => next_token = NextToken::PresetImport,
                _ => match next_token {
                    NextToken::InDir => {
                        in_dirs.push(arg.into());
                        in_dirs_count += 1;
                    }
                    NextToken::OutDir => {
                        out_dir = arg.into();
                        out_dirs_count += 1;
                    }
                    NextToken::Preset => {
                        preset = arg.into();
                        preset_count += 1;
                    }
                    NextToken::PresetImport => {
                        preset_import = Some(arg.into());
                        preset_import_count += 1;
                    }
                },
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

        if preset_count == 0 {
            return Err(CliError::NoPreset);
        }

        if preset_count > 1 {
            return Err(CliError::MultiplePresets);
        }

        if preset_import_count > 1 {
            return Err(CliError::MultiplePresetImports);
        }

        Ok(Self {
            in_dirs,
            out_dir,
            preset,
            preset_import,
        })
    }
}

fn print_help() {
    println!(
        r#"Usage:
obs-hb <PATH(S)> -o <PATH> -p <PRESET>

-h --help         This message
-i --input        Input directory(ies), whitespace-separated
-o --output       Output directory
-p --preset       HandBrakeCLI preset
-w --with-preset  HandBrakeCLI preset import file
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
        assert_eq!(args, Err(CliError::NoInDirs));

        let args = Args::from_str("--output out");
        assert_eq!(args, Err(CliError::NoInDirs));
    }

    #[test]
    fn test_no_out_dir() {
        let args = Args::from_str("-i in");
        assert_eq!(args, Err(CliError::NoOutDir));

        let args = Args::from_str("--input in");
        assert_eq!(args, Err(CliError::NoOutDir));
    }

    #[test]
    fn test_multiple_out_dirs() {
        let args = Args::from_str("-i in 2 -o out1 out2");
        assert_eq!(args, Err(CliError::MultipleOutDirs));

        let args = Args::from_str("-i in 2 -o out1 -o out2");
        assert_eq!(args, Err(CliError::MultipleOutDirs));

        let args = Args::from_str("-i in1 -o out1 -i in2 -o out2");
        assert_eq!(args, Err(CliError::MultipleOutDirs));

        let args = Args::from_str("-i in1 -o out1 -i in2 --output out2");
        assert_eq!(args, Err(CliError::MultipleOutDirs));
    }

    #[test]
    fn test_no_preset() {
        let args = Args::from_str("-i in -o out");
        assert_eq!(args, Err(CliError::NoPreset))
    }

    #[test]
    fn test_multiple_presets() {
        let args = Args::from_str("-i in 2 -o out -p preset 1 preset2");
        assert_eq!(args, Err(CliError::MultiplePresets));

        let args = Args::from_str("-i in 2 -o out -p preset1 -p preset2");
        assert_eq!(args, Err(CliError::MultiplePresets));

        let args = Args::from_str("-i in 2 -p preset1 -o out -p preset2");
        assert_eq!(args, Err(CliError::MultiplePresets));

        let args = Args::from_str("-i in 2 -p preset1 -o out --preset preset2");
        assert_eq!(args, Err(CliError::MultiplePresets));
    }

    #[test]
    fn test_valid_args() {
        let expected = Ok(Args {
            in_dirs: vec!["in1".into(), "in2".into()],
            out_dir: "out".into(),
            preset: "my-preset".into(),
            preset_import: None,
        });

        let args = Args::from_str("-i in1 -o out -i in2 -p my-preset");
        assert_eq!(args, expected);

        let args = Args::from_str("in1 -o out -i in2 -p my-preset");
        assert_eq!(args, expected);

        let args = Args::from_str("in1 in2 -o out -p my-preset");
        assert_eq!(args, expected);

        let expected = Ok(Args {
            in_dirs: vec!["in1".into(), "in2".into()],
            out_dir: "out".into(),
            preset: "my-preset".into(),
            preset_import: Some("my-preset.json".into()),
        });

        let args = Args::from_str("-i in1 -o out -i in2 -p my-preset -w my-preset.json");
        assert_eq!(args, expected);

        let args = Args::from_str(
            "-i in1 --output out --input in2 --preset my-preset --with-preset my-preset.json",
        );
        assert_eq!(args, expected);
    }
}
