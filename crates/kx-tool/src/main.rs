use kolibrix_kernel_core::KexHeader;
use kolibrix_pe_loader::parse_pe32_plus;
use std::{env, fs, process};

const KXEX_MAGIC: &[u8; 4] = b"KXEX";
const KXEX_VERSION: u16 = 1;
const KXEX_ARCH_X86_64: u16 = 1;
const KXEX_HEADER_SIZE: usize = 44;

fn put_u16(out: &mut [u8], at: usize, value: u16) { out[at..at + 2].copy_from_slice(&value.to_le_bytes()); }
fn put_u32(out: &mut [u8], at: usize, value: u32) { out[at..at + 4].copy_from_slice(&value.to_le_bytes()); }
fn put_u64(out: &mut [u8], at: usize, value: u64) { out[at..at + 8].copy_from_slice(&value.to_le_bytes()); }
fn get_u16(data: &[u8], at: usize) -> Option<u16> { Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?)) }
fn get_u32(data: &[u8], at: usize) -> Option<u32> { Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?)) }
fn get_u64(data: &[u8], at: usize) -> Option<u64> { Some(u64::from_le_bytes(data.get(at..at + 8)?.try_into().ok()?)) }

fn convert_pe(input: &str, output: &str) -> Result<(), String> {
    let pe_bytes = fs::read(input).map_err(|e| format!("Cannot read {input}: {e}"))?;
    let pe = parse_pe32_plus(&pe_bytes).map_err(|e| format!("Unsupported EXE (expected valid x86_64 PE32+): {e:?}"))?;
    let payload_size = u64::try_from(pe_bytes.len()).map_err(|_| "Input file is too large".to_string())?;
    let mut result = vec![0u8; KXEX_HEADER_SIZE];
    result[0..4].copy_from_slice(KXEX_MAGIC);
    put_u16(&mut result, 4, KXEX_VERSION);
    put_u16(&mut result, 6, KXEX_ARCH_X86_64);
    put_u32(&mut result, 8, 1); // Flag 1: original PE payload is preserved.
    put_u32(&mut result, 12, KXEX_HEADER_SIZE as u32);
    put_u64(&mut result, 16, payload_size);
    put_u32(&mut result, 24, pe.entry_point_rva);
    put_u32(&mut result, 28, pe.size_of_image);
    put_u64(&mut result, 32, pe.image_base);
    put_u16(&mut result, 40, pe.sections.len() as u16);
    put_u16(&mut result, 42, 0);
    result.extend_from_slice(&pe_bytes);
    fs::write(output, result).map_err(|e| format!("Cannot write {output}: {e}"))?;
    println!("Converted: {input} -> {output}");
    println!("Architecture: x86_64 PE32+");
    println!("Sections: {}", pe.sections.len());
    println!("Entry RVA: 0x{:08X}", pe.entry_point_rva);
    println!("Payload: {} bytes (original PE preserved)", payload_size);
    println!("Note: KXEX packaging does not translate Windows API calls or make the program runnable yet.");
    Ok(())
}

fn inspect_kxex(path: &str) -> Result<(), String> {
    let bytes = fs::read(path).map_err(|e| format!("Cannot read {path}: {e}"))?;
    if bytes.len() < KXEX_HEADER_SIZE || &bytes[0..4] != KXEX_MAGIC {
        return Err("Invalid or truncated KXEX file".into());
    }
    let version = get_u16(&bytes, 4).ok_or("Truncated KXEX header")?;
    let arch = get_u16(&bytes, 6).ok_or("Truncated KXEX header")?;
    let flags = get_u32(&bytes, 8).ok_or("Truncated KXEX header")?;
    let header_size = get_u32(&bytes, 12).ok_or("Truncated KXEX header")? as usize;
    let payload_size = get_u64(&bytes, 16).ok_or("Truncated KXEX header")?;
    if version != KXEX_VERSION || arch != KXEX_ARCH_X86_64 || header_size != KXEX_HEADER_SIZE {
        return Err(format!("Unsupported KXEX header (version {version}, architecture {arch}, header size {header_size})"));
    }
    let payload = bytes.get(header_size..).ok_or("Missing KXEX payload")?;
    if u64::try_from(payload.len()).ok() != Some(payload_size) {
        return Err("KXEX payload length does not match its header".into());
    }
    let pe = parse_pe32_plus(payload).map_err(|e| format!("Invalid embedded PE payload: {e:?}"))?;
    println!("KXEX v{version}: valid container");
    println!("Architecture: x86_64");
    println!("Flags: 0x{flags:08X}");
    println!("Payload: {payload_size} bytes");
    println!("Entry RVA: 0x{:08X}", pe.entry_point_rva);
    println!("Image size: 0x{:08X}", pe.size_of_image);
    println!("Sections: {}", pe.sections.len());
    println!("Original Windows PE is packaged, not translated.");
    Ok(())
}

fn usage() {
    eprintln!("KolibriX KXEX Converter");
    eprintln!("  kx-tool.exe convert-pe <input.exe> <output.kxex>");
    eprintln!("  kx-tool.exe inspect-kxex <file.kxex>");
    eprintln!("  kx-tool.exe inspect-kex <file.KEX>");
}

fn main() {
    let mut args = env::args().skip(1);
    let result = match args.next().as_deref() {
        Some("convert-pe") => match (args.next(), args.next(), args.next()) {
            (Some(input), Some(output), None) => convert_pe(&input, &output),
            _ => { usage(); process::exit(2); }
        },
        Some("inspect-kxex") => match (args.next(), args.next()) {
            (Some(path), None) => inspect_kxex(&path),
            _ => { usage(); process::exit(2); }
        },
        Some("inspect-kex") => {
            let Some(path) = args.next() else { usage(); process::exit(2); };
            if args.next().is_some() { usage(); process::exit(2); }
            let bytes = fs::read(&path).unwrap_or_else(|e| { eprintln!("Cannot read {path}: {e}"); process::exit(1); });
            match KexHeader::parse(&bytes) {
                Ok(header) => {
                    println!("MENUET01 executable header: valid");
                    println!("Version:      {}", header.version);
                    println!("Entry:        0x{:08X}", header.entry);
                    println!("Code range:   0x{:08X}..0x{:08X}", header.code_start, header.code_end);
                    println!("Memory size:  0x{:08X}", header.memory_size);
                    println!("Stack:        0x{:08X}", header.stack);
                    println!("Parameters:   0x{:08X}", header.params);
                    println!("Header inspection only; execution is not implemented.");
                    Ok(())
                }
                Err(error) => Err(format!("Invalid KEX header: {error:?}")),
            }
        }
        _ => { usage(); process::exit(2); }
    };
    if let Err(error) = result { eprintln!("Error: {error}"); process::exit(1); }
}
