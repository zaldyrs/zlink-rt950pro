# Core

Original, dependency-free `no_std` Rust state model for three independent UI
profiles. It models frequencies in hertz, mode selection and an unconditional
transmit inhibit. A host-only startup sequence model rejects out-of-order
actions and requests a further inhibit attempt after failure; it does not
operate hardware. A generic executor drives that model against a simulated
backend, stopping and reporting the original and inhibit-retry errors after a
failure. See [startup safety](../docs/STARTUP_SAFETY.md). No board,
device transport, flash storage or RF driver exists.

Run `cargo test --workspace --locked --offline` from the repository root.
Passing host tests does not prove the transmitter is electrically disabled.
The library also has a [candidate ARM target check](../docs/TARGET_BUILD.md);
it is not an embedded firmware image or a board integration test.
