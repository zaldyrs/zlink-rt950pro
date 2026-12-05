# RF architecture — reference and open questions

The pinned [board map](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/board.rs)
describes two BK4829 devices, VHF/UHF/HF route controls, a band relay and an
SI4732 receive path. Those descriptions do not establish usable simultaneous
receive, transmit, isolation or safe switching on the user's radio.

Profile A/B/C are independent UI concepts, not fixed assignments to chips.
The upstream safe-start approach deasserts RF path controls, disables PA drive
and amplifiers and deselects the radio devices; Z-Link does not yet implement
or electrically validate this. A software refusal of TX is not a physical PA
inhibit. Universal Receiver remains receive-only by design.

Before hardware operation establish actual signal routing, initialization and
safe startup, chip ownership, RX/TX conflicts, calibration, RF limits and
recovery. Spectrum samples in the current browser are generated data; I/Q
availability remains unverified. See [SDR feasibility](SDR_FEASIBILITY.md).

## RX Alpha software foundation

See [RX_ALPHA.md](RX_ALPHA.md) for the independent receive-only route planner,
protocol encodings and bounded single-path scan. No hardware receiver is active.
