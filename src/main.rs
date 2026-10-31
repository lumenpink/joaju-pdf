use clap::Parser;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "joaju-pdf")]
#[command(about = "High-performance Typst to PDF compilation engine and CLI in Rust")]
#[command(version)]
struct Cli {
    /// Input Typst file (reads from stdin if omitted or '-')
    #[arg(short, long)]
    input: Option<PathBuf>,

    /// Output PDF file (writes to stdout if omitted or '-')
    #[arg(short, long)]
    output: Option<PathBuf>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let input_source = match cli.input {
        Some(ref path) if path.to_string_lossy() != "-" => fs::read_to_string(path)?,
        _ => {
            let mut buf = String::new();
            io::stdin().read_to_string(&mut buf)?;
            buf
        }
    };

    let pdf_bytes = joaju_pdf::compile_typst_to_pdf(&input_source).map_err(io::Error::other)?;

    match cli.output {
        Some(ref path) if path.to_string_lossy() != "-" => {
            fs::write(path, &pdf_bytes)?;
        }
        _ => {
            io::stdout().write_all(&pdf_bytes)?;
        }
    }

    Ok(())
}
