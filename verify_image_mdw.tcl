# Helper function to parse mdw output
proc parse_mdw {output} {
    if {[regexp {0x[0-9a-fA-F]+:\s*([0-9a-fA-F]+)} $output match value]} {
        return "0x$value"
    } else {
        error "Invalid mdw output: $output"
    }
}

halt
# Check debug connectivity (log but don't fail)
set feature_raw [mdw 0x400CD300]
set feature [parse_mdw $feature_raw]
puts "FCTL_FEATUREVERSION: $feature"
set sysctl_raw [mdw 0x400AF018]
set sysctl [parse_mdw $sysctl_raw]
puts "SYSCTL STATUS: $sysctl"
set bsl_raw [mdw 0x400AE018]
set bsl [parse_mdw $bsl_raw]
puts "BSLSTAT: $bsl"
if {$bsl & 0x1} {
    puts "BSL lock detected, attempting factory reset"
    mww 0x400AE000 0x5A5A5A5A
    mww 0x400AE004 0x00000002
    mww 0x400AE008 0x00000001
    reset
    halt
}

# Load hex data (from main.hex)
source hex_data.tcl

# Verify flash contents
set mismatches 0
foreach pair $hex_data {
    set addr [lindex $pair 0]
    set expected [lindex $pair 1]
    set actual_raw [mdw $addr]
    if {[catch {set actual [parse_mdw $actual_raw]} err]} {
        puts "Failed to read flash at 0x$addr: $err"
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
}
resume