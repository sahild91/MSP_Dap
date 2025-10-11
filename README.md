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
swd-debugger --help

# Get target device information
swd-debugger info

# Halt the target processor
swd-debugger halt

# Resume the target processor
swd-debugger resume

# Erase flash sectors
swd-debugger erase 0x00000000 0x00000FFF

# Flash a binary file
swd-debugger flash --file firmware.hex --address 0x00000000

# Read bytes from memory address
swd-debugger read-bytes 0x20000000 --length 16

# Read word from memory address
swd-debugger read-word 0x20000000

# Read multiple words from memory
swd-debugger read-words 0x20000000 --length 4

# Write to memory address
swd-debugger write 0x20000000 0x12345678

# Read a specific register
swd-debugger read-reg pc
swd-debugger read-reg r0
swd-debugger read-reg sp

# Read Program Counter
swd-debugger read-pc

# Read all registers
swd-debugger read-all

# Memory test (SRAM only)
swd-debugger test 0x20000000 --words 16

# Replay debug sequence
swd-debugger replay debug_sequence.log --verify
```

### Detailed Commands

#### Device Information
```bash
# Get comprehensive device information
swd-debugger info
```
This command retrieves device ID, trace ID, flash size, SRAM size, and other target-specific information.

#### Flash Operations
```bash
# Erase flash sectors (inclusive range)
swd-debugger erase <first_address> <last_address>
swd-debugger erase 0x00000000 0x00000FFF

# Flash binary file to target
swd-debugger flash --file <path> [--address <start_address>]
swd-debugger flash --file firmware.hex --address 0x00000000
```

#### Memory Operations
```bash
# Read raw bytes from memory
swd-debugger read-bytes <address> [--length <bytes>]
swd-debugger read-bytes 0x20000000 --length 16

# Read single 32-bit word
swd-debugger read-word <address>
swd-debugger read-word 0x20000000

# Read multiple 32-bit words
swd-debugger read-words <address> [--length <word_count>]
swd-debugger read-words 0x20000000 --length 4

# Write 32-bit word to memory
swd-debugger write <address> <value>
swd-debugger write 0x20000000 0x12345678
```

#### Hardware Breakpoints (FPB)

Use the built-in `bp` command to manage hardware breakpoints via the Flash Patch and Breakpoint (FPB) unit.

```bash
# Set breakpoint at 0x08000100 (auto-select free slot)
swd-debugger bp 0x08000100

# Set breakpoint using a specific comparator slot
swd-debugger bp 0x08000100 --slot 1

# Clear a breakpoint (by slot or address)
swd-debugger bp --clear --slot 1
swd-debugger bp --clear 0x08000100

# List current FPB slots
swd-debugger bp --list
```

Hardware breakpoints can also be configured manually by reading and writing to the FPB registers.

**FPB Register Addresses:**
- `0xE0002000`: FP_CTRL (FPB Control register)
- `0xE0002008`: FP_COMP0 (Breakpoint comparator 0)
- `0xE000200C`: FP_COMP1 (Breakpoint comparator 1)
- `0xE0002010`: FP_COMP2 (Breakpoint comparator 2)
- `0xE0002014`: FP_COMP3 (Breakpoint comparator 3)
- `0xE0002018`: FP_COMP4 (Breakpoint comparator 4)
- `0xE000201C`: FP_COMP5 (Breakpoint comparator 5)
- `0xE0002020`: FP_COMP6 (Breakpoint comparator 6)
- `0xE0002024`: FP_COMP7 (Breakpoint comparator 7)

```bash
# Enable FPB unit
swd-debugger write 0xE0002000 0x3

# Set hardware breakpoint at address 0x00001234 using FP_COMP0
swd-debugger write 0xE0002008 0x00001235

# Read FP_COMP0 to verify breakpoint is set
swd-debugger read-word 0xE0002008
# Expected output: 0x00001235 (address | enable bit)

# Read FPB Control register
swd-debugger read-word 0xE0002000

# Read all comparator registers individually
swd-debugger read-word 0xE0002008  # FP_COMP0
swd-debugger read-word 0xE000200C  # FP_COMP1
swd-debugger read-word 0xE0002010  # FP_COMP2
swd-debugger read-word 0xE0002014  # FP_COMP3
swd-debugger read-word 0xE0002018  # FP_COMP4
swd-debugger read-word 0xE000201C  # FP_COMP5
swd-debugger read-word 0xE0002020  # FP_COMP6
swd-debugger read-word 0xE0002024  # FP_COMP7

# Clear breakpoint (disable FP_COMP0)
swd-debugger write 0xE0002008 0x0

# Set breakpoint at 0x08000100 using FP_COMP1
swd-debugger write 0xE000200C 0x08000101
```

**Breakpoint Register Format (FP_COMPx):**
- Bits 31-2: Breakpoint address (must be halfword-aligned)
- Bit 1: Reserved
- Bit 0: Enable (1 = enabled, 0 = disabled)

**Notes:**
- Cortex-M0+ typically supports 4 hardware breakpoints
- Cortex-M3/M4 typically supports 6-8 hardware breakpoints
- The breakpoint triggers when PC matches the configured address
- Breakpoint address must be OR'd with 0x1 to enable (set bit 0)
- To disable, write 0x0 to the comparator register

#### Testing and Debugging
```bash
# Memory read/write test (SRAM regions only)
swd-debugger test [<start_address>] [--words <count>]
swd-debugger test 0x20000000 --words 16

# Replay debug sequence from log file
swd-debugger replay <log_file> [--verify] [--delay-ms <ms>]
swd-debugger replay debug_sequence.log --verify --delay-ms 10
```

The `test` command performs a comprehensive read/write test on SRAM memory to verify connectivity and data integrity. The `replay` command can execute sequences of memory operations from OpenOCD-style debug logs.

### Options

- `--port, -p`: Serial port path (default: `/dev/tty.usbmodem1234561`)
- `--baud, -b`: Baud rate (default: `115200`)
- `--verbose, -v`: Enable verbose output

### Examples

```bash
# Use different serial port
swd-debugger -p /dev/ttyUSB0 halt

# Use different baud rate with verbose output
swd-debugger -b 9600 -v read-all

# Read memory with custom port
swd-debugger -p /dev/ttyACM0 read-word 0x08000000

# Flash firmware with verbose output
swd-debugger -v flash --file main.hex

# Run memory test on custom SRAM range
swd-debugger test 0x20001000 --words 32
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
swd-debugger read-word 0x20000000
swd-debugger write 0x20000000 0x12345678

# Decimal
swd-debugger read-word 536870912
swd-debugger write 536870912 305419896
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
