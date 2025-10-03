# ARM Cortex-M SWD Debugger CLI

A command-line interface for debugging ARM Cortex-M processors via SWD (Serial Wire Debug) protocol over serial communication.

## Features

- Get target device information (Device ID, Flash size, SRAM size, etc.)
- Halt and resume target processor
- Flash memory operations (erase sectors, program binary files)
- Read/write memory addresses (bytes, words, multiple words)
- Read CPU registers (R0-R15, SP, LR, PC, XPSR)
- Memory testing capabilities for SRAM regions
- Debug sequence replay from OpenOCD-style logs
- Support for hexadecimal and decimal input formats
- Verbose logging support

## Installation

```bash
cargo build --release
```

## Usage

### Basic Commands

```bash
# Show help
./target/release/swd-debugger --help

# Get target device information
./target/release/swd-debugger info

# Halt the target processor
./target/release/swd-debugger halt

# Resume the target processor
./target/release/swd-debugger resume

# Erase flash sectors
./target/release/swd-debugger erase 0x00000000 0x00000FFF

# Flash a binary file
./target/release/swd-debugger flash --file firmware.hex --address 0x00000000

# Read bytes from memory address
./target/release/swd-debugger read-bytes 0x20000000 --length 16

# Read word from memory address
./target/release/swd-debugger read-word 0x20000000

# Read multiple words from memory
./target/release/swd-debugger read-words 0x20000000 --length 4

# Write to memory address
./target/release/swd-debugger write 0x20000000 0x12345678

# Read a specific register
./target/release/swd-debugger read-reg pc
./target/release/swd-debugger read-reg r0
./target/release/swd-debugger read-reg sp

# Read Program Counter
./target/release/swd-debugger read-pc

# Read all registers
./target/release/swd-debugger read-all

# Memory test (SRAM only)
./target/release/swd-debugger test 0x20000000 --words 16

# Replay debug sequence
./target/release/swd-debugger replay debug_sequence.log --verify
```

### Detailed Commands

#### Device Information
```bash
# Get comprehensive device information
./target/release/swd-debugger info
```
This command retrieves device ID, trace ID, flash size, SRAM size, and other target-specific information.

#### Flash Operations
```bash
# Erase flash sectors (inclusive range)
./target/release/swd-debugger erase <first_address> <last_address>
./target/release/swd-debugger erase 0x00000000 0x00000FFF

# Flash binary file to target
./target/release/swd-debugger flash --file <path> [--address <start_address>]
./target/release/swd-debugger flash --file firmware.hex --address 0x00000000
```

#### Memory Operations
```bash
# Read raw bytes from memory
./target/release/swd-debugger read-bytes <address> [--length <bytes>]
./target/release/swd-debugger read-bytes 0x20000000 --length 16

# Read single 32-bit word
./target/release/swd-debugger read-word <address>
./target/release/swd-debugger read-word 0x20000000

# Read multiple 32-bit words
./target/release/swd-debugger read-words <address> [--length <word_count>]
./target/release/swd-debugger read-words 0x20000000 --length 4

# Write 32-bit word to memory
./target/release/swd-debugger write <address> <value>
./target/release/swd-debugger write 0x20000000 0x12345678
```

#### Testing and Debugging
```bash
# Memory read/write test (SRAM regions only)
./target/release/swd-debugger test [<start_address>] [--words <count>]
./target/release/swd-debugger test 0x20000000 --words 16

# Replay debug sequence from log file
./target/release/swd-debugger replay <log_file> [--verify] [--delay-ms <ms>]
./target/release/swd-debugger replay debug_sequence.log --verify --delay-ms 10
```

The `test` command performs a comprehensive read/write test on SRAM memory to verify connectivity and data integrity. The `replay` command can execute sequences of memory operations from OpenOCD-style debug logs.

### Options

- `--port, -p`: Serial port path (default: `/dev/tty.usbmodem1234561`)
- `--baud, -b`: Baud rate (default: `115200`)
- `--verbose, -v`: Enable verbose output

### Examples

```bash
# Use different serial port
./target/release/swd-debugger -p /dev/ttyUSB0 halt

# Use different baud rate with verbose output
./target/release/swd-debugger -b 9600 -v read-all

# Read memory with custom port
./target/release/swd-debugger -p /dev/ttyACM0 read-word 0x08000000

# Flash firmware with verbose output
./target/release/swd-debugger -v flash --file main.hex

# Run memory test on custom SRAM range
./target/release/swd-debugger test 0x20001000 --words 32
```

### Register Names

The following register names are supported:

- `r0` - `r15`: General purpose registers
- `sp` or `r13`: Stack Pointer
- `lr` or `r14`: Link Register
- `pc` or `r15`: Program Counter
- `xpsr` or `psr`: Program Status Register

You can also use numeric indices (0-16).

### Number Formats

Both hexadecimal (with `0x` prefix) and decimal numbers are supported:

```bash
# Hexadecimal
./target/release/swd-debugger read-word 0x20000000
./target/release/swd-debugger write 0x20000000 0x12345678

# Decimal
./target/release/swd-debugger read-word 536870912
./target/release/swd-debugger write 536870912 305419896
```

## Error Handling

The CLI provides clear error messages for:

- Serial port connection failures
- Invalid register names or memory addresses
- Flash operation failures (erase/program)
- Device probe and identification issues
- Memory test failures and data mismatches
- Debug sequence replay errors
- Communication timeouts
- Protocol errors

Use the `--verbose` flag for detailed debugging information.

## Architecture

The project consists of several modules:

- `main.rs`: CLI interface and command handling
- `loader.rs`: Serial communication and SWD protocol implementation
- `protocol.rs`: Low-level protocol frame handling
- `serial.rs`: Serial port utilities
- `msp_target.rs`: Target-specific operations for MSP microcontrollers
- `image_reader.rs`: Binary image file parsing and handling
- `image.rs`: Image data structures and utilities
- `models.rs`: Data models and structures
- `socketio.rs`: Socket.IO server implementation (optional feature)

## Dependencies

- `clap`: Command-line argument parsing
- `serialport`: Serial communication
- `tracing`: Logging framework
- `crc`: CRC calculation for protocol integrity
- `tokio`: Async runtime for Socket.IO server (optional)
- `axum`: Web framework for Socket.IO server (optional)
- `socketioxide`: Socket.IO implementation (optional)

## Build Features

The project supports optional build features:

```bash
# Build CLI version only (default)
cargo build --release

# Build with Socket.IO server support
cargo build --release --features socket

# Build CLI version explicitly  
cargo build --release --features cli
```

When built with the `socket` feature, the application runs as a Socket.IO server on port 8537 instead of a CLI tool.
