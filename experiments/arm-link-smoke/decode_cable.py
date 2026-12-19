"""Parse one saved Alpha cable frame, never open a serial port."""
import json
import struct
import sys
import zlib
from pathlib import Path


def decode(data):
    if len(data) != 32 or data[:4] != b"ZL\x01\x01":
        raise ValueError("expected exactly one version 1 stage 1 frame")
    cfg, divisor, option, divider, reload, status, crc = struct.unpack_from("<7I", data, 4)
    if zlib.crc32(data[:28]) != crc:
        raise ValueError("bad frame CRC")
    if not 16 <= divisor <= 65535 or option & ~5 or divider > 7 or reload > 4095 or status > 3:
        raise ValueError("invalid register field")
    return dict(stage="early_gpio_ack", crm_cfg=hex(cfg), uart_divisor=divisor,
                watchdog_option_bits=option, watchdog_divider_code=divider,
                watchdog_reload=reload, watchdog_update_bits=status,
                remaining_us=None, final_stop_verified=False,
                physical_startup_verified=False, flash_authorized=False)


if __name__ == "__main__":
    with Path(sys.argv[1]).open("rb") as stream:
        print(json.dumps(decode(stream.read(33)), sort_keys=True))
