mod cli;
mod handbrake;
mod logger;
mod watch;

fn main() {
    if let Err(err) = logger::init_logging() {
        eprintln!("Failed to initialize logging: {err:?}");
        return;
    }

    let args = cli::Args::from_env();

    if let Ok(args) = args {
        for dir in &args.in_dirs {
            println!("Watching {dir:?}...");

            if let Err(err) = watch::watch_dir(dir, &args) {
                eprintln!("{err:?}");
            };
        }
    } else {
        eprintln!("err");
    }
}
