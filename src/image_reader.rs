use std::collections::HashMap;
use tracing::{debug, info};

const IMAGE_MAX_ERROR_STRING: usize = 256;
const IMAGE_MAX_SECTIONS: usize = 512;
const IMAGE_MEMORY_CACHE_SIZE: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq)]
enum ImageType {
    Binary,
    IntelHex,
    Memory,
    Elf,
    SRecord,
    Builder,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct ImageSection {
    pub base_address: u64,
    pub size: u32,
    pub flags: u64,
    pub data: Vec<u8>,
}

// Memory map for organizing data by address
type MemoryMap = HashMap<u32, Vec<u8>>;

#[derive(Debug)]
pub struct Image {
    pub image_type: ImageType,
    pub type_private: Option<Box<dyn std::any::Any>>,
    pub num_sections: u32,
    pub sections: Vec<ImageSection>,
    pub base_address_set: bool,
    pub base_address: i64,
    pub start_address_set: bool,
    pub start_address: u32,
}

fn identify_image_type(type_string: &str) -> ImageType {
    match type_string.to_lowercase().as_str() {
        "bin" => ImageType::Binary,
        "hex" => ImageType::IntelHex,
        "elf" => ImageType::Elf,
        _ => ImageType::Unknown,
    }
}

fn read_intel_hex(filename: &str) -> Result<Image, String> {
    use ihex::Reader;
    use std::fs;

    info!("Reading Intel HEX file: {}", filename);

    // Read the file content
    let content = fs::read_to_string(filename)
        .map_err(|e| format!("Failed to read file {}: {}", filename, e))?;

    // Parse the Intel HEX file using the ihex library
    let reader = Reader::new(&content);
    let mut memory_map: HashMap<u32, Vec<u8>> = HashMap::new();
    let mut start_address: Option<u32> = None;
    let mut min_address = u32::MAX;
    let mut max_address = 0u32;
    let mut extended_linear_address: u32 = 0;
    let mut extended_segment_address: u32 = 0;

    for record in reader {
        let record = record.map_err(|e| format!("Failed to parse Intel HEX record: {:?}", e))?;

        match record {
            ihex::Record::Data { offset, value } => {
                // Calculate the full 32-bit address
                let full_address =
                    extended_linear_address + extended_segment_address + (offset as u32);

                debug!(
                    "Data record at offset 0x{:08X}, {} bytes",
                    full_address,
                    value.len()
                );

                // Track address range
                min_address = min_address.min(full_address);
                max_address = max_address.max(full_address + (value.len() as u32));

                // Store data in memory map
                memory_map.insert(full_address, value);
            }
            ihex::Record::EndOfFile => {
                debug!("End of file record");
                break;
            }
            ihex::Record::ExtendedSegmentAddress(addr) => {
                debug!("Extended segment address: 0x{:04X}", addr);
                extended_segment_address = (addr as u32) << 4;
            }
            ihex::Record::StartSegmentAddress { cs, ip } => {
                debug!("Start segment address CS:IP = 0x{:04X}:0x{:04X}", cs, ip);
                start_address = Some(((cs as u32) << 4) | (ip as u32));
            }
            ihex::Record::ExtendedLinearAddress(addr) => {
                debug!("Extended linear address: 0x{:04X}", addr);
                extended_linear_address = (addr as u32) << 16;
            }
            ihex::Record::StartLinearAddress(addr) => {
                debug!("Start linear address: 0x{:08X}", addr);
                start_address = Some(addr);
            }
        }
    }

    // Convert memory map to contiguous sections
    let mut sections = Vec::new();

    if !memory_map.is_empty() {
        // Sort addresses to create contiguous sections
        let mut sorted_addresses: Vec<u32> = memory_map.keys().cloned().collect();
        sorted_addresses.sort();

        let mut current_section_start = sorted_addresses[0];
        let mut current_section_data = Vec::new();
        let mut expected_next_addr = current_section_start;

        for &addr in &sorted_addresses {
            if let Some(data) = memory_map.get(&addr) {
                if addr != expected_next_addr {
                    // Gap detected, finish current section and start new one
                    if !current_section_data.is_empty() {
                        sections.push(ImageSection {
                            base_address: current_section_start as u64,
                            size: current_section_data.len() as u32,
                            flags: 0,
                            data: current_section_data.clone(),
                        });
                    }
                    current_section_start = addr;
                    current_section_data.clear();
                }

                current_section_data.extend_from_slice(data);
                expected_next_addr = addr + (data.len() as u32);
            }
        }

        // Add the last section
        if !current_section_data.is_empty() {
            sections.push(ImageSection {
                base_address: current_section_start as u64,
                size: current_section_data.len() as u32,
                flags: 0,
                data: current_section_data,
            });
        }
    }

    info!(
        "Intel HEX file parsed successfully: {} sections, {} total bytes",
        sections.len(),
        sections.iter().map(|s| s.size).sum::<u32>()
    );

    Ok(Image {
        image_type: ImageType::IntelHex,
        type_private: None,
        num_sections: sections.len() as u32,
        sections,
        base_address_set: min_address != u32::MAX,
        base_address: if min_address != u32::MAX {
            min_address as i64
        } else {
            0x0
        },
        start_address_set: start_address.is_some(),
        start_address: start_address.unwrap_or(0),
    })
}

pub fn image_open(filename: &str, type_string: &str) -> Result<Image, String> {
    let image_type = identify_image_type(type_string);

    match image_type {
        ImageType::IntelHex => read_intel_hex(filename),
        ImageType::Unknown => Err(format!("Unsupported image type: {}", type_string)),
        _ => {
            // Placeholder for other image types
            Ok(Image {
                image_type,
                type_private: None,
                num_sections: 0,
                sections: Vec::new(),
                base_address_set: false,
                base_address: 0x0,
                start_address_set: false,
                start_address: 0,
            })
        }
    }
}

// Public API functions
pub fn open_image(filename: &str, type_string: &str) -> Result<Image, String> {
    image_open(filename, type_string)
}

pub fn get_image_sections(image: &Image) -> &[ImageSection] {
    &image.sections
}

pub fn get_start_address(image: &Image) -> Option<u32> {
    if image.start_address_set {
        Some(image.start_address)
    } else {
        None
    }
}

pub fn get_base_address(image: &Image) -> Option<i64> {
    if image.base_address_set {
        Some(image.base_address)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;

    #[test]
    fn test_intel_hex_parsing() {
        // Create a simple test Intel HEX file
        let hex_content = ":020000040000FA\n:10000000214601360121470136007EFE09D21940F5\n:10001000194021083014194021083016194021083C\n:00000001FF\n";

        let test_file = "/tmp/test.hex";
        let mut file = File::create(test_file).unwrap();
        file.write_all(hex_content.as_bytes()).unwrap();

        let result = open_image(test_file, "hex");
        assert!(result.is_ok());

        let image = result.unwrap();
        assert_eq!(image.image_type, ImageType::IntelHex);
        assert!(image.num_sections > 0);

        // Clean up
        std::fs::remove_file(test_file).ok();
    }
}
