mod cli;

fn main() {
    let args = cli::Args::from_env();

    println!("{args:?}");
}
