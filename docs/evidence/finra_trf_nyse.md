<!-- SPDX-License-Identifier: MIT-0 -->

# `finra_trf_nyse` — evidence

- **Kind:** `Exchange`
- **Owner module:** [`trfs.rs`](../../src/calendar/schedules/equities/us/trfs.rs)
- **Source sets:** [`US-FINRA-TRF`](../schedules/sources.md#us-finra-trf)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-09-12 UTC)

Reporting facility; the 2026-03-30 04:00–20:00 revision is sourced.

## Revision rows

- 2026-03-30 — T1 — FINRA Notice 25-15 — system hours move from 08:00–20:00 to 04:00–20:00 ET.

## Dated selectors

- 2026-12-06 — T1 — NYSE-TU-2026-12-19-P1 — notice 110000962218, 21:00 ET reporting open.

## Overnight hours (#448, verified 2026-12-27 UTC)

The FINRA/NYSE production notice says “NYSE TRF Extended Hours Trading
will go live on Sunday, December 6, 2026, at 9:00 PM ET.” The notice
specifies a 20:00–21:00 ET pause Monday through Thursday. The first
reporting instant is December 7 at 02:00 UTC. Regular hours are unchanged.
The NYSE notice confirms CTA and UTP plan approval, resolving the SIP
condition. The extra reporting hours carry no order-entry phase.

### Documents

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `NYSE-TU-2026-12-19-P1` | 2026-12-06 onward | <https://www.nyse.com/trader-update/history> | retrieved 2026-12-19 UTC (`reviews/2026-12-19-sweep/us_equities/nyse_trader_updates_p1_2026-12-19.json`) | T1 | `95b4e33e31665c23ed2da313ae88a6a9da798f887f67fade19656633ac9dd4ee` |

## Sources

The overnight review is dated separately above. Per-source retrieval dates were not recorded before the 2026-09-12
migration; where a later targeted review, capture or document date is recorded
beside a source below, that date governs for that source, and dates are added
as each source is re-verified.

- <https://www.finra.org/filing-reporting/trade-reporting-facility-trf> — the FINRA TRF hub.
- <https://www.finra.org/rules-guidance/rulebooks/finra-rules/6380a> — Rule 6380A, which requires the outside-RTH modifier.
- <https://www.finra.org/rules-guidance/rulebooks/finra-rules/6380b> — Rule 6380B, the same requirement for the other facility.
- <https://www.finra.org/rules-guidance/notices/25-15> — Regulatory Notice 25-15, which identifies all three active TRFs, states that system hours changed from 08:00–20:00 to 04:00–20:00 ET on 2026-03-30, and classifies 09:30–16:00 as Regular Trading Hours.
- <https://www.finra.org/sites/default/files/2026-07/SR-FINRA-2026-015.pdf> — SR-FINRA-2026-015, the Sunday-through-Friday expansion whose implementation follows the SIP rollout.

## Gaps and residual risks

- **Horizon (carried interval).** The 08:00–20:00 grid below 2026-03-30 is
  carried, not separately sourced: Regulatory Notice 25-15 states the outgoing
  value when it dates the change, and no earlier FINRA artifact in the reviewed
  set states the facility's system hours at a day level. The notice's own issue
  date is not recorded here, so the horizon is keyed to the effective day it
  states, 2026-03-30. Closing condition: a FINRA notice or rule filing that
  states the 08:00 system-hours open on a floor-era day.
- **Classification note.** A TRF is a reporting facility, not a matching engine
  and not an order book: it never accepts orders, so `order_entry` is empty
  because the concept does not apply. Every modelled window is one in which an
  executed trade is reported and disseminated, so a print occurs inside it and
  all of them stay in `extended`.

> Shared module. The narrative for
> [`trfs.rs`](../../src/calendar/schedules/equities/us/trfs.rs)
> lives in [`finra_trf_carteret`](finra_trf_carteret.md#module-narrative-moved-from-srccalendarschedulesequitiesustrfsrs-on-2026-09-12-utc).
> Sibling identities: [`finra_trf_chicago`](finra_trf_chicago.md).
