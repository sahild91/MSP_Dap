# parse_hex.py
import sys
from collections import OrderedDict

"""Intel HEX to TCL word list converter supporting extended linear address records.
Generates: set hex_data { {0xADDR 0xWORD} ... }
Assumptions:
 - Little-endian bytes aggregated into 32-bit word (pad with 0xFF for partial).
 - Word address increments by 4.
"""

def parse_hex_to_tcl(hex_file: str, output_file: str):
    current_ext = 0  # upper 16 bits from type 04 records
    words = OrderedDict()  # addr -> value
    with open(hex_file, 'r') as f:
        for raw in f:
            line = raw.strip()
            if not line or not line.startswith(':'):
                continue
            count = int(line[1:3], 16)
            addr16 = int(line[3:7], 16)
            rectype = int(line[7:9], 16)
            data_field = line[9:9+count*2]
            if rectype == 0x04:  # Extended Linear Address
                current_ext = int(data_field, 16) << 16
            elif rectype == 0x00:  # Data
                base_addr = current_ext + addr16
                # accumulate bytes; pack little-endian into 32-bit words
                bytes_list = [int(data_field[i:i+2], 16) for i in range(0, len(data_field), 2)]
                # pad to multiple of 4 with 0xFF (erased state)
                while len(bytes_list) % 4 != 0:
                    bytes_list.append(0xFF)
                for i in range(0, len(bytes_list), 4):
                    b0, b1, b2, b3 = bytes_list[i:i+4]
                    word = b0 | (b1 << 8) | (b2 << 16) | (b3 << 24)
                    word_addr = base_addr + i
                    words[word_addr] = word
            elif rectype in (0x01, 0x05):
                # EOF or start linear address – ignore
                pass
            else:
                # Other record types (02/03) not needed for typical flash image; skip
                pass
    with open(output_file, 'w') as f:
        f.write('set hex_data {\n')
        for addr, value in sorted(words.items()):
            f.write(f'    {{0x{addr:08X} 0x{value:08X}}}\n')
        f.write('}\n')
    if words:
        min_addr = min(words.keys())
        max_addr = max(words.keys())
        print(f"Address range: 0x{min_addr:08X} to 0x{max_addr:08X}")
        print(f"First few addresses: {list(words.keys())[:5]}")

if __name__ == '__main__':
    hex_in = sys.argv[1] if len(sys.argv) > 1 else 'main.hex'
    out = sys.argv[2] if len(sys.argv) > 2 else 'hex_data.tcl'
    parse_hex_to_tcl(hex_in, out)
    print(f'Generated {out} from {hex_in}')
    