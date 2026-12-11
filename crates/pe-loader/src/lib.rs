//! Bounds-checked PE32+ metadata parser.
//!
//! This crate deliberately does not map or execute images. That requires the
//! kernel's virtual-memory manager, page permissions, relocations, imports,
//! process model, and a user-mode transition mechanism.

#![forbid(unsafe_code)]

use core::fmt;

const DOS_MAGIC: &[u8; 2] = b"MZ";
const PE_MAGIC: &[u8; 4] = b"PE\0\0";
const MACHINE_AMD64: u16 = 0x8664;
const OPTIONAL_MAGIC_PE32_PLUS: u16 = 0x020b;
const SECTION_HEADER_SIZE: usize = 40;
const MAX_SECTIONS: usize = 96;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeError {
    Truncated,
    InvalidDosSignature,
    InvalidPeSignature,
    UnsupportedMachine(u16),
    NotPe32Plus(u16),
    InvalidSectionCount(u16),
    InvalidOptionalHeader,
    InvalidImageSize,
    InvalidHeadersSize,
    SectionTableOutOfBounds,
    EntryPointOutOfImage,
}

impl fmt::Display for PeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataDirectory {
    pub rva: u32,
    pub size: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Section<'a> {
    pub name: [u8; 8],
    pub virtual_size: u32,
    pub virtual_address: u32,
    pub raw_size: u32,
    pub raw_offset: u32,
    pub characteristics: u32,
    pub raw_data: &'a [u8],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeImage<'a> {
    pub entry_point_rva: u32,
    pub image_base: u64,
    pub section_alignment: u32,
    pub file_alignment: u32,
    pub size_of_image: u32,
    pub size_of_headers: u32,
    pub import_directory: DataDirectory,
    pub sections: allocless::Sections<'a>,
}

/// Small fixed-capacity section collection; avoids allocator requirements in
/// the freestanding kernel build.
pub mod allocless {
    use super::{PeError, Section, SECTION_HEADER_SIZE};
    use core::ops::Deref;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Sections<'a> {
        items: [Option<Section<'a>>; super::MAX_SECTIONS],
        len: usize,
    }

    impl<'a> Sections<'a> {
        pub(crate) const fn new() -> Self {
            Self { items: [None; super::MAX_SECTIONS], len: 0 }
        }

        pub(crate) fn push(&mut self, section: Section<'a>) {
            self.items[self.len] = Some(section);
            self.len += 1;
        }

        pub fn len(&self) -> usize { self.len }
        pub fn is_empty(&self) -> bool { self.len == 0 }
        pub fn get(&self, index: usize) -> Option<&Section<'a>> {
            self.items.get(index).and_then(Option::as_ref)
        }
    }

    impl<'a> Deref for Sections<'a> {
        type Target = [Option<Section<'a>>];
        fn deref(&self) -> &Self::Target { &self.items[..self.len] }
    }

    pub(crate) fn checked_section_table<'a>(
        data: &'a [u8], offset: usize, count: usize,
    ) -> Result<&'a [u8], PeError> {
        let bytes = count.checked_mul(SECTION_HEADER_SIZE).ok_or(PeError::SectionTableOutOfBounds)?;
        let end = offset.checked_add(bytes).ok_or(PeError::SectionTableOutOfBounds)?;
        data.get(offset..end).ok_or(PeError::SectionTableOutOfBounds)
    }
}

fn u16_at(data: &[u8], at: usize) -> Result<u16, PeError> {
    let b = data.get(at..at.checked_add(2).ok_or(PeError::Truncated)?).ok_or(PeError::Truncated)?;
    Ok(u16::from_le_bytes([b[0], b[1]]))
}
fn u32_at(data: &[u8], at: usize) -> Result<u32, PeError> {
    let b = data.get(at..at.checked_add(4).ok_or(PeError::Truncated)?).ok_or(PeError::Truncated)?;
    Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}
fn u64_at(data: &[u8], at: usize) -> Result<u64, PeError> {
    let b = data.get(at..at.checked_add(8).ok_or(PeError::Truncated)?).ok_or(PeError::Truncated)?;
    Ok(u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
}

/// Parse and validate the structural PE32+ headers for an x86_64 executable.
/// No bytes are executed and no pointers are dereferenced.
pub fn parse_pe32_plus(data: &[u8]) -> Result<PeImage<'_>, PeError> {
    if data.get(0..2).ok_or(PeError::Truncated)? != DOS_MAGIC {
        return Err(PeError::InvalidDosSignature);
    }

    let pe_offset = usize::try_from(u32_at(data, 0x3c)?).map_err(|_| PeError::Truncated)?;
    if data.get(pe_offset..pe_offset.checked_add(4).ok_or(PeError::Truncated)?)
        .ok_or(PeError::Truncated)? != PE_MAGIC {
        return Err(PeError::InvalidPeSignature);
    }

    let coff = pe_offset + 4;
    let machine = u16_at(data, coff)?;
    if machine != MACHINE_AMD64 { return Err(PeError::UnsupportedMachine(machine)); }
    let section_count = u16_at(data, coff + 2)?;
    if section_count as usize > MAX_SECTIONS { return Err(PeError::InvalidSectionCount(section_count)); }
    let optional_size = u16_at(data, coff + 16)? as usize;
    let optional = coff.checked_add(20).ok_or(PeError::Truncated)?;
    let optional_end = optional.checked_add(optional_size).ok_or(PeError::Truncated)?;
    if optional_size < 112 || data.get(optional..optional_end).is_none() {
        return Err(PeError::InvalidOptionalHeader);
    }
    let magic = u16_at(data, optional)?;
    if magic != OPTIONAL_MAGIC_PE32_PLUS { return Err(PeError::NotPe32Plus(magic)); }

    let entry_point_rva = u32_at(data, optional + 16)?;
    let image_base = u64_at(data, optional + 24)?;
    let section_alignment = u32_at(data, optional + 32)?;
    let file_alignment = u32_at(data, optional + 36)?;
    let size_of_image = u32_at(data, optional + 56)?;
    let size_of_headers = u32_at(data, optional + 60)?;
    if size_of_image == 0 { return Err(PeError::InvalidImageSize); }
    if size_of_headers == 0 || size_of_headers as usize > data.len() {
        return Err(PeError::InvalidHeadersSize);
    }
    if entry_point_rva >= size_of_image { return Err(PeError::EntryPointOutOfImage); }

    let number_of_directories = u32_at(data, optional + 108)?;
    let import_directory = if number_of_directories > 1 && optional_size >= 128 {
        DataDirectory { rva: u32_at(data, optional + 120)?, size: u32_at(data, optional + 124)? }
    } else {
        DataDirectory { rva: 0, size: 0 }
    };

    let table_offset = optional_end;
    let table = allocless::checked_section_table(data, table_offset, section_count as usize)?;
    let mut sections = allocless::Sections::new();
    for chunk in table.chunks_exact(SECTION_HEADER_SIZE) {
        let mut name = [0u8; 8];
        name.copy_from_slice(&chunk[0..8]);
        let virtual_size = u32::from_le_bytes(chunk[8..12].try_into().map_err(|_| PeError::Truncated)?);
        let virtual_address = u32::from_le_bytes(chunk[12..16].try_into().map_err(|_| PeError::Truncated)?);
        let raw_size = u32::from_le_bytes(chunk[16..20].try_into().map_err(|_| PeError::Truncated)?);
        let raw_offset = u32::from_le_bytes(chunk[20..24].try_into().map_err(|_| PeError::Truncated)?);
        let characteristics = u32::from_le_bytes(chunk[36..40].try_into().map_err(|_| PeError::Truncated)?);
        let start = raw_offset as usize;
        let end = start.checked_add(raw_size as usize).ok_or(PeError::SectionTableOutOfBounds)?;
        let raw_data = if raw_size == 0 { &data[0..0] } else {
            data.get(start..end).ok_or(PeError::SectionTableOutOfBounds)?
        };
        let mapped_end = virtual_address.checked_add(virtual_size.max(raw_size))
            .ok_or(PeError::InvalidImageSize)?;
        if mapped_end > size_of_image { return Err(PeError::InvalidImageSize); }
        sections.push(Section { name, virtual_size, virtual_address, raw_size, raw_offset, characteristics, raw_data });
    }

    Ok(PeImage { entry_point_rva, image_base, section_alignment, file_alignment,
        size_of_image, size_of_headers, import_directory, sections })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_pe() -> Vec<u8> {
        let mut b = vec![0u8; 0x200];
        b[0..2].copy_from_slice(b"MZ");
        b[0x3c..0x40].copy_from_slice(&(0x80u32).to_le_bytes());
        b[0x80..0x84].copy_from_slice(b"PE\0\0");
        let c = 0x84;
        b[c..c+2].copy_from_slice(&MACHINE_AMD64.to_le_bytes());
        b[c+2..c+4].copy_from_slice(&1u16.to_le_bytes());
        b[c+16..c+18].copy_from_slice(&0xf0u16.to_le_bytes());
        let o = c+20;
        b[o..o+2].copy_from_slice(&OPTIONAL_MAGIC_PE32_PLUS.to_le_bytes());
        b[o+16..o+20].copy_from_slice(&0x1000u32.to_le_bytes());
        b[o+24..o+32].copy_from_slice(&0x140000000u64.to_le_bytes());
        b[o+32..o+36].copy_from_slice(&0x1000u32.to_le_bytes());
        b[o+36..o+40].copy_from_slice(&0x200u32.to_le_bytes());
        b[o+56..o+60].copy_from_slice(&0x2000u32.to_le_bytes());
        b[o+60..o+64].copy_from_slice(&0x200u32.to_le_bytes());
        b[o+108..o+112].copy_from_slice(&16u32.to_le_bytes());
        let s = o+0xf0;
        b[s..s+5].copy_from_slice(b".text");
        b[s+8..s+12].copy_from_slice(&0x100u32.to_le_bytes());
        b[s+12..s+16].copy_from_slice(&0x1000u32.to_le_bytes());
        b[s+16..s+20].copy_from_slice(&0x200u32.to_le_bytes());
        b[s+20..s+24].copy_from_slice(&0u32.to_le_bytes());
        b[s+36..s+40].copy_from_slice(&0x60000020u32.to_le_bytes());
        b
    }

    #[test]
    fn parses_x64_pe32_plus_headers() {
        let bytes = minimal_pe();
        let image = parse_pe32_plus(&bytes).unwrap();
        assert_eq!(image.entry_point_rva, 0x1000);
        assert_eq!(image.image_base, 0x140000000);
        assert_eq!(image.sections.len(), 1);
        assert_eq!(&image.sections.get(0).unwrap().name[..5], b".text");
    }

    #[test]
    fn rejects_non_pe_files() {
        assert_eq!(parse_pe32_plus(b"not an exe"), Err(PeError::InvalidDosSignature));
    }

    #[test]
    fn rejects_truncated_section_data() {
        let mut bytes = minimal_pe();
        // Keep the headers and section table intact, but truncate section payload.
        let optional = 0x84 + 20;
        bytes[optional + 60..optional + 64].copy_from_slice(&0x1B0u32.to_le_bytes());
        bytes.truncate(0x1F0);
        assert_eq!(parse_pe32_plus(&bytes), Err(PeError::SectionTableOutOfBounds));
    }
}
