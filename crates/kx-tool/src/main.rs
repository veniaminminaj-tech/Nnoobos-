use kolibrix_kernel_core::KexHeader;
use std::{env, fs, process};

fn main() {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("inspect-kex") => {
            let Some(path) = args.next() else {
                eprintln!("Usage: kx-tool inspect-kex <file.KEX>");
                process::exit(2);
            };
            if args.next().is_some() {
                eprintln!("Too many arguments.");
                process::exit(2);
            }
            let bytes = fs::read(&path).unwrap_or_else(|error| {
                eprintln!("Cannot read {path}: {error}");
                process::exit(1);
            });
            match KexHeader::parse(&bytes) {
                Ok(header) => {
                    println!("MENUET01 executable header: valid");
                    println!("Version:      {}", header.version);
                    println!("Entry:        0x{:08X}", header.entry);
                    println!(
                        "Code range:   0x{:08X}..0x{:08X}",
                        header.code_start, header.code_end
                    );
                    println!("Memory size:  0x{:08X}", header.memory_size);
                    println!("Stack:        0x{:08X}", header.stack);
                    println!("Parameters:   0x{:08X}", header.params);
                    println!("Header inspection only; execution is not implemented.");
                }
                Err(error) => {
                    eprintln!("Invalid or unsupported KEX header: {error:?}");
                    process::exit(1);
                }
            }
        }
        _ => {
            println!("KolibriX development tool");
            println!("  kx-tool inspect-kex <file.KEX>  Validate a MENUET01 header");
        }
    }
}
