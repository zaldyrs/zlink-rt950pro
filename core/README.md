# Core

Original, dependency-free `no_std` Rust state model for three independent UI
profiles. It models frequencies in hertz, mode selection and an unconditional
transmit inhibit. A host-only startup sequence model rejects out-of-order
actions and requests a further inhibit attempt after failure; it does not
operate hardware. A generic executor drives that model against a simulated
backend, stopping and reporting the original and inhibit-retry errors after a
failure. See [startup safety](../docs/STARTUP_SAFETY.md). No board,
device transport, flash storage or RF driver exists.

The `surface` module draws RGB565 pixels and clipped rectangles into a
caller-provided buffer. It can operate on tiles and does not allocate a full
screen or implement a display driver. See [display foundation](../docs/UI_DESIGN_SPEC.md#independent-display-foundation).
The `communication_ui` prototype renders caller-supplied A/B/C profiles into
full-width RGB565 tiles. Its host-only example generates a synthetic BMP; it
does not talk to a radio or demonstrate an accepted device screen.
Its compact antialiased glyphs use JetBrains Mono Bold under the license and
attribution in `../third_party/jetbrains-mono/`.

The `storage_guard` module checks caller-supplied allowed and protected ranges
without accessing storage. It is not integrated into a driver and cannot
enforce protection on hardware.

Run `cargo test --workspace --locked --offline` from the repository root.
Passing host tests does not prove the transmitter is electrically disabled.
The library also has a [candidate ARM target check](../docs/TARGET_BUILD.md);
it is not an embedded firmware image or a board integration test.
