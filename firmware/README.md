# Firmware

Reserved for original Z-Link firmware after hardware and recovery gates. The
independent host-tested state foundation is in `../core`; it cannot be flashed
and has no hardware initialization. No upstream Ferrite source is included.
The core has been checked against a [candidate Cortex-M4F target](../docs/TARGET_BUILD.md),
but there is still no radio application, radio linker configuration or
flashable image. An isolated [synthetic link test](../experiments/arm-link-smoke/README.md)
is intentionally unsuitable for hardware.
