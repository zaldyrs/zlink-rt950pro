# Core

Original, dependency-free `no_std` Rust state model for three independent UI
profiles. It models frequencies in hertz, mode selection and an unconditional
transmit inhibit. No board, device transport, flash storage or RF driver exists.

Run `cargo test --workspace --locked --offline` from the repository root.
Passing host tests does not prove the transmitter is electrically disabled.
