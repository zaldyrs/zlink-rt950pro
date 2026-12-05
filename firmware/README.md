# Firmware

Reserved for original Z-Link firmware after hardware and recovery gates. The
independent host-tested state foundation is in `../core`; it cannot be flashed
and has no hardware initialization. No upstream Ferrite source is included.
The core has been checked against a [candidate Cortex-M4F target](../docs/TARGET_BUILD.md),
but there is still no application, linker configuration or flashable image.
