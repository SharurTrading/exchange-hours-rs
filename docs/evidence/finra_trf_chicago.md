<!-- SPDX-License-Identifier: MIT-0 -->

# `finra_trf_chicago` — evidence

- **Kind:** `Exchange`
- **Owner module:** [`trfs.rs`](../../src/calendar/schedules/equities/us/trfs.rs)
- **Source sets:** [`US-FINRA-TRF`](../schedules/sources.md#us-finra-trf)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-09-12 UTC)

Closed before the sourced 2018-09-10 facility launch (test securities only through 2018-09-21); the 2026-03-30 revision is sourced.

## Revision rows

- 2018-09-10 — T1 — FINRA/Nasdaq TRF Chicago technical notice — the facility commences operation on 08:00–20:00 ET.
- 2026-03-30 — T1 — FINRA Notice 25-15 — system hours move from 08:00–20:00 to 04:00–20:00 ET.

## Dated selectors

- 2026-12-06 — T1 — ETA2026-39 — 21:00 ET reporting open.

## Overnight hours (#448, verified 2026-12-27 UTC)

Nasdaq's system-hours alert covers FINRA/Nasdaq TRF participants.
It specifies “effective December 6, 2026” and “9:00 p.m. Eastern Time (ET)
Sunday to 8:00 p.m. ET Friday”. FINRA Notice 25-15 identifies both
Carteret and Chicago as the FINRA/Nasdaq facilities. The notice
specifies a 20:00–21:00 ET pause Monday through Thursday. The first
reporting instant is December 7 at 02:00 UTC. Regular hours are unchanged.
The NYSE notice confirms CTA and UTP plan approval, resolving the SIP
condition. The extra reporting hours carry no order-entry phase.

### Documents

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `ETA2026-39` | 2026-12-06 onward | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2026-39> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/us_equities/ETA2026-39.html`) | T1 | `ab137079fda1a43e93e88563a2de7b4507d937396c4d78164e5871715009e427` |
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
- <https://www.finra.org/filing-reporting/trf/technical-notices/reminder-finranasdaq-trf-chicago> — FINRA's Chicago launch notice, which dates commencement to 2018-09-10 and records that test securities only were accepted through 2018-09-21.

## Gaps and residual risks

- **None below the launch.** The profile is `CLOSED` before the sourced
  2018-09-10 facility launch, so nothing is carried and the horizon is `—`. All
  NMS stocks became reportable on 2018-09-24; the test-security interval is
  inside the launched facility's own window and is not modelled separately.
- **Classification note.** A TRF is a reporting facility, not a matching engine
  and not an order book: it never accepts orders, so `order_entry` is empty
  because the concept does not apply. Every modelled window is one in which an
  executed trade is reported and disseminated.

> Shared module. The narrative for
> [`trfs.rs`](../../src/calendar/schedules/equities/us/trfs.rs)
> lives in [`finra_trf_carteret`](finra_trf_carteret.md#module-narrative-moved-from-srccalendarschedulesequitiesustrfsrs-on-2026-09-12-utc).
> Sibling identities: [`finra_trf_nyse`](finra_trf_nyse.md).
