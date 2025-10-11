use crate::models::*;
use crate::protocol::{ ProtocolHandler, SWDCommand };
use serialport::{ DataBits, FlowControl, Parity, SerialPort, StopBits };
use std::io::{ Error as IoError, ErrorKind, Write };
use std::time::{ Duration, Instant };
use tracing::{ debug, error, info, warn };

pub const TARGET_PID: u16 = 0x8055; // Change this to your specific device PID

const FP_CTRL_ENABLE_BITS: u32 = 0x3;
const FPB_ADDRESS_LIMIT: u32 = 0x1fff_ffff;
const FPB_COMPARATORS: [u32; 8] = [
    cortex_m::FP_COMP0,
    cortex_m::FP_COMP1,
    cortex_m::FP_COMP2,
    cortex_m::FP_COMP3,
    cortex_m::FP_COMP4,
    cortex_m::FP_COMP5,
    cortex_m::FP_COMP6,
    cortex_m::FP_COMP7,
];

const DEFAULT_MONITOR_INTERVAL_MS: u64 = 500;

pub fn is_device_connected(pid: u16) -> bool {
    let ports = serialport::available_ports().unwrap_or_else(|_| {
        debug!("No serial ports found");
        vec![]
    });
    for port in ports {
        if let serialport::SerialPortType::UsbPort(ref usb_info) = port.port_type {
            if usb_info.pid == pid {
                return true;
            }
        }
    }
    false
}

pub struct SerialLoader {
    port: Option<Box<dyn SerialPort>>,
    cached_dhcsr: u32,
}

#[derive(Debug, Clone)]
pub struct MonitorState {
    pub dhcsr: u32,
    pub dfsr: u32,
    pub halted: bool,
    pub pc: Option<u32>,
    pub sp: Option<u32>,
    pub xpsr: Option<u32>,
}

impl SerialLoader {
    /// Create a new ARM debug serial connection
    pub fn new(
        port_name: Option<&str>,
        baud_rate: u32
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let final_port_name = if port_name.is_none() {
            let ports = serialport::available_ports()?;
            debug!("Available serial ports:");
            if ports.is_empty() {
                warn!("No serial ports found");
                return Ok(SerialLoader {
                    port: None,
                    cached_dhcsr: cortex_m::DBGKEY | cortex_m::C_DEBUGEN,
                });
            }
            debug!("number of ports: {}", ports.len());
            let mut found_port_name = None;
            for port in &ports {
                match port.port_type {
                    serialport::SerialPortType::UsbPort(ref usb_info) => {
                        if usb_info.pid == TARGET_PID {
                            found_port_name = Some(port.port_name.clone());
                            info!("Found matching USB serial port: {}", port.port_name);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            match found_port_name {
                Some(name) => name,
                None => {
                    warn!("No matching USB serial port found");
                    return Ok(SerialLoader {
                        port: None,
                        cached_dhcsr: cortex_m::DBGKEY | cortex_m::C_DEBUGEN,
                    });
                }
            }
        } else {
            port_name.unwrap().to_string()
        };
        let port = serialport
            ::new(final_port_name, baud_rate)
            .timeout(Duration::from_millis(1000))
            .data_bits(DataBits::Eight)
            .flow_control(FlowControl::None)
            .parity(Parity::None)
            .stop_bits(StopBits::One)
            .open()?;

        Ok(SerialLoader {
            port: Some(port),
            cached_dhcsr: cortex_m::DBGKEY | cortex_m::C_DEBUGEN,
        })
    }

    //close the port
    pub fn close(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.port = None;
        self.cached_dhcsr = cortex_m::DBGKEY | cortex_m::C_DEBUGEN;
        // Port will be dropped when the struct is dropped
        debug!("Serial port closed successfully");
        Ok(())
    }

    //reconnect the port
    pub fn reconnect(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.close()?;
        let ports = serialport::available_ports()?;
        debug!("Available serial ports:");
        if ports.is_empty() {
            return Err("No serial ports found".into());
        }
        debug!("number of ports: {}", ports.len());
        let mut found_port_name = None;
        for port in &ports {
            match port.port_type {
                serialport::SerialPortType::UsbPort(ref usb_info) => {
                    if usb_info.pid == TARGET_PID {
                        found_port_name = Some(port.port_name.clone());
                        info!("Found matching USB serial port: {}", port.port_name);
                        break;
                    }
                }
                _ => {}
            }
        }
        let final_port_name = found_port_name.ok_or("No matching USB serial port found")?;
        let port = serialport
            ::new(final_port_name.clone(), 115200)
            .timeout(Duration::from_millis(1000))
            .data_bits(DataBits::Eight)
            .flow_control(FlowControl::None)
            .parity(Parity::None)
            .stop_bits(StopBits::One)
            .open()?;
        self.port = Some(port);
        self.cached_dhcsr = cortex_m::DBGKEY | cortex_m::C_DEBUGEN;
        info!("Reconnected to serial port: {}", final_port_name);
        Ok(())
    }

    /// Halt the Program
    pub fn halt(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.is_halted()? {
            debug!("Target is already halted");
            return Ok(());
        }

        self.refresh_dhcsr()?;
        self.write_debug_halt_mask(cortex_m::C_HALT, 0)?;
        self.wait_for_halt(Duration::from_secs(5))?;
        self.set_maskints_for_halt()?;
        self.clear_debug_fault_status()?;
        info!("Target halted successfully");
        Ok(())
    }

    /// Check if target is halted
    pub fn is_halted(&mut self) -> Result<bool, Box<dyn std::error::Error>> {
        let dhcsr = self.refresh_dhcsr()?;
        debug!("DHCSR: 0x{:08X}", dhcsr);
        Ok((dhcsr & cortex_m::S_HALT) != 0)
    }

    /// Resume the Program
    pub fn resume(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.is_halted()? {
            debug!("Target already running");
            self.set_maskints_for_run()?;
            self.write_debug_halt_mask(
                0,
                cortex_m::C_HALT | cortex_m::C_STEP | cortex_m::C_MASKINTS
            )?;
            let interval = Duration::from_millis(DEFAULT_MONITOR_INTERVAL_MS.max(1));
            info!("Monitoring target state every {} ms until it halts...", interval.as_millis());
            return self.monitor_until_halt(interval, true);
        }

        let pc = self.read_pc_register()?;
        info!("Current PC: 0x{:08X}", pc);
        let hilo = if (pc & 0x2) != 0 {
            cortex_m::FPCR_REPLACE_BKPT_HIGH
        } else {
            cortex_m::FPCR_REPLACE_BKPT_LOW
        };
        let fpcr_value = (pc & 0x1ffffffc) | hilo | 1;
        info!("FPCR value for breakpoint check: 0x{:08X}", fpcr_value);

        if self.has_breakpoint_at(fpcr_value)? {
            info!("Breakpoint detected at PC, stepping over it...");
            self.step(true)?;
        } else {
            self.clear_debug_fault_status()?;
        }

        self.set_maskints_for_run()?;
        self.write_debug_halt_mask(0, cortex_m::C_HALT | cortex_m::C_STEP | cortex_m::C_MASKINTS)?;

        let interval = Duration::from_millis(DEFAULT_MONITOR_INTERVAL_MS.max(1));
        info!("Monitoring target state every {} ms until it halts...", interval.as_millis());
        self.monitor_until_halt(interval, true)
    }

    // Helper: Single step one instruction
    pub fn single_step(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.is_halted()? {
            return Err("Target must be halted to single step".into());
        }

        self.refresh_dhcsr()?;
        let mask_was_set = (self.cached_dhcsr & cortex_m::C_MASKINTS) != 0;

        self.set_maskints_for_step()?;
        self.write_debug_halt_mask(cortex_m::C_STEP, cortex_m::C_HALT)?;
        self.wait_for_halt(Duration::from_millis(500))?;

        if !mask_was_set {
            self.set_maskints(false)?;
        }

        self.clear_halt()?;
        let pc = self.read_pc_register()?;
        info!("PC : 0x{:08X}", pc);
        Ok(())
    }

    pub fn step(&mut self, handle_breakpoints: bool) -> Result<(), Box<dyn std::error::Error>> {
        if !self.is_halted()? {
            return Err(Self::make_error("Target must be halted before stepping"));
        }

        self.refresh_dhcsr()?;
        let pc_raw = self.read_pc_register()?;
        let pc_aligned = pc_raw & !0x1;
        debug!("Preparing step from PC 0x{:08X}", pc_raw);

        let mut temporarily_cleared_bp: Option<(u8, u32, u32)> = None;
        if handle_breakpoints {
            match self.find_breakpoint_by_address(pc_aligned) {
                Ok(Some((slot, comp_addr, raw))) => {
                    debug!("Temporarily disabling breakpoint slot {} (raw 0x{:08X})", slot, raw);
                    self.write_word(comp_addr, 0)?;
                    temporarily_cleared_bp = Some((slot, comp_addr, raw));
                }
                Ok(None) => {}
                Err(e) => warn!("Failed to inspect breakpoints before step: {}", e),
            }
        }

        let mut step_result = (|| -> Result<(), Box<dyn std::error::Error>> {
            let bkpt_inst_found = self
                .read_u16(pc_aligned)
                .map(|insn| (insn & 0xff00) == 0xbe00)
                .unwrap_or(false);

            if bkpt_inst_found {
                debug!("BKPT instruction detected at 0x{:08X}; skipping", pc_aligned);
                let next_pc = pc_aligned.wrapping_add(2) | 0x1;
                self.write_register(registers::PC, next_pc)?;
                self.clear_debug_fault_status()?;
                return Ok(());
            }

            let mask_was_set = (self.cached_dhcsr & cortex_m::C_MASKINTS) != 0;
            self.set_maskints_for_step()?;
            self.write_debug_halt_mask(cortex_m::C_STEP, cortex_m::C_HALT)?;
            self.wait_for_halt(Duration::from_millis(500))?;

            if !mask_was_set {
                self.set_maskints(false)?;
            }

            self.clear_halt()?;
            Ok(())
        })();

        if let Some((slot, comp_addr, raw)) = temporarily_cleared_bp {
            if let Err(e) = self.write_word(comp_addr, raw) {
                warn!("Failed to restore breakpoint slot {} after step: {}", slot, e);
                if step_result.is_ok() {
                    step_result = Err(e);
                }
            } else {
                debug!("Restored breakpoint slot {} after step (value 0x{:08X})", slot, raw);
            }
        }

        if step_result.is_ok() {
            let new_pc = self.read_pc_register()?;
            info!("PC after step: 0x{:08X}", new_pc);
        }

        step_result
    }

    pub fn capture_state(&mut self) -> Result<MonitorState, Box<dyn std::error::Error>> {
        let dhcsr = self.refresh_dhcsr()?;
        let dfsr = self.read_word(cortex_m::NVIC_DFSR)?;
        let halted = (dhcsr & cortex_m::S_HALT) != 0;

        let mut state = MonitorState {
            dhcsr,
            dfsr,
            halted,
            pc: None,
            sp: None,
            xpsr: None,
        };

        if halted {
            state.pc = Some(self.read_pc_register()?);
            state.sp = Some(self.read_register(registers::SP)?);
            state.xpsr = Some(self.read_register(registers::XPSR)?);
        }

        Ok(state)
    }

    pub fn monitor_until_halt(
        &mut self,
        interval: Duration,
        include_running: bool
    ) -> Result<(), Box<dyn std::error::Error>> {
        let start = Instant::now();
        let sleep_with = if interval.is_zero() { Duration::from_millis(1) } else { interval };

        loop {
            match self.capture_state() {
                Ok(snapshot) => {
                    Self::log_monitor_snapshot(
                        &snapshot,
                        start.elapsed().as_secs_f32(),
                        include_running
                    );
                    if snapshot.halted {
                        info!(
                            "Target halted after {:.3}s – stopping monitor",
                            start.elapsed().as_secs_f32()
                        );
                        break;
                    }
                }
                Err(err) => warn!("Monitor sample failed: {}", err),
            }

            std::thread::sleep(sleep_with);
        }

        Ok(())
    }

    fn log_monitor_snapshot(snapshot: &MonitorState, elapsed_secs: f32, include_running: bool) {
        let reason = Self::decode_dfsr_flags(snapshot.dfsr);
        if snapshot.halted {
            let pc = Self::format_optional_hex(snapshot.pc);
            let sp = Self::format_optional_hex(snapshot.sp);
            let xpsr = Self::format_optional_hex(snapshot.xpsr);
            info!(
                "[{elapsed:7.3}s] HALTED pc={pc} sp={sp} xpsr={xpsr} dhcsr=0x{dhcsr:08X} dfsr=0x{dfsr:08X} reason={reason}",
                elapsed = elapsed_secs,
                pc = pc.as_str(),
                sp = sp.as_str(),
                xpsr = xpsr.as_str(),
                dhcsr = snapshot.dhcsr,
                dfsr = snapshot.dfsr,
                reason = reason.as_str()
            );
        } else if include_running {
            info!(
                "[{elapsed:7.3}s] RUNNING dhcsr=0x{dhcsr:08X} dfsr=0x{dfsr:08X} reason={reason}",
                elapsed = elapsed_secs,
                dhcsr = snapshot.dhcsr,
                dfsr = snapshot.dfsr,
                reason = reason.as_str()
            );
        }
    }

    fn format_optional_hex(value: Option<u32>) -> String {
        value.map(|v| format!("0x{v:08X}")).unwrap_or_else(|| "--".to_string())
    }

    fn decode_dfsr_flags(dfsr: u32) -> String {
        let mut reasons = Vec::new();
        if (dfsr & cortex_m::DFSR_HALTED) != 0 {
            reasons.push("HALTED");
        }
        if (dfsr & cortex_m::DFSR_BKPT) != 0 {
            reasons.push("BKPT");
        }
        if (dfsr & cortex_m::DFSR_DWTTRAP) != 0 {
            reasons.push("DWTTRAP");
        }
        if (dfsr & cortex_m::DFSR_VCATCH) != 0 {
            reasons.push("VCATCH");
        }
        if (dfsr & cortex_m::DFSR_EXTERNAL) != 0 {
            reasons.push("EXTERNAL");
        }

        if reasons.is_empty() {
            "none".to_string()
        } else {
            reasons.join("|")
        }
    }

    fn refresh_dhcsr(&mut self) -> Result<u32, Box<dyn std::error::Error>> {
        let dhcsr = self.read_word(cortex_m::DCB_DHCSR)?;
        let control = dhcsr & 0x0000ffff;
        self.cached_dhcsr = cortex_m::DBGKEY | cortex_m::C_DEBUGEN | control;
        Ok(dhcsr)
    }

    fn write_debug_halt_mask(
        &mut self,
        mask_on: u32,
        mask_off: u32
    ) -> Result<(), Box<dyn std::error::Error>> {
        const STATUS_MASK: u32 = 0xffff << 16;

        self.cached_dhcsr &= !(STATUS_MASK | mask_off);
        self.cached_dhcsr |= cortex_m::DBGKEY | cortex_m::C_DEBUGEN | mask_on;
        self.write_word(cortex_m::DCB_DHCSR, self.cached_dhcsr)
    }

    fn wait_for_halt(&mut self, timeout: Duration) -> Result<(), Box<dyn std::error::Error>> {
        let deadline = Instant::now() + timeout;
        loop {
            let dhcsr = self.refresh_dhcsr()?;
            if (dhcsr & cortex_m::S_HALT) != 0 {
                return Ok(());
            }
            if Instant::now() > deadline {
                return Err("Timeout waiting for target to halt".into());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn set_maskints(&mut self, mask: bool) -> Result<(), Box<dyn std::error::Error>> {
        let currently_masked = (self.cached_dhcsr & cortex_m::C_MASKINTS) != 0;
        if currently_masked == mask {
            return Ok(());
        }

        if mask {
            self.write_debug_halt_mask(cortex_m::C_MASKINTS, 0)
        } else {
            self.write_debug_halt_mask(0, cortex_m::C_MASKINTS)
        }
    }

    fn set_maskints_for_halt(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.set_maskints(false)
    }

    fn set_maskints_for_run(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.set_maskints(false)
    }

    fn set_maskints_for_step(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.set_maskints(true)
    }

    fn clear_debug_fault_status(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let dfsr = self.read_word(cortex_m::NVIC_DFSR)?;
        if dfsr != 0 {
            self.write_word(cortex_m::NVIC_DFSR, dfsr)?;
        }
        Ok(())
    }

    fn clear_halt(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.write_debug_halt_mask(cortex_m::C_HALT, cortex_m::C_STEP)?;
        self.clear_debug_fault_status()
    }

    // Helper: Check if breakpoint exists at address
    fn has_breakpoint_at(
        &mut self,
        encoded_value: u32
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let mask = encoded_value & !0x1;

        for comp_addr in FPB_COMPARATORS {
            let comp_value = self.read_word(comp_addr)?;
            if (comp_value & 0x1) == 1 && (comp_value & !0x1) == mask {
                return Ok(true);
            }
        }

        Ok(false)
    }

    fn find_breakpoint_by_address(
        &mut self,
        address: u32
    ) -> Result<Option<(u8, u32, u32)>, Box<dyn std::error::Error>> {
        let encoded = match Self::encode_breakpoint_value(address) {
            Ok(value) => value,
            Err(_) => {
                return Ok(None);
            }
        };
        let mask = encoded & !0x1;

        for (idx, comp_addr) in FPB_COMPARATORS.iter().enumerate() {
            let comp_value = self.read_word(*comp_addr)?;
            if (comp_value & 0x1) == 1 && (comp_value & !0x1) == mask {
                return Ok(Some((idx as u8, *comp_addr, comp_value)));
            }
        }

        Ok(None)
    }

    fn ensure_fpb_enabled(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let ctrl = self.read_word(cortex_m::FP_CTRL)?;
        if (ctrl & FP_CTRL_ENABLE_BITS) != FP_CTRL_ENABLE_BITS {
            let new_value = (ctrl & !FP_CTRL_ENABLE_BITS) | FP_CTRL_ENABLE_BITS;
            self.write_word(cortex_m::FP_CTRL, new_value)?;
            info!("FPB enabled (FP_CTRL=0x{:08X})", new_value);
        }
        Ok(())
    }

    fn comparator_address(slot: u8) -> Result<u32, Box<dyn std::error::Error>> {
        FPB_COMPARATORS.get(slot as usize)
            .copied()
            .ok_or_else(|| {
                Self::make_error(
                    format!(
                        "Comparator slot {} out of range (0-{})",
                        slot,
                        FPB_COMPARATORS.len() - 1
                    )
                )
            })
    }

    fn encode_breakpoint_value(address: u32) -> Result<u32, Box<dyn std::error::Error>> {
        if (address & 0x1) != 0 {
            return Err(Self::make_error("Breakpoint address must be halfword-aligned (even)"));
        }
        if address > FPB_ADDRESS_LIMIT {
            return Err(Self::make_error("Breakpoint address exceeds FPB addressable range"));
        }

        let hilo = if (address & 0x2) != 0 {
            cortex_m::FPCR_REPLACE_BKPT_HIGH
        } else {
            cortex_m::FPCR_REPLACE_BKPT_LOW
        };

        Ok((address & 0x1fff_fffc) | hilo | 1)
    }

    pub fn decode_breakpoint_raw(raw: u32) -> Option<u32> {
        if (raw & 0x1) == 0 {
            return None;
        }
        let base = raw & 0x1fff_fffc;
        let is_high = (raw & cortex_m::FPCR_REPLACE_BKPT_HIGH) != 0;
        Some(if is_high { base | 0x2 } else { base })
    }

    fn make_error(message: impl Into<String>) -> Box<dyn std::error::Error> {
        Box::new(IoError::new(ErrorKind::Other, message.into()))
    }

    /// Write to memory-mapped register (equivalent to OpenOCD's mww command)
    pub fn write_word(
        &mut self,
        address: u32,
        value: u32
    ) -> Result<(), Box<dyn std::error::Error>> {
        let command = ProtocolHandler::new(SWDCommand::WriteWord {
            write_address: address,
            write_data: vec![
                ((value >> 24) & 0xff) as u8,
                ((value >> 16) & 0xff) as u8,
                ((value >> 8) & 0xff) as u8,
                (value & 0xff) as u8
            ],
        });
        debug!("Writing word 0x{:08X} to address 0x{:08X}", value, address);
        let port = self.get_port()?;
        port.write_all(&command.write_frame())?;
        port.flush()?;

        // Wait for response
        std::thread::sleep(Duration::from_millis(1));

        // Read response to clear buffer
        let mut buffer = [0; 256];
        match port.read(&mut buffer) {
            Ok(_) => debug!("Write word response received"),
            Err(e) => debug!("Write word timeout: {}", e),
        }

        Ok(())
    }

    pub fn write_bytes(
        &mut self,
        address: u32,
        data: &[u8]
    ) -> Result<(), Box<dyn std::error::Error>> {
        let command = ProtocolHandler::new(SWDCommand::WriteBytes {
            write_address: address,
            write_data: data.to_vec(),
        });
        debug!("Writing {} bytes to address 0x{:08X}", data.len(), address);
        let port = self.get_port()?;
        port.write_all(&command.write_frame())?;
        port.flush()?;

        // Wait for response
        std::thread::sleep(Duration::from_millis(1));

        // Read response to clear buffer
        let mut buffer = [0; 256];
        match port.read(&mut buffer) {
            Ok(_) => debug!("Write bytes response received"),
            Err(e) => debug!("Write bytes timeout: {}", e),
        }

        Ok(())
    }
    //read_bytes
    /// Read from memory-mapped register (equivalent to OpenOCD's mrb command)
    pub fn read_bytes(
        &mut self,
        address: u32,
        length: u32
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let command = ProtocolHandler::new(SWDCommand::ReadBytes {
            start_address: address,
            length,
        });
        debug!("Reading {} bytes from address 0x{:08X}", length, address);
        let port = self.get_port()?;
        port.write_all(&command.write_frame())?;
        port.flush()?;

        // Wait for response
        std::thread::sleep(Duration::from_millis(1));

        // Read response
        let mut buffer = vec![0; length as usize];
        match port.read_exact(&mut buffer) {
            Ok(_) => {
                debug!("Successfully read {} bytes from address 0x{:08X}", length, address);
                Ok(buffer)
            }
            Err(e) => {
                error!("Error reading bytes from address 0x{:08X}: {}", address, e);
                Err(e.into())
            }
        }
    }

    pub fn read_word(&mut self, address: u32) -> Result<u32, Box<dyn std::error::Error>> {
        let command = ProtocolHandler::new(SWDCommand::ReadWord {
            start_address: address,
        });
        debug!("Reading word from address 0x{:08X}", address);
        let port = self.get_port()?;
        port.write_all(&command.write_frame())?;
        port.flush()?;

        // Wait for response
        std::thread::sleep(Duration::from_millis(50));

        // Read the entire response frame
        // First, read available data to determine the full frame size
        let mut temp_buffer = [0; 256]; // Temporary buffer to read available data
        let bytes_read = match port.read(&mut temp_buffer) {
            Ok(n) => n,
            Err(e) => {
                error!("Error reading initial response from address 0x{:08X}: {}", address, e);
                return Err(e.into());
            }
        };

        if bytes_read == 0 {
            return Err("No data received from serial port".into());
        }

        // Copy the read data to a properly sized buffer
        let mut buffer = vec![0; bytes_read];
        buffer.copy_from_slice(&temp_buffer[..bytes_read]);

        debug!("Read {} bytes from address 0x{:08X}", bytes_read, address);
        debug!("Full response buffer: {:02X?}", buffer);

        // Use the protocol handler to parse the response
        match command.read_frame(&buffer) {
            Ok(data) => {
                if data.len() >= 4 {
                    // Convert the 4 bytes to u32 value (big-endian)
                    let value =
                        ((data[0] as u32) << 24) |
                        ((data[1] as u32) << 16) |
                        ((data[2] as u32) << 8) |
                        (data[3] as u32);
                    debug!("Successfully parsed word value: 0x{:08X}", value);
                    Ok(value)
                } else {
                    Err(
                        format!(
                            "Insufficient data received: expected 4 bytes, got {}",
                            data.len()
                        ).into()
                    )
                }
            }
            Err(e) => {
                error!("Error parsing response frame: {}", e);
                Err(e.into())
            }
        }
    }

    /// Read from memory-mapped register (equivalent to OpenOCD's mdw command)
    pub fn read_words(
        &mut self,
        address: u32,
        length: u32
    ) -> Result<u32, Box<dyn std::error::Error>> {
        let command = ProtocolHandler::new(SWDCommand::ReadWords {
            start_address: address,
            length,
        });
        debug!("Reading {} words from address 0x{:08X}", length, address);
        debug!("Command frame: {:02X?}", command.write_frame());
        let port = self.get_port()?;
        port.write_all(&command.write_frame())?;
        port.flush()?;
        // Wait for response
        std::thread::sleep(Duration::from_millis(50));
        // Read response
        let mut buffer = vec![0; (length * 4) as usize]; // 4 bytes per word
        match port.read_exact(&mut buffer) {
            Ok(_) => {
                debug!("Read {} words from address 0x{:08X}: {:02X?}", length, address, buffer);
                debug!("Buffer length: {}", buffer.len());
                debug!("Buffer content: {:02X?}", buffer);
                // Convert buffer to u32 value
                if buffer.len() < 4 {
                    return Err("Buffer too short to read a word".into());
                }
                let value = u32::from_le_bytes(buffer[..4].try_into().unwrap());
                Ok(value)
            }
            Err(e) => {
                error!("Error reading words from address 0x{:08X}: {}", address, e);
                Err(e.into())
            }
        }
    }

    /// Write PC register index to DCRSR and read PC value from DCRDR
    pub fn read_pc_register(&mut self) -> Result<u32, Box<dyn std::error::Error>> {
        // Step 1: Write register index (0x0F) to DCRSR at 0xE000EDF4
        const DCRSR_ADDR: u32 = cortex_m::DCB_DCRSR;
        const DCRDR_ADDR: u32 = cortex_m::DCB_DCRDR;
        const PC_REG_INDEX: u32 = registers::PC;

        debug!(
            "Writing PC register index (0x{:02X}) to DCRSR (0x{:08X})",
            PC_REG_INDEX,
            DCRSR_ADDR
        );
        self.write_word(DCRSR_ADDR, PC_REG_INDEX)?;

        // Small delay to ensure the register transfer completes
        std::thread::sleep(Duration::from_millis(10));

        // Step 2: Read the PC value from DCRDR at 0xE000EDF8
        let pc_value = self.read_word(DCRDR_ADDR)?;
        debug!("Read PC value: 0x{:08X} from DCRDR (0x{:08X})", pc_value, DCRDR_ADDR);
        Ok(pc_value)
    }

    /// Read any ARM Cortex-M register by index
    pub fn read_register(&mut self, reg_index: u32) -> Result<u32, Box<dyn std::error::Error>> {
        // Debug Registers
        const DCRSR_ADDR: u32 = cortex_m::DCB_DCRSR;
        const DCRDR_ADDR: u32 = cortex_m::DCB_DCRDR;

        debug!("Reading register index 0x{:02X}", reg_index);
        self.write_word(DCRSR_ADDR, reg_index)?;

        std::thread::sleep(Duration::from_millis(10));
        let value = self.read_word(DCRDR_ADDR)?;
        debug!("Read register index 0x{:02X} value: 0x{:08X}", reg_index, value);
        Ok(value)
    }

    fn read_u16(&mut self, address: u32) -> Result<u16, Box<dyn std::error::Error>> {
        let bytes = self.read_bytes(address, 2)?;
        if bytes.len() < 2 {
            return Err(Self::make_error("Failed to read 16-bit value"));
        }
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    pub fn write_register(
        &mut self,
        reg_index: u32,
        value: u32
    ) -> Result<(), Box<dyn std::error::Error>> {
        const DCRSR_ADDR: u32 = cortex_m::DCB_DCRSR;
        const DCRDR_ADDR: u32 = cortex_m::DCB_DCRDR;

        debug!("Writing register index 0x{:02X} with value 0x{:08X}", reg_index, value);
        self.write_word(DCRDR_ADDR, value)?;
        self.write_word(DCRSR_ADDR, reg_index | cortex_m::DCRSR_WNR)?;
        std::thread::sleep(Duration::from_millis(10));
        Ok(())
    }

    pub fn list_breakpoints(&mut self) -> Result<Vec<(u8, u32)>, Box<dyn std::error::Error>> {
        self.ensure_fpb_enabled()?;
        let mut slots = Vec::with_capacity(FPB_COMPARATORS.len());
        for (idx, comp_addr) in FPB_COMPARATORS.iter().enumerate() {
            let value = self.read_word(*comp_addr)?;
            slots.push((idx as u8, value));
        }
        Ok(slots)
    }

    pub fn set_breakpoint(
        &mut self,
        address: u32,
        slot: Option<u8>
    ) -> Result<(u8, u32), Box<dyn std::error::Error>> {
        self.ensure_fpb_enabled()?;
        let encoded = Self::encode_breakpoint_value(address)?;
        let mask = encoded & !0x1;

        if let Some(slot) = slot {
            let comp_addr = Self::comparator_address(slot)?;
            let current = self.read_word(comp_addr)?;
            if (current & 0x1) == 1 && (current & !0x1) != mask {
                return Err(
                    Self::make_error(
                        format!(
                            "Slot {} already in use (value=0x{:08X}). Use --clear first",
                            slot,
                            current
                        )
                    )
                );
            }
            self.write_word(comp_addr, encoded)?;
            return Ok((slot, encoded));
        }

        let mut free_slot: Option<(u8, u32)> = None;
        for (idx, comp_addr) in FPB_COMPARATORS.iter().enumerate() {
            let current = self.read_word(*comp_addr)?;
            if (current & 0x1) == 1 {
                if (current & !0x1) == mask {
                    return Ok((idx as u8, current));
                }
                continue;
            }
            if free_slot.is_none() {
                free_slot = Some((idx as u8, *comp_addr));
            }
        }

        let (slot_idx, comp_addr) = free_slot.ok_or_else(||
            Self::make_error("No free FPB comparator slots available")
        )?;
        self.write_word(comp_addr, encoded)?;
        Ok((slot_idx, encoded))
    }

    pub fn clear_breakpoint(
        &mut self,
        slot: Option<u8>,
        address: Option<u32>
    ) -> Result<(u8, Option<u32>), Box<dyn std::error::Error>> {
        self.ensure_fpb_enabled()?;

        let target_slot = if let Some(slot) = slot {
            slot
        } else if let Some(address) = address {
            let encoded = Self::encode_breakpoint_value(address)?;
            let mask = encoded & !0x1;
            let mut found: Option<u8> = None;
            for (idx, comp_addr) in FPB_COMPARATORS.iter().enumerate() {
                let current = self.read_word(*comp_addr)?;
                if (current & 0x1) == 1 && (current & !0x1) == mask {
                    found = Some(idx as u8);
                    break;
                }
            }
            found.ok_or_else(|| Self::make_error("No active breakpoint matching that address"))?
        } else {
            return Err(
                Self::make_error("Specify a slot (--slot) or address when clearing a breakpoint")
            );
        };

        let comp_addr = Self::comparator_address(target_slot)?;
        let raw_before = self.read_word(comp_addr)?;
        self.write_word(comp_addr, 0)?;
        Ok((target_slot, Self::decode_breakpoint_raw(raw_before)))
    }

    fn software_crc(data: &[u8], length: usize) -> [u8; 4] {
        const CRC32_POLYNOMIAL: u32 = 0xedb88320; // IEEE 802.3 CRC-32 polynomial
        let mut crc = 0xffffffff_u32;

        for i in 0..length {
            let byte = data[i] as u32;
            crc = crc ^ byte;
            for _ in 0..8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (CRC32_POLYNOMIAL & mask);
            }
        }

        // Return as little-endian byte array
        [
            (crc & 0xff) as u8, // Least significant byte
            ((crc >> 8) & 0xff) as u8,
            ((crc >> 16) & 0xff) as u8,
            ((crc >> 24) & 0xff) as u8, // Most significant byte
        ]
    }

    pub fn check_crc(frame: &[u8]) -> Result<bool, String> {
        let data_length = ((frame[3] as u16) << 8) | (frame[2] as u16);
        let data = &frame[4..4 + (data_length as usize)];
        let crc = Self::software_crc(data, data_length as usize);

        // check if crc and last 4 bytes of frame are same
        let check_crc_value =
            ((crc[0] as u32) << 24) |
            ((crc[1] as u32) << 16) |
            ((crc[2] as u32) << 8) |
            (crc[3] as u32);

        let frame_crc_value =
            ((frame[frame.len() - 4] as u32) << 24) |
            ((frame[frame.len() - 3] as u32) << 16) |
            ((frame[frame.len() - 2] as u32) << 8) |
            (frame[frame.len() - 1] as u32);

        if check_crc_value != frame_crc_value {
            debug!("CRC Check Failed");
            return Err("CRC Check Failed".to_string());
        }

        Ok(true)
    }

    /// Helper method to get a mutable reference to the port
    fn get_port(&mut self) -> Result<&mut Box<dyn SerialPort>, Box<dyn std::error::Error>> {
        self.port.as_mut().ok_or("Serial port is not connected".into())
    }
}
