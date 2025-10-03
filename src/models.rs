use serde::{ Deserialize, Serialize };
use tracing::info;

/// Special value for write_start_alignment and write_end_alignment field
pub const FLASH_WRITE_ALIGN_SECTOR: u32 = u32::MAX;
// MSPM0 Region memory map
pub mod mspm0_memory {
    pub const FLASH_BASE_NONMAIN: u32 = 0x41c00000;
    pub const FLASH_END_NONMAIN: u32 = 0x41c00400;
    pub const FLASH_BASE_MAIN: u32 = 0x0;
    pub const FLASH_BASE_DATA: u32 = 0x41d00000;
}

// MSPM0 FACTORYREGION registers
pub mod mspm0_factory {
    pub const FACTORYREGION: u32 = 0x41c40000;
    pub const TRACEID: u32 = FACTORYREGION + 0x000;
    pub const DID: u32 = FACTORYREGION + 0x004;
    pub const USERID: u32 = FACTORYREGION + 0x008;
    pub const SRAMFLASH: u32 = FACTORYREGION + 0x018;
}

// MSPM0 FCTL registers
pub mod mspm0_fctl {
    pub const FLASH_CONTROL_BASE: u32 = 0x400cd000;
    pub const REG_DESC: u32 = FLASH_CONTROL_BASE + 0x10fc;
    pub const REG_CMDEXEC: u32 = FLASH_CONTROL_BASE + 0x1100;
    pub const REG_CMDTYPE: u32 = FLASH_CONTROL_BASE + 0x1104;
    pub const REG_CMDADDR: u32 = FLASH_CONTROL_BASE + 0x1120;
    pub const REG_CMDBYTEN: u32 = FLASH_CONTROL_BASE + 0x1124;
    pub const REG_CMDDATA0: u32 = FLASH_CONTROL_BASE + 0x1130;
    pub const REG_CMDWEPROTA: u32 = FLASH_CONTROL_BASE + 0x11d0;
    pub const REG_CMDWEPROTB: u32 = FLASH_CONTROL_BASE + 0x11d4;
    pub const REG_CMDWEPROTNM: u32 = FLASH_CONTROL_BASE + 0x1210;
    pub const REG_STATCMD: u32 = FLASH_CONTROL_BASE + 0x13d0;

    // FCTL_STATCMD bits
    pub const STATCMD_CMDDONE_MASK: u32 = 0x00000001;
    pub const STATCMD_CMDDONE_STATDONE: u32 = 0x00000001;
    pub const STATCMD_CMDPASS_MASK: u32 = 0x00000002;
    pub const STATCMD_CMDPASS_STATPASS: u32 = 0x00000002;

    // FCTL_CMDEXEC bits
    pub const CMDEXEC_VAL_EXECUTE: u32 = 0x00000001;

    // FCTL_CMDTYPE bits
    pub const CMDTYPE_COMMAND_PROGRAM: u32 = 0x00000001;
    pub const CMDTYPE_COMMAND_ERASE: u32 = 0x00000002;
    pub const CMDTYPE_SIZE_ONEWORD: u32 = 0x00000000;
    pub const CMDTYPE_SIZE_SECTOR: u32 = 0x00000040;

    pub const FEATURE_VER_B: u32 = 0xa;
}

// SYSCTL registers
pub mod mspm0_sysctl {
    pub const SYSCTL_BASE: u32 = 0x400af000;
    pub const SECCFG_SECSTATUS: u32 = SYSCTL_BASE + 0x00003048;
}

// MSPM0 constants
pub mod mspm0_constants {
    pub const MAX_PROTREGS: u32 = 3;
    pub const FLASH_TIMEOUT_MS: u32 = 8000;
    pub const ERR_STRING_MAX: u32 = 255;
    pub const TI_MANUFACTURER_ID: u32 = 0x17;

    // Probe status defines
    pub const NO_ID_FOUND: u32 = 0;
    pub const DEV_ID_FOUND: u32 = 1;
    pub const DEV_PART_ID_FOUND: u32 = 2;
}

// ARM Cortex-M Register Indices
pub mod registers {
    pub const R0: u32 = 0x00;
    pub const R1: u32 = 0x01;
    pub const R2: u32 = 0x02;
    pub const R3: u32 = 0x03;
    pub const R4: u32 = 0x04;
    pub const R5: u32 = 0x05;
    pub const R6: u32 = 0x06;
    pub const R7: u32 = 0x07;
    pub const R8: u32 = 0x08;
    pub const R9: u32 = 0x09;
    pub const R10: u32 = 0x0a;
    pub const R11: u32 = 0x0b;
    pub const R12: u32 = 0x0c;
    pub const SP: u32 = 0x0d; // Stack Pointer (R13)
    pub const LR: u32 = 0x0e; // Link Register (R14)
    pub const PC: u32 = 0x0f; // Program Counter (R15)
    pub const XPSR: u32 = 0x10; // Program Status Register
}

// ARM Cortex-M Common constants
pub mod cortex_m {
    pub const COMMON_MAGIC: u32 = 0x1a451a45;
    pub const SYSTEM_CONTROL_BASE: u32 = 0x400fe000;

    // ITM registers
    pub const ITM_TER0: u32 = 0xe0000e00;
    pub const ITM_TPR: u32 = 0xe0000e40;
    pub const ITM_TCR: u32 = 0xe0000e80;
    pub const ITM_TCR_ITMENA_BIT: u32 = 1 << 0;
    pub const ITM_TCR_BUSY_BIT: u32 = 1 << 23;
    pub const ITM_LAR: u32 = 0xe0000fb0;
    pub const ITM_LAR_KEY: u32 = 0xc5acce55;

    // CPUID register
    pub const CPUID: u32 = 0xe000ed00;
    pub const ARM_CPUID_IMPLEMENTER_POS: u32 = 24;
    pub const ARM_CPUID_IMPLEMENTER_MASK: u32 = 0xff << ARM_CPUID_IMPLEMENTER_POS;
    pub const ARM_CPUID_PARTNO_POS: u32 = 4;
    pub const ARM_CPUID_PARTNO_MASK: u32 = 0xfff << ARM_CPUID_PARTNO_POS;

    // Implementer IDs
    pub const ARM_IMPLEMENTER_ARM: u32 = 0x41;
    pub const ARM_IMPLEMENTER_ARM_CHINA: u32 = 0x48;
    pub const ARM_IMPLEMENTER_INFINEON: u32 = 0x49;
    pub const ARM_IMPLEMENTER_REALTEK: u32 = 0x56;

    // Cortex-M flags
    pub const CORTEX_M_F_HAS_FPV4: u32 = 1 << 0;
    pub const CORTEX_M_F_HAS_FPV5: u32 = 1 << 1;
    pub const CORTEX_M_F_TAR_AUTOINCR_BLOCK_4K: u32 = 1 << 2;

    // Debug Control Block registers
    pub const DCB_DHCSR: u32 = 0xe000edf0;
    pub const DCB_DCRSR: u32 = 0xe000edf4;
    pub const DCB_DCRDR: u32 = 0xe000edf8;
    pub const DCB_DEMCR: u32 = 0xe000edfc;
    pub const DCB_DSCSR: u32 = 0xe000ee08;

    pub const DAUTHSTATUS: u32 = 0xe000efb8;
    pub const DAUTHSTATUS_SID_MASK: u32 = 0x00000030;

    pub const DCRSR_WNR: u32 = 1 << 16;

    // DWT registers
    pub const DWT_CTRL: u32 = 0xe0001000;
    pub const DWT_CYCCNT: u32 = 0xe0001004;
    pub const DWT_PCSR: u32 = 0xe000101c;
    pub const DWT_COMP0: u32 = 0xe0001020;
    pub const DWT_MASK0: u32 = 0xe0001024;
    pub const DWT_FUNCTION0: u32 = 0xe0001028;
    pub const DWT_DEVARCH: u32 = 0xe0001fbc;

    pub const DWT_DEVARCH_ARMV8M_V2_0: u32 = 0x101a02;
    pub const DWT_DEVARCH_ARMV8M_V2_1: u32 = 0x111a02;

    // Flash Patch registers
    pub const FP_CTRL: u32 = 0xe0002000;
    pub const FP_REMAP: u32 = 0xe0002004;
    pub const FP_COMP0: u32 = 0xe0002008;
    pub const FP_COMP1: u32 = 0xe000200c;
    pub const FP_COMP2: u32 = 0xe0002010;
    pub const FP_COMP3: u32 = 0xe0002014;
    pub const FP_COMP4: u32 = 0xe0002018;
    pub const FP_COMP5: u32 = 0xe000201c;
    pub const FP_COMP6: u32 = 0xe0002020;
    pub const FP_COMP7: u32 = 0xe0002024;

    // FPU registers
    pub const FPU_CPACR: u32 = 0xe000ed88;
    pub const FPU_FPCCR: u32 = 0xe000ef34;
    pub const FPU_FPCAR: u32 = 0xe000ef38;
    pub const FPU_FPDSCR: u32 = 0xe000ef3c;

    // TPIU registers
    pub const TPIU_SSPSR: u32 = 0xe0040000;
    pub const TPIU_CSPSR: u32 = 0xe0040004;
    pub const TPIU_ACPR: u32 = 0xe0040010;
    pub const TPIU_SPPR: u32 = 0xe00400f0;
    pub const TPIU_FFSR: u32 = 0xe0040300;
    pub const TPIU_FFCR: u32 = 0xe0040304;
    pub const TPIU_FSCR: u32 = 0xe0040308;

    pub const TPIU_ACPR_MAX_SWOSCALER: u32 = 0x1fff;

    // DCB_DHCSR bits
    pub const DBGKEY: u32 = 0xa05f << 16;
    pub const C_DEBUGEN: u32 = 1 << 0;
    pub const C_HALT: u32 = 1 << 1;
    pub const C_STEP: u32 = 1 << 2;
    pub const C_MASKINTS: u32 = 1 << 3;
    pub const S_REGRDY: u32 = 1 << 16;
    pub const S_HALT: u32 = 1 << 17;
    pub const S_SLEEP: u32 = 1 << 18;
    pub const S_LOCKUP: u32 = 1 << 19;
    pub const S_RETIRE_ST: u32 = 1 << 24;
    pub const S_RESET_ST: u32 = 1 << 25;

    // DCB_DEMCR bits
    pub const TRCENA: u32 = 1 << 24;
    pub const VC_HARDERR: u32 = 1 << 10;
    pub const VC_INTERR: u32 = 1 << 9;
    pub const VC_BUSERR: u32 = 1 << 8;
    pub const VC_STATERR: u32 = 1 << 7;
    pub const VC_CHKERR: u32 = 1 << 6;
    pub const VC_NOCPERR: u32 = 1 << 5;
    pub const VC_MMERR: u32 = 1 << 4;
    pub const VC_CORERESET: u32 = 1 << 0;

    // DCB_DSCSR bits
    pub const DSCSR_CDSKEY: u32 = 1 << 17;
    pub const DSCSR_CDS: u32 = 1 << 16;

    // NVIC registers
    pub const NVIC_ICTR: u32 = 0xe000e004;
    pub const NVIC_ISE0: u32 = 0xe000e100;
    pub const NVIC_ICSR: u32 = 0xe000ed04;
    pub const NVIC_AIRCR: u32 = 0xe000ed0c;
    pub const NVIC_SHCSR: u32 = 0xe000ed24;
    pub const NVIC_CFSR: u32 = 0xe000ed28;
    pub const NVIC_MMFSRB: u32 = 0xe000ed28;
    pub const NVIC_BFSRB: u32 = 0xe000ed29;
    pub const NVIC_USFSRH: u32 = 0xe000ed2a;
    pub const NVIC_HFSR: u32 = 0xe000ed2c;
    pub const NVIC_DFSR: u32 = 0xe000ed30;
    pub const NVIC_MMFAR: u32 = 0xe000ed34;
    pub const NVIC_BFAR: u32 = 0xe000ed38;
    pub const NVIC_SFSR: u32 = 0xe000ede4;
    pub const NVIC_SFAR: u32 = 0xe000ede8;

    // NVIC_AIRCR bits
    pub const AIRCR_VECTKEY: u32 = 0x5fa << 16;
    pub const AIRCR_SYSRESETREQ: u32 = 1 << 2;
    pub const AIRCR_VECTCLRACTIVE: u32 = 1 << 1;
    pub const AIRCR_VECTRESET: u32 = 1 << 0;

    // NVIC_SHCSR bits
    pub const SHCSR_BUSFAULTENA: u32 = 1 << 17;

    // NVIC_DFSR bits
    pub const DFSR_HALTED: u32 = 1;
    pub const DFSR_BKPT: u32 = 2;
    pub const DFSR_DWTTRAP: u32 = 4;
    pub const DFSR_VCATCH: u32 = 8;
    pub const DFSR_EXTERNAL: u32 = 16;

    // Flash Patch Control Register bits
    pub const FPCR_CODE: u32 = 0;
    pub const FPCR_LITERAL: u32 = 1;
    pub const FPCR_REPLACE_REMAP: u32 = 0 << 30;
    pub const FPCR_REPLACE_BKPT_LOW: u32 = 1 << 30;
    pub const FPCR_REPLACE_BKPT_HIGH: u32 = 2 << 30;
    pub const FPCR_REPLACE_BKPT_BOTH: u32 = 3 << 30;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum CortexMImplPart {
    Invalid = 0,
    StarMc1 = 0x48000000 | (0x132 << 4),
    CortexM0 = 0x41000000 | (0xc20 << 4),
    CortexM1 = 0x41000000 | (0xc21 << 4),
    CortexM3 = 0x41000000 | (0xc23 << 4),
    CortexM4 = 0x41000000 | (0xc24 << 4),
    CortexM7 = 0x41000000 | (0xc27 << 4),
    CortexM0Plus = 0x41000000 | (0xc60 << 4),
    CortexM23 = 0x41000000 | (0xd20 << 4),
    CortexM33 = 0x41000000 | (0xd21 << 4),
    CortexM35P = 0x41000000 | (0xd31 << 4),
    CortexM52 = 0x48000000 | (0xd24 << 4),
    CortexM55 = 0x41000000 | (0xd22 << 4),
    CortexM85 = 0x41000000 | (0xd23 << 4),
    InfineonSlx2 = 0x49000000 | (0xdb0 << 4),
    RealtekM200 = 0x56000000 | (0xd20 << 4),
    RealtekM300 = 0x56000000 | (0xd22 << 4),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmArch {
    ArmV6M,
    ArmV7M,
    ArmV7EM,
    ArmV8M,
}

#[derive(Debug, Clone)]
pub struct CortexMPartInfo {
    pub impl_part: CortexMImplPart,
    pub name: &'static str,
    pub arch: ArmArch,
    pub flags: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResponse {
    pub success: bool,
    pub message: String,
    pub command: String,
    pub args: Vec<String>,
}
