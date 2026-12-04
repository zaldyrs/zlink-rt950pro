# Test history

| Date | Scope | Result | Evidence |
| --- | --- | --- | --- |
| 2026-12-04 | M0 source pin | Pass | Annotated tag `v0.9.10` resolves to `b5fd2a7baa71a3cea2b58ac99e045617849b8c73`. |
| 2026-12-04 | M0 licence check | Pass | `LICENSE.md` at that tag declares PolyForm Noncommercial 1.0.0 and a required copyright notice. |
| 2026-12-04 | Web Manager logic | Pass | `npm run test:web`: 5 passed, 0 failed. |
| 2026-12-04 | Browser UI | Incomplete | Local HTTP preview could not be reached from the isolated browser surface (`ERR_CONNECTION_TIMED_OUT`); Pages browser check remains pending deployment. |
| 2026-12-04 | Hardware/USB/flashing | Not run by design | No hardware interaction is in scope for M0. |

## Test policy

Passing simulator tests is not evidence of radio safety, receiver performance,
transmit behaviour, APRS RF operation, satellite operation or flashing safety.
