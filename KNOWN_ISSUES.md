# Known issues and boundaries

1. **No radio transport.** The manager does not use WebUSB, WebSerial,
   Bluetooth, a COM port or a programming cable.
2. **Firmware update is intentionally unavailable.** The disabled control is a
   safety boundary, not an unfinished button.
3. **Data is simulated.** Seek stations, APRS stations and satellite data are
   deterministic sample data; they are not live RF, GPS, TLE or APRS-IS data.
4. **Local-only data.** Browser data lives in local storage; clearing site data
   clears it unless exported first.
5. **No hardware proof.** The upstream hardware map and any profile semantics
   require separate physical validation.
6. **Pages is public.** After the owner chose public repository visibility,
   GitHub Pages deployed at https://zaldyrs.github.io/zlink-rt950pro/.
7. **No project distribution licence yet.** The owner has not chosen terms for
   original Z-Link work. Future upstream-derived materials require proper
   licensing and attribution review.
8. **Simulator backup only.** JSON import/export does not back up a radio;
   some settings validation and schema migrations remain incomplete.
9. **Software TX inhibit is not electrical proof.** The core has no hardware
   abstraction or physical outputs and cannot ensure a real PA is disabled.
10. **Spectrum is synthetic.** It is not RSSI, FFT, I/Q, calibrated dBm or a
    hardware receiver. Scan interval, band presets and relative signal levels
    are illustrative. The browser-only audio FFT and filter use generated tones;
    audio capture, embedded DSP, decoders, streaming, live signal capture and
    real chip ownership are not implemented.
11. **Approved UI is incomplete.** The saved composite is a visual reference;
    home and communication are partial previews, most of the 18 reference
    screens do not exist as functional native screens, and none is accepted.
12. **Navigation calculators are manual.** Distance uses a spherical Earth;
    Doppler is a first-order approximation from user-entered radial speed, not
    SGP4 or a validated transceiver tuning solution. No hardware is controlled.
13. **Radar heading and points are synthetic.** Heading-up rotates the sample
    data by a fixed illustrative heading; no GPS or compass is connected.
