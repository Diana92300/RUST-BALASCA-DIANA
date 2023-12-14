use clap::Parser;
use std::{fs, io, process};

#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Args {
    #[clap(short, long)]
    input: Option<String>,

    #[clap(short, long)]
    output: Option<String>,
}

fn main() {
    let args = Args::parse();

    print_os_info();

    match (args.input, args.output) {
        (Some(input_path), Some(output_path)) => {
            process_file(&input_path, &output_path);
        }
        _ => {
            read_and_encode_stdin();
        }
    }
}

fn print_os_info() {
    println!("Encoder, version {}", env!("CARGO_PKG_VERSION"));
    #[cfg(target_os = "windows")]
    println!("Built for Windows");
    #[cfg(target_os = "linux")]
    println!("Built for Linux");
    #[cfg(target_os = "macos")]
    println!("Built for macOS");
}

fn process_file(input_path: &str, output_path: &str) {
    let data = fs::read(input_path).unwrap_or_else(|_| {
        eprintln!("Failed to read input file: {}", input_path);
        process::exit(1);
    });
    let encoded = base64::encode(&data);
    fs::write(output_path, encoded).unwrap_or_else(|_| {
        eprintln!("Failed to write output file: {}", output_path);
        process::exit(1);
    });
}

fn read_and_encode_stdin() {
    let mut buffer = String::new();
    println!("Enter text to encode:");
    io::stdin().read_line(&mut buffer).unwrap_or_else(|_| {
        eprintln!("Failed to read from stdin");
        process::exit(1);
    });
    let encoded = base64::encode(buffer.trim().as_bytes());
    println!("Encoded: {}", encoded);
}
