mod cli;

fn main() {
    let args = cli::Args::new();

    println!("{args:?}");
}
