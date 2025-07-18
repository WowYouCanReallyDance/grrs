use clap::Parser;

/// Search for a pattern in a file and display the lines that contain it.
#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// The pattern to look for
    #[arg(short, long)]
    pattern: String,
    /// The path to the file to read
    #[arg(short = 'd', long)]
    path: std::path::PathBuf,
}

fn main() {
    let args = Cli::parse();

    match std::fs::read_to_string(&args.path) {
        Ok(content) => {
            content
                .lines()
                .filter(|&line| line.contains(&args.pattern))
                .for_each(|line| println!("{}", line));
        }
        Err(e) => {
            eprintln!("ERROR: Can not read file: {} {}", args.path.display(), e)
        }
    }
}
