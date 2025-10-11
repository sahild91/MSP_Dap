//! Image loading and manipulation module (Rust port of OpenOCD image.c subset)
#![allow(dead_code)]
//!
//! Supports:
//! * Binary (bin)
//! * Intel HEX (hex/ihex)
//! * Motorola S-Record (srec/s19)
//! * ELF (elf) – via `goblin`
//! * Builder (build) – construct an image programmatically
//!
//! The goal is conceptual parity (not a line-by-line translation) while keeping
//! a Rust-friendly, safe API.

use std::{
    fs::File,
    io::{BufRead, BufReader, Read},
    path::Path,
};

// (Optional) tracing could be used for debug logs; currently not emitting logs.
// use tracing::debug;

use goblin::elf::Elf;

/// Maximum number of sections (mirrors C constant; not enforced strictly but can be used by callers)
#[allow(dead_code)]
pub const IMAGE_MAX_SECTIONS: usize = 512;

/// Image types supported.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageType {
    Binary,
    IntelHex,
    Memory, // Placeholder for possible future in-memory target snapshot
    Elf,
    SRecord,
    Builder,
}

impl ImageType {
    fn from_str_forced(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "bin" => Some(Self::Binary),
            "ihex" | "hex" => Some(Self::IntelHex),
            "elf" => Some(Self::Elf),
            "mem" | "memory" => Some(Self::Memory),
            "srec" | "s19" => Some(Self::SRecord),
            "build" | "builder" => Some(Self::Builder),
            _ => None,
        }
    }
}

/// A contiguous region of bytes with an associated base address and optional flags.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ImageSection {
    pub base_address: u64,
    pub data: Vec<u8>,
    pub flags: u64,
}

impl ImageSection {
    pub fn size(&self) -> u32 {
        self.data.len() as u32
    }
}

/// Main image structure.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Image {
    pub image_type: ImageType,
    pub sections: Vec<ImageSection>,
    pub base_address_set: bool,
    pub base_address: i64,
    pub start_address_set: bool,
    pub start_address: u64,
}

impl Image {
    pub fn new(image_type: ImageType) -> Self {
        Self {
            image_type,
            sections: Vec::new(),
            base_address_set: false,
            base_address: 0,
            start_address_set: false,
            start_address: 0,
        }
    }

    /// Add a section (used in Builder mode or unit tests).
    pub fn add_section(&mut self, base: u64, data: Vec<u8>, flags: u64) {
        self.sections.push(ImageSection {
            base_address: base,
            data,
            flags,
        });
    }

    pub fn num_sections(&self) -> usize {
        self.sections.len()
    }

    /// Read (copy) a slice from a specific section with offset/length bounds checking.
    pub fn read_section(
        &self,
        section_index: usize,
        offset: u32,
        size: u32,
    ) -> Result<&[u8], ImageError> {
        let section = self
            .sections
            .get(section_index)
            .ok_or(ImageError::SectionOutOfRange)?;
        let end = (offset as usize) + (size as usize);
        if end > section.data.len() {
            return Err(ImageError::ReadPastEnd);
        }
        Ok(&section.data[offset as usize..end])
    }
}

/// Errors for image handling.
#[derive(thiserror::Error, Debug)]
pub enum ImageError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Unsupported or unknown image type")]
    UnknownType,
    #[error("Image format error: {0}")]
    Format(String),
    #[error("Checksum mismatch / invalid record")]
    Checksum,
    #[error("Section index out of range")]
    SectionOutOfRange,
    #[error("Read beyond section bounds")]
    ReadPastEnd,
}

/// Autodetect image type by peeking first few bytes.
fn autodetect<P: AsRef<Path>>(path: P) -> Result<ImageType, ImageError> {
    let mut f = File::open(path)?;
    let mut buf = [0u8; 9];
    let n = f.read(&mut buf)?;
    if n >= 4 && &buf[0..4] == b"\x7FELF" {
        return Ok(ImageType::Elf);
    }
    if n > 0 {
        // Intel HEX starts with ':'
        if buf[0] == b':' {
            return Ok(ImageType::IntelHex);
        }
        if buf[0] == b'S' {
            return Ok(ImageType::SRecord);
        }
    }
    Ok(ImageType::Binary)
}

/// Public open function. If `type_hint` is None or "auto", tries to detect.
pub fn open_image<P: AsRef<Path>>(path: P, type_hint: Option<&str>) -> Result<Image, ImageError> {
    let path_ref = path.as_ref();
    let img_type = match type_hint {
        Some(s) if !s.is_empty() && s.to_ascii_lowercase() != "auto" => {
            ImageType::from_str_forced(s).ok_or(ImageError::UnknownType)?
        }
        _ => autodetect(path_ref)?,
    };

    match img_type {
        ImageType::Binary => load_binary(path_ref),
        ImageType::IntelHex => load_intel_hex(path_ref),
        ImageType::Elf => load_elf(path_ref),
        ImageType::SRecord => load_srec(path_ref),
        ImageType::Builder => Ok(Image::new(ImageType::Builder)),
        ImageType::Memory => Err(ImageError::Format(
            "Memory pseudo image not supported for file open".into(),
        )),
    }
}

fn load_binary(path: &Path) -> Result<Image, ImageError> {
    let mut f = File::open(path)?;
    let mut data = Vec::new();
    f.read_to_end(&mut data)?;
    let mut img = Image::new(ImageType::Binary);
    img.add_section(0, data, 0);
    Ok(img)
}

fn load_intel_hex(path: &Path) -> Result<Image, ImageError> {
    // Use existing ihex crate for parsing to reduce risk.
    let text = std::fs::read_to_string(path)?;
    let mut linear_base: u32 = 0; // from Extended Linear Address records
    let mut segment_base: u32 = 0; // from Extended Segment Address records
    let mut start_address: Option<u64> = None;

    // We'll collect (address -> Vec<u8>) then consolidate into contiguous sections.
    let mut blocks: Vec<(u32, Vec<u8>)> = Vec::new();

    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if !line.starts_with(':') {
            return Err(ImageError::Format(format!(
                "Invalid Intel HEX line (missing colon): {}",
                line
            )));
        }
        // :llaaaatt[dd...]cc
        if line.len() < 11 {
            return Err(ImageError::Format(format!("Line too short: {}", line)));
        }
        let bytes = line[1..].as_bytes();
        // Parse length
        let ll = u8::from_str_radix(std::str::from_utf8(&bytes[0..2]).unwrap(), 16)
            .map_err(|_| ImageError::Format("Bad length".into()))?;
        let addr = u16::from_str_radix(std::str::from_utf8(&bytes[2..6]).unwrap(), 16)
            .map_err(|_| ImageError::Format("Bad address".into()))?;
        let rectype = u8::from_str_radix(std::str::from_utf8(&bytes[6..8]).unwrap(), 16)
            .map_err(|_| ImageError::Format("Bad rectype".into()))?;
        let data_chars = (ll as usize) * 2;
        let expected_len = 9 + data_chars; // ll(2)+addr(4)+type(2)+data + checksum(2) colon excluded
        if line.len() < expected_len + 1 {
            return Err(ImageError::Format(format!(
                "Line length mismatch: {}",
                line
            )));
        }
        let data_start = 9; // after : + 2+4+2 chars
        let data_end = data_start + data_chars;
        let mut data_vec = Vec::with_capacity(ll as usize);
        for i in (data_start..data_end).step_by(2) {
            let byte = u8::from_str_radix(&line[i..i + 2], 16)
                .map_err(|_| ImageError::Format("Bad data byte".into()))?;
            data_vec.push(byte);
        }
        let checksum = u8::from_str_radix(&line[data_end..data_end + 2], 16)
            .map_err(|_| ImageError::Format("Bad checksum".into()))?;
        let mut sum: u32 = (ll as u32)
            + ((addr >> 8) as u32)
            + ((addr & 0xff) as u32)
            + (rectype as u32)
            + data_vec.iter().map(|b| *b as u32).sum::<u32>();
        sum = (!sum + 1) & 0xff;
        if (sum as u8) != checksum {
            return Err(ImageError::Checksum);
        }

        match rectype {
            0x00 => {
                // data
                let full = linear_base + segment_base + (addr as u32);
                blocks.push((full, data_vec));
            }
            0x01 => {
                break;
            } // end of file
            0x02 => {
                // extended segment address
                if data_vec.len() != 2 {
                    return Err(ImageError::Format("ESA length != 2".into()));
                }
                segment_base = (((data_vec[0] as u32) << 8) | (data_vec[1] as u32)) << 4;
                linear_base = 0;
            }
            0x03 => {
                // start segment address – ignore (legacy)
                // Optionally compute start: CS:IP
            }
            0x04 => {
                // extended linear address
                if data_vec.len() != 2 {
                    return Err(ImageError::Format("ELA length != 2".into()));
                }
                linear_base = (((data_vec[0] as u32) << 8) | (data_vec[1] as u32)) << 16;
                segment_base = 0;
            }
            0x05 => {
                // start linear address
                if data_vec.len() != 4 {
                    return Err(ImageError::Format("SLA length != 4".into()));
                }
                start_address =
                    Some(
                        u32::from_be_bytes([data_vec[0], data_vec[1], data_vec[2], data_vec[3]])
                            as u64,
                    );
            }
            _ => {
                return Err(ImageError::Format(format!(
                    "Unknown Intel HEX record type {:02X}",
                    rectype
                )));
            }
        }
    }

    consolidate_blocks(ImageType::IntelHex, blocks, start_address)
}

fn load_srec(path: &Path) -> Result<Image, ImageError> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut blocks: Vec<(u32, Vec<u8>)> = Vec::new();
    let mut start_address: Option<u64> = None;

    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if !line.starts_with('S') {
            return Err(ImageError::Format(format!("Invalid SREC line: {}", line)));
        }
        let rectype = line
            .chars()
            .nth(1)
            .ok_or_else(|| ImageError::Format("Missing SREC type".into()))?;
        // Byte count (2 hex chars) after Sx
        if line.len() < 4 {
            return Err(ImageError::Format("SREC too short".into()));
        }
        let count = u8::from_str_radix(&line[2..4], 16)
            .map_err(|_| ImageError::Format("Bad count".into()))? as usize;
        // Remaining characters should be count bytes (addr+data+checksum) *2 hex chars
        let expected_hex_len = 4 + count * 2; // 'Sx' + count(2) + payload(count bytes *2)
        if line.len() < expected_hex_len {
            return Err(ImageError::Format("Truncated SREC line".into()));
        }
        let payload_hex = &line[4..4 + count * 2];
        let mut payload = Vec::with_capacity(count);
        for i in (0..payload_hex.len()).step_by(2) {
            payload.push(
                u8::from_str_radix(&payload_hex[i..i + 2], 16)
                    .map_err(|_| ImageError::Format("Bad byte".into()))?,
            );
        }
        if payload.is_empty() {
            return Err(ImageError::Format("Empty SREC payload".into()));
        }
        // Last byte is checksum
        let checksum = payload.pop().unwrap();
        let mut sum: u32 = count as u32; // count byte itself
        for b in &payload {
            sum += *b as u32;
        }
        sum &= 0xff;
        sum = !sum & 0xff;
        if (sum as u8) != checksum {
            return Err(ImageError::Checksum);
        }
        let (addr_len, start_rec) = match rectype {
            '1' => (2, false), // 16-bit address
            '2' => (3, false), // 24-bit address
            '3' => (4, false), // 32-bit address
            '7' => (4, true),  // start address 32-bit
            '8' => (3, true),  // start address 24-bit
            '9' => (2, true),  // start address 16-bit
            '0' => {
                continue;
            } // header - ignore
            _ => {
                return Err(ImageError::Format(format!(
                    "Unsupported SREC type {}",
                    rectype
                )));
            }
        };
        if payload.len() < addr_len {
            return Err(ImageError::Format("Payload shorter than address".into()));
        }
        let mut addr: u32 = 0;
        for b in &payload[0..addr_len] {
            addr = (addr << 8) | (*b as u32);
        }
        let data_bytes = payload[addr_len..].to_vec();
        if start_rec {
            start_address = Some(addr as u64);
            continue;
        }
        if !data_bytes.is_empty() {
            blocks.push((addr, data_bytes));
        }
    }
    consolidate_blocks(ImageType::SRecord, blocks, start_address)
}

fn load_elf(path: &Path) -> Result<Image, ImageError> {
    let mut bytes = Vec::new();
    File::open(path)?.read_to_end(&mut bytes)?;
    let elf = Elf::parse(&bytes).map_err(|e| ImageError::Format(format!("ELF parse: {e}")))?;
    let mut img = Image::new(ImageType::Elf);
    // Determine whether to use p_paddr or fallback to p_vaddr (mimicking OpenOCD heuristic)
    let mut use_vaddr = false;
    let mut loadable_count = 0;
    for ph in &elf.program_headers {
        if ph.p_type == goblin::elf::program_header::PT_LOAD && ph.p_filesz > 0 {
            loadable_count += 1;
        }
    }
    if loadable_count > 1 {
        let all_zero_paddr = elf
            .program_headers
            .iter()
            .filter(|ph| ph.p_type == goblin::elf::program_header::PT_LOAD && ph.p_filesz > 0)
            .all(|ph| ph.p_paddr == 0);
        if all_zero_paddr {
            use_vaddr = true;
        }
    }
    for ph in &elf.program_headers {
        if ph.p_type != goblin::elf::program_header::PT_LOAD || ph.p_memsz == 0 {
            continue;
        }
        let file_range_end = (ph.p_offset + ph.p_filesz) as usize;
        if file_range_end > bytes.len() {
            return Err(ImageError::Format("Segment extends past file".into()));
        }
        let seg_bytes = &bytes[ph.p_offset as usize..(ph.p_offset + ph.p_filesz) as usize];
        let base = if use_vaddr || ph.p_paddr == 0 {
            ph.p_vaddr
        } else {
            ph.p_paddr
        };
        img.add_section(base, seg_bytes.to_vec(), ph.p_flags as u64);
    }
    if elf.entry != 0 {
        img.start_address_set = true;
        img.start_address = elf.entry;
    }
    Ok(img)
}

/// Consolidate potentially overlapping / disjoint blocks into contiguous sections.
fn consolidate_blocks(
    kind: ImageType,
    mut blocks: Vec<(u32, Vec<u8>)>,
    start_address: Option<u64>,
) -> Result<Image, ImageError> {
    if blocks.is_empty() {
        return Ok(Image {
            image_type: kind,
            sections: Vec::new(),
            base_address_set: false,
            base_address: 0,
            start_address_set: start_address.is_some(),
            start_address: start_address.unwrap_or(0),
        });
    }
    // Sort by address
    blocks.sort_by_key(|(addr, _)| *addr);
    let mut sections: Vec<ImageSection> = Vec::new();
    let mut cur_addr = blocks[0].0 as u64;
    let mut cur_data = blocks[0].1.clone();
    for (addr, data) in blocks.into_iter().skip(1) {
        let expected_next = (cur_addr + (cur_data.len() as u64)) as u32;
        if addr == expected_next {
            // contiguous
            cur_data.extend_from_slice(&data);
        } else {
            // gap -> new section
            sections.push(ImageSection {
                base_address: cur_addr,
                data: cur_data,
                flags: 0,
            });
            cur_addr = addr as u64;
            cur_data = data;
        }
    }
    sections.push(ImageSection {
        base_address: cur_addr,
        data: cur_data,
        flags: 0,
    });
    let base_address = sections.first().map(|s| s.base_address as i64).unwrap_or(0);
    Ok(Image {
        image_type: kind,
        sections,
        base_address_set: true,
        base_address,
        start_address_set: start_address.is_some(),
        start_address: start_address.unwrap_or(0),
    })
}

/// Compute CRC32 (polynomial 0x04C11DB7, initial 0xFFFF_FFFF, reflected, same as ISO HDLC / Ethernet) over data.
pub fn crc32(data: &[u8]) -> u32 {
    // Use crc crate already in Cargo.toml
    const CRC32: crc::Crc<u32> = crc::Crc::<u32>::new(&crc::CRC_32_ISO_HDLC);
    CRC32.checksum(data)
}

/// Convenience: compute CRC32 across all sections concatenated in address order.
pub fn image_crc32(image: &Image) -> u32 {
    let mut sections = image.sections.clone();
    sections.sort_by_key(|s| s.base_address);
    const CRC32: crc::Crc<u32> = crc::Crc::<u32>::new(&crc::CRC_32_ISO_HDLC);
    let mut digest = CRC32.digest();
    for s in sections {
        digest.update(&s.data);
    }
    digest.finalize()
}

// ============================= Tests =====================================
#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "test-utils")]
    use std::io::Write;
    #[cfg(feature = "test-utils")]
    use tempfile::NamedTempFile;

    #[cfg(feature = "test-utils")]
    #[test]
    fn test_binary_load() {
        let mut tmp = NamedTempFile::new().unwrap();
        tmp.write_all(&[1, 2, 3, 4]).unwrap();
        let img = open_image(tmp.path(), Some("bin")).unwrap();
        assert_eq!(img.num_sections(), 1);
        assert_eq!(img.sections[0].data, vec![1, 2, 3, 4]);
    }

    #[cfg(feature = "test-utils")]
    #[test]
    fn test_intel_hex_basic() {
        let mut tmp = NamedTempFile::new().unwrap();
        // Two data records contiguous, then EOF
        writeln!(tmp, ":0400000001020304F2").unwrap(); // len=4 addr=0000 type00 data 01 02 03 04 checksum F2
        writeln!(tmp, ":0400040005060708DC").unwrap(); // addr=0004 data 05 06 07 08
        writeln!(tmp, ":00000001FF").unwrap();
        let img = open_image(tmp.path(), Some("hex")).unwrap();
        assert_eq!(img.num_sections(), 1);
        assert_eq!(img.sections[0].data, vec![1, 2, 3, 4, 5, 6, 7, 8]);
    }

    #[cfg(feature = "test-utils")]
    #[test]
    fn test_srec_basic() {
        let mut tmp = NamedTempFile::new().unwrap();
        // S11300000102030405060708090A0B0C0D0E0F68 -> count=0x13 (19 bytes: addr(2)+data(16)+checksum)
        writeln!(tmp, "S11300000102030405060708090A0B0C0D0E0F68").unwrap();
        writeln!(tmp, "S9030000FC").unwrap(); // End record w/ start addr
        let img = open_image(tmp.path(), Some("srec")).unwrap();
        assert_eq!(img.num_sections(), 1);
        assert_eq!(img.sections[0].data.len(), 16);
        assert!(img.start_address_set);
    }

    #[test]
    fn test_crc32() {
        let v = b"123456789"; // Known CRC32 0xCBF43926 (ISO HDLC)
        assert_eq!(crc32(v), 0xcbf43926);
    }
}
