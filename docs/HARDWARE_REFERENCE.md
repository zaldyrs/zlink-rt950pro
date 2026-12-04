# Hardware reference index

The baseline is Ferrite `v0.9.10`, commit
`b5fd2a7baa71a3cea2b58ac99e045617849b8c73`; see the
[M0 audit](M0_HARDWARE_REFERENCE_AUDIT.md) for evidence and limitations.
These are observations of upstream documentation and source, not an inventory
or measurement of this user's unit and not a Z-Link implementation.

- [Pin map](HARDWARE_PINMAP.md)
- [Memory map](MEMORY_MAP.md)
- [RF architecture](RF_ARCHITECTURE.md)
- [Licence audit](LICENSE_AUDIT.md)
- [SDR feasibility](SDR_FEASIBILITY.md)

The upstream [clock configuration](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/hal/clock.rs)
describes an 8 MHz crystal, a 120 MHz normal core/AHB clock, 60 MHz APB buses,
and 120 MHz timer clocks in that configuration; other power/bench settings
exist. Z-Link has not independently measured the oscillator or timings.
Initialization, interrupt priorities, DMA ownership, peripheral conflicts and
board revision still require a complete source review and target verification.
