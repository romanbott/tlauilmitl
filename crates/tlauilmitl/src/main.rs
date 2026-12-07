mod cli;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let options = match cli::parse_options(&args) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("error: {message}");
            std::process::exit(1);
        }
    };

    if let Err(message) = cli::run(&options) {
        eprintln!("error: {message}");
        std::process::exit(1);
    }
}
