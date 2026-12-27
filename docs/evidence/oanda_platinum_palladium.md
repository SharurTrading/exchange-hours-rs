<!-- SPDX-License-Identifier: MIT-0 -->

# `oanda_platinum_palladium` — evidence

- **Kind:** `MarketHoursKey`
- **Owner module:** [`oanda.rs`](../../src/calendar/schedules/futures/international/oanda.rs)
- **Source sets:** [`CFD-OANDA`](../schedules/sources.md#cfd-oanda)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-12-27 UTC)

OANDA UK XPT/USD and XPD/USD share a New York clock. The UK page prints
`Platinum (XPT)` and `Palladium (XPD)` with `Sun-Fri: 18:05 - 16:59`.
Both use a single executable session and no separate order-entry phase.
The earlier regular week matched [the US commodity book](oanda_us_commodity_cfd.md).
Gold and silver have a different history and a product-specific exception
on Memorial Day 2026. The new key is intended for the two USD instruments
on the SharurMinus OANDA route when the consumer advances its pin (#332).

## Revision rows

None. Both changes are bounded by operator observations. Neither supplies
an unconditional effective date.

## Dated selectors

- 2023-06-05 — T1 — OANDA-UK-HOURS-2023-JUN-WAYBACK — first opening after the last archived 18:00–17:00 witness.
- 2024-02-20 — T1 — OANDA-UK-HOURS-2024-WAYBACK — witnessed 18:01–16:59 session.
- 2026-12-08 — T1 — OANDA-UK-HOURS-2026-12-08 — first opening after the last archived 18:01 witness.

The 2021-03-03 and 2023-06-05 prints give 18:00–17:00. The next
18:01–16:59 week is wholly inside those hours, so the commodity selector
also supplies the first undated transition. See the
[commodity era analysis](oanda_us_commodity_cfd.md#dated-selectors).
Earlier history is carried.

**December 2026 bounds, checked 2026-12-27 UTC.** The October 31 UK page
and the December 8 replay both print 18:01 for platinum and palladium.
The December 8 snapshot at 12:21:37 UTC is 07:21:37 New York. Its active
session opened on December 7. The December 11 snapshot at 12:14:32 UTC is
07:14:32 New York and prints 18:05, also observed on December 19 and 27.
Its active session opened on December 10. The 16:59 close is unchanged.

For the December 8 and 9 opening evenings the common window is
18:05–16:59. The selector uses it, withholding four minutes at the
start of each evening. A dated OANDA notice or trade-date evidence that
distinguishes those minutes would settle the two evenings (#332).
The page captures are observations. The venue’s FX schedule is unaffected.

## Holidays

**Coverage:** 2024-02-21..2027-01-26 (inclusive trade dates, New York).

The UK holiday page groups both products under US energies and metals,
or names them individually. Until December 2026 the 18:01 reopenings
agree with the weekly open. In particular the May 25, 2026 exception
singles out gold and silver for 18:05. The January 18, 2027 reopening at
18:01 is four minutes earlier than this book’s new week. The replacement
for January 19 includes that opening on the previous local evening.
The December 27 review found no later arrangements. Recheck MLK by
January 15, 2027 (#332).

### 2024

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2024-03-29 | closed | `— (closed)` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The UK group notice covers both metals. |
| 2024-05-27 | early close | `14:30 ET` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The UK group notice covers both metals. |
| 2024-05-28 | replacement blocks | `18:00 ET reopen; normal 16:59 ET close` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The UK group notice covers both metals. |
| 2024-06-19 | early close | `14:30 ET` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The UK group notice covers both metals. |
| 2024-06-20 | replacement blocks | `18:00 ET reopen; normal 16:59 ET close` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The UK group notice covers both metals. |
| 2024-07-04 | early close | `14:30 ET` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The UK group notice covers both metals. |
| 2024-07-05 | replacement blocks | `18:00 ET reopen; normal 16:59 ET close` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The UK group notice covers both metals. |
| 2024-09-02 | early close | `14:30 ET` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The UK group notice covers both metals. |
| 2024-09-03 | replacement blocks | `18:00 ET reopen; normal 16:59 ET close` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The UK group notice covers both metals. |
| 2024-11-28 | early close | `14:30 ET` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The UK group notice covers both metals. |
| 2024-11-29 | replacement blocks | `18:00 ET reopen; 14:45 ET close` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The UK group notice covers both metals. |
| 2024-12-24 | early close | `13:44 ET` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The UK group notice covers both metals. |
| 2024-12-25 | closed | `— (closed)` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The UK group notice covers both metals. |
| 2024-12-26 | late open | `18:04 ET` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The UK group notice covers both metals. |

### 2025

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2025-01-01 | closed | `US energies open late 18:04`, `Metals open late 18:04` | `OANDA-UK-HOLIDAYS` | T1 | New Year's Day: the holiday trade date is closed; the following trade date opens at the explicitly stated 18:04 |
| 2025-01-02 | late open | `18:04` | `OANDA-UK-HOLIDAYS` | T1 | 2025-01-01 evening reopen is keyed to 2025-01-02, whose opening day is the holiday. |
| 2025-01-20 | early close | `14:30` | `OANDA-UK-HOLIDAYS` | T1 | MLK Day group early close, previously omitted. |
| 2025-01-21 | replacement blocks | `18:00; 16:59` | `OANDA-UK-HOLIDAYS` | T1 | Complete replacement: previous holiday's literal reopen plus this trade date's printed or normal close. |
| 2025-02-17 | early close | `close early at 2.30 pm and reopen at 6 pm` | `OANDA-UK-HOLIDAYS` | T1 | Presidents Day |
| 2025-02-18 | replacement blocks | `18:00; 16:59` | `OANDA-UK-HOLIDAYS` | T1 | Complete replacement: previous holiday's literal reopen plus this trade date's printed or normal close. |
| 2025-04-17 | replacement blocks | `18:01; 17:00` | `OANDA-UK-HOLIDAYS` | T1 | Holy Thursday explicitly closes 17:00 ET, one minute later than the normal close; clipping cannot express this. |
| 2025-04-18 | closed | `are closed` | `OANDA-UK-HOLIDAYS` | T1 | Good Friday |
| 2025-05-26 | early close | `close early at 2:30 PM and reopen at 6:00 PM` | `OANDA-UK-HOLIDAYS` | T1 | Memorial Day |
| 2025-05-27 | replacement blocks | `18:00; 16:59` | `OANDA-UK-HOLIDAYS` | T1 | Complete replacement: previous holiday's literal reopen plus this trade date's printed or normal close. |
| 2025-06-19 | early close | `close early at 2:30 PM and reopen at 6:00 PM` | `OANDA-UK-HOLIDAYS` | T1 | Juneteenth |
| 2025-06-20 | replacement blocks | `18:00; 16:59` | `OANDA-UK-HOLIDAYS` | T1 | Complete replacement: previous holiday's literal reopen plus this trade date's printed or normal close. |
| 2025-07-04 | early close | `close early at 1 pm` | `OANDA-UK-HOLIDAYS` | T1 | Independence Day |
| 2025-09-01 | early close | `Close early at 2:30 PM, reopen at 6:00 PM` | `OANDA-UK-HOLIDAYS` | T1 | Labor Day |
| 2025-09-02 | replacement blocks | `18:00; 16:59` | `OANDA-UK-HOLIDAYS` | T1 | Complete replacement: previous holiday's literal reopen plus this trade date's printed or normal close. |
| 2025-11-27 | early close | `Close early at 2:30 PM, reopen at 6:00 PM` | `OANDA-UK-HOLIDAYS` | T1 | Thanksgiving Day |
| 2025-11-28 | replacement blocks | `18:00; 14:45` | `OANDA-UK-HOLIDAYS` | T1 | Complete replacement: previous holiday's literal reopen plus this trade date's printed or normal close. |
| 2025-12-24 | early close | `US energies: close at 13:44`, `Metals: close at 13:44` | `OANDA-UK-HOLIDAYS` | T1 | Christmas Eve, the page's own split rows agreeing |
| 2025-12-25 | closed | `US energies: open at 18:01`, `Metals: open at 18:01` | `OANDA-UK-HOLIDAYS` | T1 | Christmas Day: the reopens are the book's own evening open |

### 2026

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2026-01-01 | closed | `US energies: open at 18:01`, `Metals: open at 18:01` | `OANDA-UK-HOLIDAYS` | T1 | New Year's Day: same derivation as Christmas Day |
| 2026-01-19 | early close | `Early close at 14:29 and reopening at 18:01` | `OANDA-UK-HOLIDAYS` | T1 | MLK Day |
| 2026-02-16 | early close | `Early close at 14:29 and reopening at 18:01` | `OANDA-UK-HOLIDAYS` | T1 | Presidents Day |
| 2026-04-03 | closed | `US Energies and metals: Closed` | `OANDA-UK-HOLIDAYS` | T1 | Good Friday |
| 2026-05-25 | early close | `Close at 14:29; reopen at 18:01` | `OANDA-UK-HOLIDAYS` | T1 | Memorial Day; the gold/silver callout belongs to `oanda_metals` |
| 2026-06-19 | early close | `Close at 12:59` | `OANDA-UK-HOLIDAYS` | T1 | Juneteenth |
| 2026-07-03 | early close | `Close at 12:59` | `OANDA-UK-HOLIDAYS` | T1 | Independence Day |
| 2026-09-07 | early close | `Early close at 14:29 and reopening at 18:01` | `OANDA-UK-HOLIDAYS` | T1 | Labor Day |
| 2026-11-26 | early close | `US energies and metals: Close early at 2:29 PM, reopen at 6:01 PM` | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-11` | T1 | Thanksgiving closes early. The 18:01 ET reopening is the ordinary Friday opening. |
| 2026-11-27 | early close | `US energies and metals: Close early at 2:44 PM` | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-11` | T1 | The stated Friday close. |
| 2026-12-24 | early close | `Natural Gas, WTI Crude Oil: Early close at 13:44; Copper, Platinum, Palladium, Gold, Silver (including crosses): Early close at 13:44` | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-11` | T1 | Both in-scope groups agree. |
| 2026-12-25 | closed | `Natural Gas, WTI Crude Oil: Closed; Copper, Platinum, Palladium, Gold, Silver (including crosses): Closed` | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-11` | T1 | Both in-scope groups close. |

### 2027

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2027-01-01 | closed | `Natural Gas, WTI Crude Oil: Closed; Copper, Platinum, Palladium, Gold, Silver (including crosses): Closed` | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-11` | T1 | Both in-scope groups close. |
| 2027-01-18 | early close | `US energies and metals: Early close at 14:29 and reopening at 18:01` | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-11` | T1 | The 18:01 ET reopening establishes the following trade date. |
| 2027-01-19 | replacement blocks | 18:01 ET reopening, 16:59 ET close | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-11` | T1 | MLK evening override and the published regular close. |

## Sources

The [UK trading hours](https://www.oanda.com/uk-en/trading/hours-of-operation/)
and [holiday page](https://www.oanda.com/uk-en/trading/holiday-trading-hours/)
were checked on 2026-12-27 UTC. The December replays are in
`reviews/2026-12-27-sweep/oanda/` with their archive index. The earlier
live observation is `reviews/2026-10-31-future-update/apac-oanda/oanda-uk-hours.html`.
The 2024 holiday sections are retained in the March 2025 capture.

### Documents

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `OANDA-UK-CARTER-2025-WAYBACK` | 2025-01-09 | <https://web.archive.org/web/20250326184653id_/https://www.oanda.com/uk-en/trading/holiday-trading-hours/> | Wayback `id_` replay of capture `20250326184653`, retrieved 2026-10-11 UTC | T1 | `467313685d4d64a4b95e5112a58d0fa04583f0abe988b1478d41fddf8b04cf1c` |
| `OANDA-UK-HOLIDAYS` | 2025-01-01 .. 2026-10-30 | <https://www.oanda.com/uk-en/trading/holiday-trading-hours> | captured 2026-10-10 22:44 | T1 | `c7137ce3da4cc19d0431955feedc10fb6b9731214ad3cfc7966160e72f8559da` |
| `OANDA-UK-HOLIDAYS-CURRENT-2026-12-11` | 2026-11-25 .. 2027-01-26 | <https://www.oanda.com/uk-en/trading/holiday-trading-hours/> | retrieved 2026-12-11 00:16 UTC | T1 | `a1cf4f368d970d19abad4221fe3d628298111cd1a43e46644245bd58264ccd10` |
| `OANDA-UK-HOURS-2021-WAYBACK` | 2021-03-03 | <https://web.archive.org/web/20210303210448id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | Wayback `id_` replay of capture `20210303210448`, retrieved 2026-10-10 UTC; prints no Forex table | T1 | `ec5987239f2c79dd29fcfc40abe5a0d58c6e4ed446fa7dea653f1791b186cbed` |
| `OANDA-UK-HOURS-2023-JUN-WAYBACK` | 2023-06-05 observation; not a cutover | <https://web.archive.org/web/20230605093523id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | capture 2023-06-05; retrieved 2026-10-11 UTC | T1 | `98ddc07cf38727b2a861fd1f48c503b1b597054cbec9d1dde4b3dde1801ffb56` |
| `OANDA-UK-HOURS-2024-WAYBACK` | 2024-02-21 | <https://web.archive.org/web/20240221005503id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | Wayback `id_` replay of capture `20240221005503`, retrieved 2026-10-10 UTC | T1 | `aab9b3032c1d53e6155009fce6a5156983c2d21a2f0bd768f1860f465b8b6a63` |
| `OANDA-UK-HOURS-2026-10-31` | 2026-10-31 observation | <https://www.oanda.com/uk-en/trading/hours-of-operation/> | retrieved 2026-10-31 22:05 UTC | T1 | `13f68aa269b824ae7dd4051747084dfb1379544b8455612fec99ab44c71869a0` |
| `OANDA-UK-HOURS-2026-12-08` | 2026-12-08 observation | <https://web.archive.org/web/20261208122137id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | capture 2026-12-08 12:21:37 UTC, retrieved 2026-12-27 UTC | T1 | `7692ba0a5d10c924f9229e8872309f6ab3e079b937c4f7cccec56d5d9693a6c2` |
| `OANDA-UK-HOURS-2026-12-11` | 2026-12-11 observation | <https://web.archive.org/web/20261211121432id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | capture 2026-12-11 12:14:32 UTC, retrieved 2026-12-27 UTC | T1 | `3143daf05877d13ad62971b16efbe3e636755e75e213562e6aaff06b2189ac38` |
| `OANDA-UK-HOURS-2026-12-19` | current observation 2026-12-19 | <https://www.oanda.com/uk-en/trading/hours-of-operation/> | retrieved 2026-12-19 UTC (`reviews/2026-12-19-sweep/oanda/`) | T1 | `db1e20b8acea4599330744860e690b6835dde62585b5250da3c5674d5502c66d` |
| `OANDA-UK-HOURS-2026-12-27` | current scopes | <https://www.oanda.com/uk-en/trading/hours-of-operation/> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/oanda/oanda-uk-hours.html`) | T1 | `d5ebd45a5851d450bd8b1b6adb8d80b67b5561bda847ada0d45d7e5641b39821` |
| `OANDA-UK-HOLIDAYS-2026-12-27` | current exceptions | <https://www.oanda.com/uk-en/trading/holiday-trading-hours/> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/oanda/oanda-uk-holidays.html`) | T1 | `698fb8cd3f8aa1c47e139a4d9df68520accc35f278f538f232bc92a653798019` |

## Gaps and residual risks

The UK sources do not date either change of normal hours to an exact
opening. The December 8 and 9 openings use only the times common to both
weeks. A dated UK notice could settle those four minutes on each evening.
Earlier weekly history and holidays before 2024-02-21 need archived UK
schedules. The current holiday publication supports dates through 2027-01-26
(#332).
