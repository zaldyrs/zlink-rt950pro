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
6. **GitHub Pages is blocked by the current private-repository plan.** On
   2026-12-04 the GitHub Pages API returned HTTP 422: “Your current plan does
   not support GitHub Pages for this repository.” No deployment URL exists.
   Resolve this by changing the repository visibility only if approved, or by
   using a GitHub plan that supports private-repository Pages. Then set the
   repository Actions variable `ZLINK_PAGES_ENABLED=true` to let the workflow
   deploy.
7. **No project distribution licence yet.** The repository should remain private
   until the owner chooses terms for original Z-Link work and handles any future
   upstream-derived materials correctly.
