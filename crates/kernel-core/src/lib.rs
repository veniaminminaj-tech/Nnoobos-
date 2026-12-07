#![no_std]
//! Architecture-independent primitives shared by the future KolibriX kernel.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MemoryRegion {
    pub start: u64,
    pub length: u64,
    pub kind: MemoryKind,
}

impl MemoryRegion {
    pub const fn end_exclusive(self) -> Option<u64> {
        self.start.checked_add(self.length)
    }

    pub const fn is_usable(self) -> bool {
        matches!(self.kind, MemoryKind::Usable) && self.length > 0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryKind {
    Usable,
    Reserved,
    AcpiReclaimable,
    AcpiNvs,
    Bad,
}

/// Validated description of a legacy KolibriOS MENUET01 executable.
/// This parser never loads or executes untrusted code.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KexHeader {
    pub version: u32,
    pub entry: u32,
    pub code_start: u32,
    pub code_end: u32,
    pub memory_size: u32,
    pub stack: u32,
    pub params: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KexError {
    TooShort,
    InvalidSignature,
    UnsupportedVersion,
    InvalidCodeRange,
    MemoryTooSmall,
    InvalidEntry,
}

impl KexHeader {
    pub const SIGNATURE: &'static [u8; 8] = b"MENUET01";
    pub const BYTE_LEN: usize = 36;

    pub fn parse(bytes: &[u8]) -> Result<Self, KexError> {
        if bytes.len() < Self::BYTE_LEN {
            return Err(KexError::TooShort);
        }
        if &bytes[..8] != Self::SIGNATURE {
            return Err(KexError::InvalidSignature);
        }

        let word = |offset: usize| -> u32 {
            u32::from_le_bytes([
                bytes[offset],
                bytes[offset + 1],
                bytes[offset + 2],
                bytes[offset + 3],
            ])
        };

        let header = Self {
            version: word(8),
            entry: word(12),
            code_start: word(16),
            code_end: word(20),
            memory_size: word(24),
            stack: word(28),
            params: word(32),
        };

        if header.version != 1 {
            return Err(KexError::UnsupportedVersion);
        }
        if header.code_end <= header.code_start {
            return Err(KexError::InvalidCodeRange);
        }
        if header.memory_size < header.code_end {
            return Err(KexError::MemoryTooSmall);
        }
        if header.entry < header.code_start || header.entry >= header.code_end {
            return Err(KexError::InvalidEntry);
        }
        Ok(header)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_kex() -> [u8; KexHeader::BYTE_LEN] {
        let mut bytes = [0_u8; KexHeader::BYTE_LEN];
        bytes[..8].copy_from_slice(b"MENUET01");
        let words = [1_u32, 0x1000, 0x1000, 0x1100, 0x2000, 0x1ff0, 0];
        for (index, value) in words.iter().enumerate() {
            let offset = 8 + index * 4;
            bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn parses_valid_menuet01_header() {
        let header = KexHeader::parse(&sample_kex()).expect("valid header");
        assert_eq!(header.version, 1);
        assert_eq!(header.entry, 0x1000);
        assert_eq!(header.code_end, 0x1100);
    }

    #[test]
    fn rejects_wrong_signature() {
        let mut bytes = sample_kex();
        bytes[0] = b'X';
        assert_eq!(KexHeader::parse(&bytes), Err(KexError::InvalidSignature));
    }

    #[test]
    fn rejects_truncated_header() {
        assert_eq!(KexHeader::parse(&[0; 12]), Err(KexError::TooShort));
    }

    #[test]
    fn rejects_entry_outside_code() {
        let mut bytes = sample_kex();
        bytes[12..16].copy_from_slice(&0x3000_u32.to_le_bytes());
        assert_eq!(KexHeader::parse(&bytes), Err(KexError::InvalidEntry));
    }
}
