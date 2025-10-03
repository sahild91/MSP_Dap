# Helper function to parse mdw output
proc parse_mdw {output} {
    if {[regexp {0x[0-9a-fA-F]+:\s*([0-9a-fA-F]{1,8})} $output match value]} {
        set value [string toupper $value]
        while {[string length $value] < 8} { set value "0${value}" }
        return "0x$value"
    } else { error "Invalid mdw output: $output" }
}

# 1. Halt the processor
halt

# 2. Perform a Factory Reset / Mass Erase to remove any locks (DCL)
puts "--- Performing Factory Reset (mspm0 mass_erase) to unlock device ---"
if {[catch {mspm0 mass_erase} result]} {
    puts "ERROR: Failed to perform mass erase. Check OpenOCD version and target configuration."
    puts "Details: $result"
    exit 1
}
puts "--- Device unlocked successfully ---"

# The device may reset after a mass erase, so halt it again to be safe.
halt

# NOTE: No need to unlock NVM_WEPROT_A or manually erase.
# The `mspm0 mass_erase` command handles all of that.

# 3. Load hex data from your file
source hex_data.tcl

# 4. Program the device
puts "Starting flash programming..."
set NVM_BASE 0x400C0000
set NVM_CTL       [expr {$NVM_BASE + 0x20}]
set NVM_STAT      [expr {$NVM_BASE + 0x24}]
set NVM_ADDR      [expr {$NVM_BASE + 0x28}]
set NVM_DATA      [expr {$NVM_BASE + 0x2C}]

foreach pair $hex_data {
    set addr [lindex $pair 0]
    set data [lindex $pair 1]
    
    mww $NVM_ADDR $addr
    mww $NVM_DATA $data
    
    # CMD=PROGRAM_WORD (0x1), PGMEN=1, START=1 => 0x23
    mww $NVM_CTL 0x00000023
    
    # Wait for programming to complete
    set timeout 1000
    set ready 0
    for {set i 0} {$i < $timeout} {incr i} {
        set status_raw [mdw $NVM_STAT]
        if {[expr {[parse_mdw $status_raw] & 0x1}] == 0} { set ready 1; break }
        after 1
    }
    if {!$ready} { puts "Programming timeout at address $addr"; exit 1 }
    
    # Quick verification
    set actual_raw [mdw $addr]
    set expected_data [string toupper [format "0x%08X" $data]]
    if {[parse_mdw $actual_raw] != $expected_data} {
        puts [format "Programming failed at %s: wrote %s, read %s" $addr $expected_data [parse_mdw $actual_raw]]
        exit 1
    }
}

puts "Flash programming completed successfully!"

# 5. Reset and run
puts "Resetting and running the program..."
reset
resume