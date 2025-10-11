mod image;
mod image_reader;
mod loader;
mod models;
mod msp_target;
mod protocol;
mod serial;
mod socketio;
// mod elf_reader;
use clap::{ Args, Parser, Subcommand };
use models::*;
use msp_target::*;
use std::thread;
use std::time::{ Duration, Instant };
use tracing::{ error as einfo, info, warn };
use tracing_subscriber::FmtSubscriber;

#[derive(Parser)]
#[command(name = "swd-debugger")]
#[command(about = "ARM Cortex-M SWD Debugger CLI")]
#[command(version)]
struct Cli {
    /// Serial port path (e.g., /dev/tty.usbmodem1234561)
    #[arg(short, long, default_value = "/dev/tty.usbmodem1234561")]
    port: String,

    /// Baud rate for serial communication
    #[arg(short, long, default_value = "115200")]
    baud: u32,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Get the target device information
    Info,
    /// Halt the target processor
    Halt,
    /// Resume the target processor
    Resume,
    //Erase flash sectors from FIRST to LAST (inclusive)
    Erase {
        /// First sector address to erase (hex format, e.g., 0x00000000)
        #[arg(value_parser = parse_hex)]
        first: u32,
        /// Last sector address to erase (hex format, e.g., 0x00000FFF)
        #[arg(value_parser = parse_hex)]
        last: u32,
    },
    Flash {
        /// Path to the binary image file to flash
        #[arg(short, long)]
        file: String,
        /// Start address to flash the image (hex format, e.g., 0x00000000)
        #[arg(short, long, value_parser = parse_hex, default_value = "0x00000000")]
        address: u32,
    },
    Verify {
        /// Path to the binary image file to verify
        #[arg(short, long)]
        file: String,
        /// Start address to verify the image (hex format, e.g., 0x00000000)
        #[arg(short, long, value_parser = parse_hex, default_value = "0x00000000")]
        address: u32,
    },
    /// Read from a memory address
    ReadBytes {
        /// Memory address to read from (hex format, e.g., 0x20000000)
        #[arg(value_parser = parse_hex)]
        address: u32,
        /// Length of data to read in bytes (default is 4 bytes)
        #[arg(short, long, default_value = "4")]
        length: u32,
    },
    ReadWord {
        /// Memory address to read from (hex format, e.g., 0x20000000)
        #[arg(value_parser = parse_hex)]
        address: u32,
    },
    ReadWords {
        /// Memory address to read from (hex format, e.g., 0x20000000)
        #[arg(value_parser = parse_hex)]
        address: u32,
        /// Number of words to read (default is 1 word)
        #[arg(short, long, default_value = "1")]
        length: u32,
    },
    /// Write to a memory address
    Write {
        /// Memory address to write to (hex format, e.g., 0x20000000)
        #[arg(value_parser = parse_hex)]
        address: u32,
        /// Value to write (hex format, e.g., 0x12345678)
        #[arg(value_parser = parse_hex)]
        value: u32,
    },
    /// Read a CPU register
    ReadReg {
        /// Register name (r0, r1, ..., r15, sp, lr, pc, xpsr) or index (0-16)
        register: String,
    },
    /// Read the Program Counter (PC) register
    ReadPc,
    /// Read all CPU registers
    ReadAll,
    /// Brute-force memory read/write test over a word range in SRAM
    Test {
        /// Start address (hex, e.g. 0x20000000) – MUST be in SRAM to avoid flash/ peripheral side-effects
        #[arg(value_parser = parse_hex, default_value = "0x20000000")]
        start: u32,
        /// Number of 32-bit words to test
        #[arg(short, long, default_value = "16")]
        words: u32,
    },
    /// Replay a debug sequence log (OpenOCD style) and replicate register/memory accesses
    Replay {
        /// Path to the log file containing lines like 'target_read_u32' / 'target_write_u32'
        #[arg(value_parser)]
        file: String,
        /// If set, validate read values against the log (fail on mismatch)
        #[arg(long)]
        verify: bool,
        /// Optional artificial delay in ms between operations
        #[arg(long, default_value = "0")]
        delay_ms: u64,
    },
    /// Manage hardware breakpoints via the FPB unit
    Bp(BreakpointArgs),
    Step,
}

#[derive(Args)]
struct BreakpointArgs {
    /// Breakpoint address to operate on (hex, e.g. 0x08000100)
    #[arg(value_parser = parse_hex, value_name = "ADDRESS")]
    address: Option<u32>,
    /// Specific comparator slot to use (0-based)
    #[arg(short = 's', long = "slot")]
    slot: Option<u8>,
    /// Clear breakpoint instead of setting it
    #[arg(long)]
    clear: bool,
    /// List current comparator slots
    #[arg(long)]
    list: bool,
}

fn parse_hex(s: &str) -> Result<u32, std::num::ParseIntError> {
    if s.starts_with("0x") || s.starts_with("0X") {
        u32::from_str_radix(&s[2..], 16)
    } else {
        s.parse::<u32>()
    }
}

/// Extract hex value after a given pattern in a string
fn extract_after<'a>(line: &'a str, pattern: &str) -> Option<&'a str> {
    if let Some(pos) = line.find(pattern) {
        let after = &line[pos + pattern.len()..];
        // Skip whitespace and comma, find the hex value
        let trimmed = after.trim_start_matches([' ', ',']).trim_start();
        if let Some(end) = trimmed.find([' ', ',', '\n', '\r']) {
            Some(&trimmed[..end])
        } else {
            Some(trimmed)
        }
    } else {
        None
    }
}

fn parse_register_name(reg_name: &str) -> Result<u32, String> {
    match reg_name.to_lowercase().as_str() {
        "r0" => Ok(registers::R0),
        "r1" => Ok(registers::R1),
        "r2" => Ok(registers::R2),
        "r3" => Ok(registers::R3),
        "r4" => Ok(registers::R4),
        "r5" => Ok(registers::R5),
        "r6" => Ok(registers::R6),
        "r7" => Ok(registers::R7),
        "r8" => Ok(registers::R8),
        "r9" => Ok(registers::R9),
        "r10" => Ok(registers::R10),
        "r11" => Ok(registers::R11),
        "r12" => Ok(registers::R12),
        "r13" | "sp" => Ok(registers::SP),
        "r14" | "lr" => Ok(registers::LR),
        "r15" | "pc" => Ok(registers::PC),
        "xpsr" | "psr" => Ok(registers::XPSR),
        _ => {
            // Try parsing as a number
            if let Ok(index) = reg_name.parse::<u32>() {
                if index <= 16 {
                    Ok(index)
                } else {
                    Err(format!("Register index {} out of range (0-16)", index))
                }
            } else {
                Err(format!("Unknown register: {}", reg_name))
            }
        }
    }
}

fn get_register_name(reg_index: u32) -> &'static str {
    match reg_index {
        0x00 => "R0",
        0x01 => "R1",
        0x02 => "R2",
        0x03 => "R3",
        0x04 => "R4",
        0x05 => "R5",
        0x06 => "R6",
        0x07 => "R7",
        0x08 => "R8",
        0x09 => "R9",
        0x0a => "R10",
        0x0b => "R11",
        0x0c => "R12",
        0x0d => "SP",
        0x0e => "LR",
        0x0f => "PC",
        0x10 => "XPSR",
        _ => "UNKNOWN",
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "cli")]
    {
        let cli = Cli::parse();

        // Set up logging based on verbosity
        if cli.verbose {
            tracing::subscriber
                ::set_global_default(
                    FmtSubscriber::builder()
                        .with_max_level(tracing::Level::DEBUG)
                        .with_target(true)
                        .finish()
                )
                .expect("Failed to set global default subscriber");
        } else {
            tracing::subscriber
                ::set_global_default(
                    FmtSubscriber::builder()
                        .with_max_level(tracing::Level::INFO)
                        .without_time()
                        .with_target(false)
                        .with_level(false)
                        .finish()
                )
                .expect("Failed to set global default subscriber");
        }

        // Create the serial loader
        let mut debug = match loader::SerialLoader::new(None, cli.baud) {
            Ok(loader) => {
                info!("Connected to {} at {} baud", cli.port, cli.baud);
                loader
            }
            Err(e) => {
                einfo!("Failed to connect to {}: {}", cli.port, e);
                std::process::exit(1);
            }
        };
        let mut mspm0_info: Option<Mspm0FlashBank> = None;
        // Execute the command
        let result = match cli.command {
            Commands::Info => {
                info!("Reading target device information...");
                mspm0_info = match mspm0_probe(&mut debug) {
                    Ok(info) => Some(info),
                    Err(e) => {
                        einfo!("Failed to probe target: {}", e);
                        None
                    }
                };
                if let Some(info) = &mspm0_info {
                    info!("Device ID: 0x{:08X}", info.did);
                    info!("Trace ID: 0x{:08X}", info.traceid);
                    info!("  Version: {}", info.version);
                    info!("  Name: {}", info.name);
                    info!("Data Flash Size: {} KB", info.data_flash_size_kb);
                    info!("Flash Size: {} KB", info.main_flash_size_kb);
                    info!("Flash Banks: {}", info.main_flash_num_banks);
                    info!("Sector Size: {} bytes", info.sector_size);
                    info!("SRAM Size: {} KB", info.sram_size_kb);
                    info!("Flash Word Size: {} bytes", info.flash_word_size_bytes);
                    info!(
                        "Protection Registers: {} at 0x{:08X}",
                        info.protect_reg_count,
                        info.protect_reg_base
                    );
                    info!("Flash Version: {}", info.flash_version);
                } else {
                    einfo!("No device information available");
                }
                Ok(())
            }
            Commands::Halt => {
                info!("Halting target processor...");
                debug.halt()
            }
            Commands::Resume => {
                info!("Resuming target processor...");
                debug.resume()
            }
            Commands::Erase { first, last } => {
                info!("Erasing flash sectors from 0x{:08X} to 0x{:08X}...", first, last);
                //run mspm0 probe if we haven't already
                if mspm0_info.is_none() {
                    mspm0_info = match mspm0_probe(&mut debug) {
                        Ok(info) => Some(info),
                        Err(e) => {
                            einfo!("Failed to probe target: {}", e);
                            None
                        }
                    };
                }
                if let Some(info) = mspm0_info {
                    match mspm0_erase(&mut debug, info, first, last) {
                        Ok(_) => Ok(()),
                        Err(e) => Err(e.into()),
                    }
                } else {
                    Err("Target device not probed. Run 'info' command first.".into())
                }
            }
            Commands::Flash { file, address } => {
                info!("Flashing image from {} to address 0x{:08X}...", file, address);
                if mspm0_info.is_none() {
                    mspm0_info = match mspm0_probe(&mut debug) {
                        Ok(info) => Some(info),
                        Err(e) => {
                            einfo!("Failed to probe target: {}", e);
                            None
                        }
                    };
                }
                if let Some(info) = mspm0_info {
                    mspm0_flash(&mut debug, info.clone(), &file, "hex");
                    match verify_flash(&mut debug, &info, &file, "hex") {
                        Ok(_) => info!("Firmware flashed and verified successfully."),
                        Err(e) => einfo!("Firmware verification failed: {}", e),
                    }
                } else {
                    return Err("Target device not probed. Run 'info' command first.".into());
                }
                Ok(())
            }
            Commands::Verify { file, address } => {
                info!("Verifying image from {} at address 0x{:08X}...", file, address);
                if mspm0_info.is_none() {
                    mspm0_info = match mspm0_probe(&mut debug) {
                        Ok(info) => Some(info),
                        Err(e) => {
                            einfo!("Failed to probe target: {}", e);
                            None
                        }
                    };
                }
                if let Some(info) = mspm0_info {
                    match verify_flash(&mut debug, &info, &file, "hex") {
                        Ok(_) => Ok(()),
                        Err(e) => Err(e.into()),
                    }
                } else {
                    Err("Target device not probed. Run 'info' command first.".into())
                }
            }
            Commands::ReadBytes { address, length } => {
                info!("Reading from address 0x{:08X}...", address);
                match debug.read_bytes(address, length) {
                    Ok(value) => {
                        info!(
                            "0x{:08X}: {}",
                            address,
                            value
                                .iter()
                                .map(|b| format!("{:02X}", b))
                                .collect::<Vec<_>>()
                                .join(" ")
                        );
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            }
            Commands::ReadWord { address } => {
                info!("Reading word from address 0x{:08X}...", address);
                match debug.read_word(address) {
                    Ok(value) => {
                        info!("0x{:08X}: 0x{:08X}", address, value);
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            }
            Commands::ReadWords { address, length } => {
                info!("Reading {} words from address 0x{:08X}...", length, address);
                match debug.read_words(address, length) {
                    Ok(values) => {
                        info!("0x{:08X}: {}", address, values);
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            }
            Commands::Write { address, value } => {
                info!("Writing 0x{:08X} to address 0x{:08X}...", value, address);
                debug.write_word(address, value)
            }
            Commands::ReadReg { register } =>
                match parse_register_name(&register) {
                    Ok(reg_index) => {
                        info!("Reading register {}...", get_register_name(reg_index));
                        match debug.read_register(reg_index) {
                            Ok(value) => {
                                info!("{}: 0x{:08X}", get_register_name(reg_index), value);
                                Ok(())
                            }
                            Err(e) => Err(e),
                        }
                    }
                    Err(e) => {
                        einfo!("Error: {}", e);
                        std::process::exit(1);
                    }
                }
            Commands::ReadPc => {
                info!("Reading Program Counter...");
                match debug.read_pc_register() {
                    Ok(value) => {
                        info!("PC: 0x{:08X}", value);
                        Ok(())
                    }
                    Err(e) => Err(e),
                }
            }
            Commands::ReadAll => {
                info!("Reading all CPU registers...");
                let mut errors = Vec::new();

                // Read all registers R0-R15 and XPSR
                for reg_index in 0..=16 {
                    match debug.read_register(reg_index) {
                        Ok(value) => {
                            info!("{}: 0x{:08X}", get_register_name(reg_index), value);
                        }
                        Err(e) => {
                            errors.push(
                                format!("Failed to read {}: {}", get_register_name(reg_index), e)
                            );
                        }
                    }
                    // Small delay between reads
                    thread::sleep(Duration::from_millis(10));
                }

                if !errors.is_empty() {
                    for error in errors {
                        einfo!("Error: {}", error);
                    }
                    Err("Some register reads failed".into())
                } else {
                    Ok(())
                }
            }
            Commands::Test { start, words } => {
                use std::time::Instant;
                info!(
                    "Running memory R/W test: start=0x{:08X}, words={} ({} bytes)",
                    start,
                    words,
                    words * 4
                );
                // Assumption: caller chooses safe SRAM region. We use a deterministic pattern.
                let pattern_seed: u32 = 0xa5a50000;
                let mut failures: u32 = 0;
                let began = Instant::now();
                for i in 0..words {
                    let addr = start.wrapping_add(i * 4);
                    let write_val = pattern_seed ^ i; // Simple varying pattern
                    if let Err(e) = debug.write_word(addr, write_val) {
                        einfo!(
                            "WRITE FAIL addr=0x{:08X} expected=0x{:08X} err={}",
                            addr,
                            write_val,
                            e
                        );
                        failures += 1;
                        continue;
                    }
                    // Short delay to let target settle if needed
                    std::thread::sleep(Duration::from_millis(2));
                    match debug.read_word(addr) {
                        Ok(read_val) => {
                            if read_val != write_val {
                                einfo!(
                                    "MISMATCH addr=0x{:08X} wrote=0x{:08X} read=0x{:08X}",
                                    addr,
                                    write_val,
                                    read_val
                                );
                                failures += 1;
                            } else if cli.verbose {
                                info!("OK addr=0x{:08X} value=0x{:08X}", addr, write_val);
                            }
                        }
                        Err(e) => {
                            einfo!(
                                "READ FAIL addr=0x{:08X} expected=0x{:08X} err={}",
                                addr,
                                write_val,
                                e
                            );
                            failures += 1;
                        }
                    }
                }
                let elapsed = began.elapsed();
                if failures == 0 {
                    info!(
                        "Memory test PASSED for {} words ({} bytes) in {:.2?}",
                        words,
                        words * 4,
                        elapsed
                    );
                    Ok(())
                } else {
                    Err(
                        format!(
                            "Memory test FAILED: {} / {} words had errors (elapsed {:.2?})",
                            failures,
                            words,
                            elapsed
                        ).into()
                    )
                }
            }
            Commands::Replay { file, verify, delay_ms } => {
                use std::{ fs::File, io::{ BufRead, BufReader } };
                info!("Replaying sequence from {} (verify={}, delay={}ms)", file, verify, delay_ms);
                let f = match File::open(&file) {
                    Ok(f) => f,
                    Err(e) => {
                        return Err(format!("Failed to open replay file: {}", e).into());
                    }
                };
                let reader = BufReader::new(f);
                let mut line_num: usize = 0;
                let mut failures: u32 = 0;
                for line_result in reader.lines() {
                    line_num += 1;
                    let line = match line_result {
                        Ok(l) => l,
                        Err(e) => {
                            einfo!("Line {}: read error {}", line_num, e);
                            failures += 1;
                            continue;
                        }
                    };
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    // Expect patterns:
                    // target_read_u32(): address: 0xAAAAAAA, value: 0xVVVVVVVV
                    // target_write_u32(): address: 0xAAAAAAA, value: 0xVVVVVVVV
                    // target_write_buffer(): writing buffer of <n> byte at 0xADDR
                    if trimmed.contains("target_read_u32()") {
                        // parse address & value
                        if
                            let (Some(addr_hex), Some(val_hex)) = (
                                extract_after(trimmed, "address:"),
                                extract_after(trimmed, "value:"),
                            )
                        {
                            if
                                let (Ok(addr), Ok(expected)) = (
                                    parse_hex(addr_hex),
                                    parse_hex(val_hex),
                                )
                            {
                                match debug.read_word(addr) {
                                    Ok(actual) => {
                                        if verify && actual != expected {
                                            einfo!(
                                                "Line {} READ mismatch addr=0x{:08X} expected=0x{:08X} got=0x{:08X}",
                                                line_num,
                                                addr,
                                                expected,
                                                actual
                                            );
                                            failures += 1;
                                        } else if cli.verbose {
                                            info!(
                                                "READ  addr=0x{:08X} value=0x{:08X}",
                                                addr,
                                                actual
                                            );
                                        }
                                    }
                                    Err(e) => {
                                        einfo!(
                                            "Line {} READ failed addr=0x{:08X} err={}",
                                            line_num,
                                            addr,
                                            e
                                        );
                                        failures += 1;
                                    }
                                }
                            }
                        }
                    } else if trimmed.contains("target_write_u32()") {
                        if
                            let (Some(addr_hex), Some(val_hex)) = (
                                extract_after(trimmed, "address:"),
                                extract_after(trimmed, "value:"),
                            )
                        {
                            if
                                let (Ok(addr), Ok(value)) = (
                                    parse_hex(addr_hex),
                                    parse_hex(val_hex),
                                )
                            {
                                if let Err(e) = debug.write_word(addr, value) {
                                    einfo!(
                                        "Line {} WRITE failed addr=0x{:08X} value=0x{:08X} err={}",
                                        line_num,
                                        addr,
                                        value,
                                        e
                                    );
                                    failures += 1;
                                } else if cli.verbose {
                                    info!("WRITE addr=0x{:08X} value=0x{:08X}", addr, value);
                                }
                            }
                        }
                    } else if trimmed.contains("target_write_buffer()") {
                        // Format: writing buffer of <n> byte at 0xADDR (we can't replicate content from log alone)
                        if let Some(addr_hex) = trimmed.split_whitespace().last() {
                            if let Ok(addr) = parse_hex(addr_hex) {
                                // Placeholder: unknown actual buffer content; we could skip or write zeros
                                if cli.verbose {
                                    info!(
                                        "SKIP buffer write at 0x{:08X} (content not in log)",
                                        addr
                                    );
                                }
                            }
                        }
                    } else {
                        if cli.verbose {
                            info!("Line {}: unrecognized entry skipped", line_num);
                        }
                    }
                    if delay_ms > 0 {
                        std::thread::sleep(std::time::Duration::from_millis(delay_ms));
                    }
                }
                if failures == 0 {
                    info!("Replay completed successfully");
                    Ok(())
                } else {
                    Err(format!("Replay completed with {} failures", failures).into())
                }
            }
            Commands::Bp(args) => {
                if args.list {
                    let slots = debug.list_breakpoints()?;
                    for (slot, raw) in slots {
                        if let Some(addr) = loader::SerialLoader::decode_breakpoint_raw(raw) {
                            info!("Slot {}: ENABLED at 0x{:08X} (raw 0x{:08X})", slot, addr, raw);
                        } else if cli.verbose {
                            info!("Slot {}: disabled", slot);
                        }
                    }
                    Ok(())
                } else if args.clear {
                    let (cleared_slot, previous) = debug.clear_breakpoint(args.slot, args.address)?;
                    if let Some(addr) = previous {
                        info!(
                            "Cleared breakpoint slot {} (previously 0x{:08X})",
                            cleared_slot,
                            addr
                        );
                    } else {
                        info!("Cleared breakpoint slot {}", cleared_slot);
                    }
                    Ok(())
                } else {
                    let addr = args.address.ok_or(
                        "Breakpoint address required. Provide ADDRESS or use --list/--clear"
                    )?;
                    debug.halt()?;
                    let (slot, raw) = debug.set_breakpoint(addr, args.slot)?;
                    let display_addr = loader::SerialLoader
                        ::decode_breakpoint_raw(raw)
                        .unwrap_or(addr);
                    info!(
                        "Set breakpoint at 0x{:08X} using slot {} (raw 0x{:08X})",
                        display_addr,
                        slot,
                        raw
                    );
                    debug.resume()?;
                    Ok(())
                }
            }
            Commands::Step => {
                info!("Single stepping one instruction...");
                debug.step(true)
            }
        };

        match result {
            Ok(_) => {
                if cli.verbose {
                    info!("Command completed successfully");
                }
                Ok(())
            }
            Err(e) => {
                einfo!("Command failed: {}", e);
                std::process::exit(1);
            }
        }
    }
    #[cfg(feature = "socket")]
    {
        use axum::routing::get;
        use socketioxide::SocketIo;
        tracing::subscriber
            ::set_global_default(
                FmtSubscriber::builder().with_max_level(tracing::Level::INFO).finish()
            )
            .expect("Failed to set global default subscriber");
        let (socketio_layer, io) = SocketIo::new_layer();
        io.ns("/", socketio::on_connect);
        let app = axum::Router
            ::new()
            .route(
                "/",
                get(|| async { "alive" })
            )
            .layer(socketio_layer);
        let listener = tokio::net::TcpListener::bind("0.0.0.0:8537").await.unwrap();
        info!("SocketIO server listening on http://0.0.0.0:8537");
        axum::serve(listener, app).await.unwrap();
        Ok(())
    }
}
