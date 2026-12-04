# Reference pin map — preliminary

Source: upstream [board.rs at the pinned commit](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/board.rs)
and the [M0 audit](M0_HARDWARE_REFERENCE_AUDIT.md). These describe upstream
roles, not proven wiring for this unit. Do not drive pins using this table.

| Reference function | Reported MCU pins | Qualification |
| --- | --- | --- |
| BK4829 bus | PE10 clock, PE11 data, PE8/PE15 selects | Shared bus; chip allocation is not a user-profile mapping. |
| RF paths | PB0/PB1 VHF RX/TX; PE12/PE7 UHF RX/TX; PE13/PE14 HF RX/TX; PA5 PA drive; PC4 relay | Electrical safety and routing not independently checked. |
| SI4732 | PB6/PB7 serial bus, PA6 reset, PA7/PC5 input selection | Antenna-path semantics need bench confirmation. |
| LCD | PD0–PD3 control, PD8–PD15 data | ST7789V, 8080 8-bit per reference. |
| SPI flash | PB12 select, PB13 clock, PB14 MISO, PB15 MOSI | Contents and protected ranges require independent verification. |
| GPS / Bluetooth | PB10/PB11 GPS UART, PA8 GPS power; PA9/PA10 Bluetooth UART, PB9 Bluetooth power | Bluetooth power role is marked likely upstream. |
| Input controls | PC0–PC3 matrix drive, PD7–PD4 sense; PE5/PA12 direct keys; PB4/PB5 encoder; PE3/PE2/PE6 PTT-related | Exact A/B/C user control mapping is not established. |
| Audio | PA2 ADC input, PA4 DAC output, PC12 mic route; PB8/PE4 amplifiers | Audio routing and amp roles require bench validation. |

Unknowns include target-specific revisions, physical key mapping, battery
measurement calibration, electrical reset states and all signal-path behavior.
