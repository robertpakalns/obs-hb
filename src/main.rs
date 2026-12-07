mod cli;
mod watch;

fn main() {
    let args = cli::Args::from_env();

    if let Ok(args) = args {
        for dir in args.in_dirs {
            println!("watching {dir:?}...");

            if let Err(err) = watch::watch_dir(dir) {
                eprintln!("{err:?}");
            };
        }
    } else {
        eprintln!("err");
    }
}
