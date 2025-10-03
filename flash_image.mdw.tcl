# Helper function to parse mdw output (robust for 32-bit words)
proc parse_mdw {output} {
    if {[regexp {0x[0-9a-fA-F]+:\s*([0-9a-fA-F]{1,8})} $output match value]} {
        set value [string toupper $value]
        while {[string length $value] < 8} {
            set value "0${value}"
        }
        return "0x$value"
    } else {
        error "Invalid mdw output: $output"
    }
}

halt

# Check debug connectivity
set feature_raw [mdw 0x400CD300]
set feature [parse_mdw $feature_raw]
puts "FCTL_FEATUREVERSION: $feature"
set sysctl_raw [mdw 0x400AF018]
set sysctl [parse_mdw $sysctl_raw]
puts "SYSCTL STATUS: $sysctl"
set bsl_raw [mdw 0x400AE018]
set bsl [parse_mdw $bsl_raw]
puts "BSLSTAT: $bsl"

# Handle BSL lock if present
if {[expr {$bsl & 0x1}]} {
    puts "BSL lock detected, attempting factory reset"
    mww 0x400AE000 0xFFFFFFFF
    mww 0x400AE004 0x00000002
    mww 0x400AE008 0x00000001
    reset
    halt
    # Re-check BSL status after reset
    set bsl_raw [mdw 0x400AE018]
    set bsl [parse_mdw $bsl_raw]
    puts "BSLSTAT after reset: $bsl"
}

# Initialize Flash Controller
puts "Initializing Flash Controller..."
# Unlock flash controller
mww 0x400CD000 0x5A5A5A5A  ; # FCTL_PASSWORD
mww 0x400CD004 0x00000001  ; # FCTL_KEY

# Wait for flash controller to be ready
set timeout 1000
set ready 0
for {set i 0} {$i < $timeout} {incr i} {
    set status_raw [mdw 0x400CD010]  ; # FCTL_STATUS
    set status [parse_mdw $status_raw]
    if {[expr {$status & 0x1}] == 0} {  ; # Check if BUSY bit is clear
        set ready 1
        break
    }
    after 1
}

if {!$ready} {
    puts "Flash controller timeout!"
    exit 1
}

puts "Flash controller ready"

# Mass erase the flash first
puts "Performing mass erase..."
mww 0x400CD008 0x5A5A5A5A  ; # FCTL_PASSWORD for erase
mww 0x400CD00C 0x00000002  ; # FCTL_ERASE_CMD - mass erase

# Wait for erase to complete
set timeout 5000
set ready 0
for {set i 0} {$i < $timeout} {incr i} {
    set status_raw [mdw 0x400CD010]  ; # FCTL_STATUS
    set status [parse_mdw $status_raw]
    if {[expr {$status & 0x1}] == 0} {  ; # Check if BUSY bit is clear
        set ready 1
        break
    }
    after 1
}

if {!$ready} {
    puts "Mass erase timeout!"
    exit 1
}

puts "Mass erase completed successfully"

# Load hex data (from main.hex)
source hex_data.tcl

puts "Starting flash programming..."
set total_words [llength $hex_data]
set current_word 0

foreach pair $hex_data {
    set addr [lindex $pair 0]
    set data [lindex $pair 1]
    
    # Program the word using flash controller programming sequence
    mww 0x400CD008 0x5A5A5A5A  ; # FCTL_PASSWORD for program
    mww 0x400CD014 $addr        ; # FCTL_ADDR - set target address
    mww 0x400CD018 $data        ; # FCTL_DATA - set data to program
    mww 0x400CD00C 0x00000001   ; # FCTL_PROG_CMD - start programming
    
    # Wait for programming to complete
    set timeout 1000
    set ready 0
    for {set i 0} {$i < $timeout} {incr i} {
        set status_raw [mdw 0x400CD010]  ; # FCTL_STATUS
        set status [parse_mdw $status_raw]
        if {[expr {$status & 0x1}] == 0} {  ; # Check if BUSY bit is clear
            set ready 1
            break
        }
        after 1
    }
    
    if {!$ready} {
        puts "Programming timeout at address $addr"
        exit 1
    }
    
    # Verify immediately
    set actual_raw [mdw $addr]
    if {[catch {set actual [parse_mdw $actual_raw]} err]} {
        puts "Failed to verify flash at $addr: $err"
        exit 1
    }
    
    if {$actual != $data} {
        puts [format "Programming failed at 0x%08x: wrote 0x%08x, read 0x%08x" $addr $data $actual]
        exit 1
    }
    
    # Progress indicator
    incr current_word
    if {($current_word % 10) == 0} {
        set percent [expr {($current_word * 100) / $total_words}]
        puts "Progress: $percent% ($current_word/$total_words words programmed)"
    }
}

puts "Flash programming completed successfully!"

# Lock flash controller
mww 0x400CD004 0x00000000  ; # Lock FCTL

# Final verification
puts "Performing final verification..."
set mismatches 0
foreach pair $hex_data {
    set addr [lindex $pair 0]
    set expected [lindex $pair 1]
    set actual_raw [mdw $addr]
    if {[catch {set actual [parse_mdw $actual_raw]} err]} {
        puts "Failed to read flash at $addr: $err"
        incr mismatches
        continue
    }
    if {$actual != $expected} {
        puts [format "Mismatch at 0x%08x: expected 0x%08x, got 0x%08x" $addr $expected $actual]
        incr mismatches
    }
}

if {$mismatches == 0} {
    puts "Verification successful: flash matches main.hex"
} else {
    puts "Verification failed: $mismatches mismatches found"
    exit 1
}

# Reset and run the program
puts "Resetting and running the program..."
reset
resume