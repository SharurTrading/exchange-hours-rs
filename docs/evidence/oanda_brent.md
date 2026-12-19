<!-- SPDX-License-Identifier: MIT-0 -->

# `oanda_brent` — evidence

- **Kind:** `MarketHoursKey`
- **Owner module:** [`oanda.rs`](../../src/calendar/schedules/futures/international/oanda.rs)
- **Source sets:** [`CFD-OANDA`](../schedules/sources.md#cfd-oanda)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-10-10 UTC)

OANDA's own Brent book, anchored to London by the page's own dagger note:
opens Sunday 23:01 and closes Friday 21:59 London time, with the six-minute
21:59-22:05 break and the two-hour 22:59-01:01 break Monday-Thursday.

## Revision rows

None. The module selects between the two-break grid witnessed through
2026-10-12 and the single-break sourced intersection / live grid from opening
day 2026-10-13 onward (see Dated selectors); no unconditional changeover day
is asserted. Historical completion remains tracked in #332 under the dated
current OANDA scope exception.

## The normal week

The page's timezone column names New York, but the dagger note states the
real clock in London terms:

> `†Brent Crude Oil starts at 23:01 London time on Sunday and closes at 21:59 London time on Friday. There will be a six-minute break from 21:59 - 22:05 London time Mon-Thu, and two-hours break from 22:59 - 01:01 London time Mon-Thu.`

The note is unconditional and complete (both endpoints, both breaks, both
clocks named), so the grid anchors to `Europe/London`: Sunday 23:01 wrapping
to Monday 21:59 with the two London-time breaks Monday-Thursday, then
weeknights 01:01-21:59, Friday 01:01-21:59 ending the week. The 2024 Wayback
capture corroborates with its own footnote form:

> `†Brent Crude oil: Starts at 23:01 London time on a Sunday / Closes at 21:59 London time Friday / has a break from 21:59- 22:05`

The 2022 capture shows the earlier regime — `Sun - Fri 20:00 - 18:00*` with
`*Brent Crude Oil closes an hour earlier on Fridays` — which the horizon
excludes (see Dated selectors). The current shape is OANDA's own, not the
ICE clock: the ICE specification prints weekday trading 01:00–23:00
London and 20:00–18:00 New York, with temporary US/UK DST arrangements
published separately. The 19:28 London settlement calculation is not a
session close. These underlying-contract statements do not replace
OANDA's printed blocks or key an operator-verified OANDA holiday row.

## Holidays

**Coverage:** 2024-02-21..2027-01-26 (inclusive trade dates; the operator's
own holiday page's dated sections, all times Eastern; converted to this
book's London clock at each date's own ET-London offset). Tier: T1
throughout.

Every converted scalar instant converts at five hours: none of these scalar instants falls
inside the March and late-October windows where America/New_York and
Europe/London disagree (in 2025-2026 those run roughly 2025-03-09..29,
2025-10-26..11-02, 2026-03-08..29 and 2026-10-25..11-01; the converted rows
cluster on 2025-05-26, 06-19, 07-04, 09-01, 11-27/28, 12-24/25/31 and their
2026 counterparts, all five-offset dates). The page has an explicit
`Regular trading hours` / `has regular hours` vocabulary for this book (MLK
and Presidents Day 2025 and 2026 print it), so a section that prints other
groups' rows and nothing for Brent **withholds** rather than affirms — six
2025 dates, six 2026 dates and one 2027 date ship `Unsourced` on that rule; the
2024 audit below retains seven additional withholdings.

### 2024

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2024-03-29 | closed | `— (closed)` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The expressly named Brent/BCO statement controls; event date equals London trade date, and each stated instant has a five-hour offset. |
| 2024-04-01 | unsourced | `— (arrangement withheld)` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | Easter Monday UK section names other books; Brent arrangement unstated (#332) |
| 2024-05-27 | early close | `13:30 ET` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The expressly named Brent/BCO statement controls; event date equals London trade date, and each stated instant has a five-hour offset. |
| 2024-05-28 | unsourced | `— (arrangement withheld)` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | Memorial Day Brent reopen unprinted; separate Commodities wording ambiguous (#332) |
| 2024-06-19 | early close | `13:30 ET` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The expressly named Brent/BCO statement controls; event date equals London trade date, and each stated instant has a five-hour offset. |
| 2024-06-20 | unsourced | `— (arrangement withheld)` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | Juneteenth Brent reopen unprinted; separate Commodities wording ambiguous (#332) |
| 2024-07-03 | unsourced | `— (arrangement withheld)` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | Independence eve section names only indices; Brent silent (#332) |
| 2024-07-04 | early close | `13:30 ET` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The expressly named Brent/BCO statement controls; event date equals London trade date, and each stated instant has a five-hour offset. |
| 2024-07-05 | unsourced | `— (arrangement withheld)` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | Independence Day Brent reopen unprinted (#332) |
| 2024-08-26 | unsourced | `— (arrangement withheld)` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | UK Summer Bank Holiday section names other books; Brent silent (#332) |
| 2024-09-02 | early close | `13:30 ET` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The expressly named Brent/BCO statement controls; event date equals London trade date, and each stated instant has a five-hour offset. |
| 2024-09-03 | unsourced | `— (arrangement withheld)` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | Labor Day Brent reopen unprinted; separate Commodities wording ambiguous (#332) |
| 2024-11-28 | early close | `13:30 ET` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The expressly named Brent/BCO statement controls; event date equals London trade date, and each stated instant has a five-hour offset. |
| 2024-11-29 | replacement blocks | `01:00; 20:00` (London conversion) | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The expressly named Brent/BCO statement controls. ET-to-London offset is five hours on this date; Thanksgiving reopens at 01:00 London next day and closes at 20:00 London. |
| 2024-12-24 | early close | `13:59 ET` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The expressly named Brent/BCO statement controls; event date equals London trade date, and each stated instant has a five-hour offset. |
| 2024-12-25 | closed | `— (closed)` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The expressly named Brent/BCO statement controls; event date equals London trade date, and each stated instant has a five-hour offset. |
| 2024-12-31 | early close | `14:59 ET` | `OANDA-UK-CARTER-2025-WAYBACK` | T1 | The expressly named Brent/BCO statement controls; event date equals London trade date, and each stated instant has a five-hour offset. |

### 2025

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2025-01-01 | closed | `Brent Crude Oil is closed` | `OANDA-UK-HOLIDAYS` | T1 | New Year's Day |
| 2025-01-09 | unsourced | — | `OANDA-UK-HOLIDAYS` | T1 | Carter's Day of Mourning: the section prints US index/bonds and Commodities rows, nothing for Brent; the book's regular-hours vocabulary makes silence a withholding |
| 2025-04-17 | unsourced | — | `OANDA-UK-HOLIDAYS` | T1 | Holy Thursday: same rule |
| 2025-04-18 | closed | `BCO is closed` | `OANDA-UK-HOLIDAYS` | T1 | Good Friday |
| 2025-04-21 | unsourced | — | `OANDA-UK-HOLIDAYS` | T1 | Easter Monday: section names other books but no Brent arrangement; regular-hours vocabulary makes silence a withholding (#332) |
| 2025-05-26 | early close | `closes early at 1:30 PM and reopen at 8:00 PM` | `OANDA-UK-HOLIDAYS` | T1 | Memorial Day, 1:30 PM ET = 18:30 London |
| 2025-05-27 | replacement blocks | `01:00; 21:59; 22:05; 22:59` | `OANDA-UK-HOLIDAYS` | T1 | Complete replacement: previous holiday's literal reopen plus this trade date's printed or normal close. |
| 2025-06-19 | early close | `closes early at 1:30 PM and reopens at 8:00 PM` | `OANDA-UK-HOLIDAYS` | T1 | Juneteenth, 18:30 London |
| 2025-06-20 | replacement blocks | `01:00; 21:59` | `OANDA-UK-HOLIDAYS` | T1 | Complete replacement: previous holiday's literal reopen plus this trade date's printed or normal close. |
| 2025-07-03 | unsourced | — | `OANDA-UK-HOLIDAYS` | T1 | Independence Day eve: the section prints US index and Commodities rows, nothing for Brent |
| 2025-07-04 | early close | `close early at 1:30 pm` | `OANDA-UK-HOLIDAYS` | T1 | Independence Day, 18:30 London |
| 2025-08-25 | unsourced | — | `OANDA-UK-HOLIDAYS` | T1 | UK Summer Bank Holiday: section names other books but no Brent arrangement; regular-hours vocabulary makes silence a withholding (#332) |
| 2025-09-01 | early close | `Close early at 1:30 PM, reopen at 8:00 PM` | `OANDA-UK-HOLIDAYS` | T1 | Labor Day, 18:30 London |
| 2025-09-02 | replacement blocks | `01:00; 21:59; 22:05; 22:59` | `OANDA-UK-HOLIDAYS` | T1 | Complete replacement: previous holiday's literal reopen plus this trade date's printed or normal close. |
| 2025-11-26 | unsourced | — | `OANDA-UK-HOLIDAYS` | T1 | Thanksgiving eve: the section prints one Agricultural row, Brent silent |
| 2025-11-27 | early close | `Close early at 1:30 PM, reopen at 8:00 PM` | `OANDA-UK-HOLIDAYS` | T1 | Thanksgiving, 18:30 London |
| 2025-11-28 | replacement blocks | `01:00; 20:00` | `OANDA-UK-HOLIDAYS` | T1 | Complete replacement: previous holiday's literal reopen plus this trade date's printed or normal close. |
| 2025-12-24 | early close | `Brent Crude Oil: close at 13:59` | `OANDA-UK-HOLIDAYS` | T1 | Christmas Eve, 13:59 ET = 18:59 London |
| 2025-12-25 | closed | `Brent Crude Oil: closed` | `OANDA-UK-HOLIDAYS` | T1 | Christmas Day |
| 2025-12-31 | early close | `Brent Crude Oil: close at 14:59` | `OANDA-UK-HOLIDAYS` | T1 | New Year's Eve, 14:59 ET = 19:59 London |

### 2026

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2026-01-01 | closed | `Brent Crude Oil: closed` | `OANDA-UK-HOLIDAYS` | T1 | New Year's Day |
| 2026-04-03 | closed | `Brent Crude Oil: Closed` | `OANDA-UK-HOLIDAYS` | T1 | Good Friday |
| 2026-04-06 | unsourced | — | `OANDA-UK-HOLIDAYS` | T1 | Easter Monday: section names other books but no Brent arrangement; regular-hours vocabulary makes silence a withholding (#332) |
| 2026-05-01 | unsourced | — | `OANDA-UK-HOLIDAYS` | T1 | Labour Day: section names other books but no Brent arrangement; regular-hours vocabulary makes silence a withholding (#332) |
| 2026-05-04 | unsourced | — | `OANDA-UK-HOLIDAYS` | T1 | Early May Bank Holiday: section names other books but no Brent arrangement; regular-hours vocabulary makes silence a withholding (#332) |
| 2026-05-25 | early close | `Early close at 13:29; reopen at 20:01` | `OANDA-UK-HOLIDAYS` | T1 | Memorial Day, 13:29 ET = 18:29 London; the reopen 20:01 ET = 01:01 London next day, this book's own evening open |
| 2026-06-19 | early close | `Early close at 13:29` | `OANDA-UK-HOLIDAYS` | T1 | Juneteenth, 18:29 London |
| 2026-07-03 | early close | `Early close at 13:29` | `OANDA-UK-HOLIDAYS` | T1 | Independence Day, 18:29 London |
| 2026-08-31 | unsourced | — | `OANDA-UK-HOLIDAYS` | T1 | UK Summer Bank Holiday: section names other books but no Brent arrangement; regular-hours vocabulary makes silence a withholding (#332) |
| 2026-09-07 | early close | `Early close at 13:29` | `OANDA-UK-HOLIDAYS` | T1 | Labor Day, 18:29 London |
| 2026-11-25 | unsourced | — | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-19` | T1 | Thanksgiving eve: the section prints one Agricultural row (`Close at 2:19 PM ET`), Brent silent (#332) |
| 2026-11-26 | early close | `Close early at 1:29 PM, reopen at 8:01 PM` | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-19` | T1 | Thanksgiving, 13:29 ET = 18:29 London; reopen 20:01 ET = 01:01 London next day |
| 2026-11-27 | replacement blocks | `01:01; 19:59` | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-19` | T1 | Complete replacement: Thanksgiving reopen 20:01 ET (01:01 London) through Friday close 2:59 PM ET (19:59 London) |
| 2026-12-24 | early close | `Early close at 13:59` | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-19` | T1 | Christmas Eve, 13:59 ET = 18:59 London |
| 2026-12-25 | closed | `Closed` | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-19` | T1 | Christmas Day |
| 2026-12-28 | unsourced | — | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-19` | T1 | Boxing Day (Observed): section names AU200, UK100, Sugar and UK Share CFDs, Brent silent (#332) |
| 2026-12-31 | early close | `Early close at 14:59` | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-19` | T1 | New Year's Eve, 14:59 ET = 19:59 London |

### 2027

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2027-01-01 | closed | `Closed` | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-19` | T1 | New Year's Day |
| 2027-01-18 | unsourced | — | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-19` | T1 | Martin Luther King, Jr. Day: section names other books, omitting the `Regular trading hours` line printed in 2025–2026 (#332) |

### Live hours update (2026-12-19 UTC)

The live UK hours page (`OANDA-UK-HOURS-2026-12-19`, sha256
`db1e20b8acea4599330744860e690b6835dde62585b5250da3c5674d5502c66d`, corroborated
by `ca-en` and `sg-en`) now prints one daily Mon-Thu break instead of two:

> `†Brent Crude Oil starts at 23:01 London time on Sunday and closes at 21:59 London time on Friday. There is a daily break from 21:59 to 01:01 London time Mon-Thu.`

The 54-minute `22:05-22:59` London block is removed. Because the changeover is
undated between the last committed two-break capture (`2026-10-12`) and the
`2026-12-19` capture, `oanda_brent_profile_at` serves the two-rule sourced
intersection from opening day `2026-10-13` onward (holding under both states).

## Dated selectors

Two sourced London grids; `sourcing.rs` declares the normal week witnessed from
**2024-02-21**, the operator's archived page print whose footnote states the
two-break London grid (corroborated through `2026-10-12`). From observation
bound `2026-10-13` (`BRENT_INTERSECTION_FIRST_OPEN_DAY` in `oanda.rs`, **not**
a cutover), the module serves the single-break sourced intersection matching
the live `2026-12-19` hours page (`OANDA-UK-HOURS-2026-12-19`). The 2021-03-03
through 2023-06-05 captures print the earlier `20:00 - 18:00` New-York regime
with its Friday-early-close asterisk, so the changeover is undated and the span
below the 2024 witness stays carried — see the residual below for why the
2026-10-04 intersection rule does not serve it.

## Sources

- <https://www.oanda.com/uk-en/trading/hours-of-operation/> — the operator's
  hours page, captured 2026-10-10 22:36 UTC and rendered by the maintainer to
  PDF the same UTC date.
- <https://www.oanda.com/uk-en/trading/holiday-trading-hours> — the
  operator's UK holiday page, captured 2026-10-10 22:44 UTC.

### Documents

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `OANDA-UK-HOURS-2026-12-19` | current observation 2026-12-19 | <https://www.oanda.com/uk-en/trading/hours-of-operation/> | retrieved 2026-12-19 UTC (`reviews/2026-12-19-sweep/oanda/`) | T1 | `db1e20b8acea4599330744860e690b6835dde62585b5250da3c5674d5502c66d` |
| `OANDA-UK-HOLIDAYS-CURRENT-2026-12-19` | 2026-11-26 .. 2027-01-26 | <https://www.oanda.com/uk-en/trading/holiday-trading-hours/> | retrieved 2026-12-19 UTC (`reviews/2026-12-19-sweep/oanda/`) | T1 | `8a47caa1687c1c23d51594dbfc9e8da4a4e120c852beea17ba8144701dcbeaa9` |

The shared OANDA artifacts below retain the canonical document rows from
[`oanda_fx.md`](oanda_fx.md) and
[`oanda_us_index_cfd.md`](oanda_us_index_cfd.md). Their recorded digests
resolve the native Brent schedule and holiday citations in this file.

The underlying comparison additionally cites the following primary artifact,
saved as `normal-weeks/oanda-underlying-policy-2026-10-12/ice-brent-product-219.html`
in the research store. It establishes ICE contract hours, not OANDA hours.

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `OANDA-STATIC-HOURS-252` | undated earlier grids; no effective day asserted | <https://www.oanda.com/assets/documents/252/Hours_of_Operation.pdf> | retrieved 2026-10-11 UTC | T1 | `778ea39e0f71005015a111963061cd86f8d7fce7b589af0279316992239244ba` |
| `OANDA-UK-HOURS-PDF` | current | <https://www.oanda.com/uk-en/trading/hours-of-operation/> | rendered 2026-10-10 (maintainer-saved page-to-PDF) | T1 | `d8a853cd621313feec96eb1ee0f45b81b7674dea2e0e6cb50b175e78347153d7` |
| `OANDA-UK-HOURS-HTML` | current | <https://www.oanda.com/uk-en/trading/hours-of-operation/> | captured 2026-10-10 22:36 | T1 | `60f6143dd5d678b1a34a9937aa938d2884380a33bf3542a4c72f8f03fa3607b7` |
| `OANDA-UK-HOLIDAYS` | 2025-01-01 .. 2026-10-30 | <https://www.oanda.com/uk-en/trading/holiday-trading-hours> | captured 2026-10-10 22:44 | T1 | `c7137ce3da4cc19d0431955feedc10fb6b9731214ad3cfc7966160e72f8559da` |
| `OANDA-UK-HOURS-2024-WAYBACK` | 2024-02-21 | <https://web.archive.org/web/20240221005503id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | Wayback `id_` replay of capture `20240221005503`, retrieved 2026-10-10 UTC | T1 | `aab9b3032c1d53e6155009fce6a5156983c2d21a2f0bd768f1860f465b8b6a63` |
| `OANDA-UK-HOURS-2022-WAYBACK` | 2022-05-18 | <https://web.archive.org/web/20220518092953id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | Wayback `id_` replay of capture `20220518092953`, retrieved 2026-10-10 UTC | T1 | `8dd71db7accc2a40faeb531f0c5c29db0eb289c9ef45a69bc14b75148257cbea` |
| `OANDA-UK-CARTER-2025-WAYBACK` | 2025-01-09 | <https://web.archive.org/web/20250326184653id_/https://www.oanda.com/uk-en/trading/holiday-trading-hours/> | Wayback `id_` replay of capture `20250326184653`, retrieved 2026-10-11 UTC | T1 | `467313685d4d64a4b95e5112a58d0fa04583f0abe988b1478d41fddf8b04cf1c` |
| `ICE-BRENT-SPEC-2026-10-12` | current specification observed 2026-10-12; no historical cutover claimed | <https://www.ice.com/products/219/Brent-Crude-Futures> | 2026-10-12 UTC | T1 | `8b9ca9b5ddfbfe482e33f6a5f5055a5e803988a5ca84a01d613e36106c711f0b` |

## Gaps and residual risks

- **The pre-2024-02-21 normal week is carried, not sourced, and the
  2026-10-04 intersection rule cannot serve it.** The 2021-03-03..2023-06-05
  regime (`20:00 - 18:00`, Friday an hour early) is anchored to New York
  while the current grid is the London dagger schedule, and the two grids
  are not nested: during the roughly five weeks a year when the United
  States and the United Kingdom disagree on daylight saving, the legacy
  state's London-equivalent boundaries shift by an hour, so the current
  grid's 22:05-22:59 later block would be wrong under the legacy state in
  those weeks and the legacy shape would be wrong under the current one in
  others. No single static grid holds under both witnessed states, so the
  span refuses on the date-aware surface. The changeover hunts themselves
  closed negative in the 2026-10-12 sweep (see
  [`oanda_fx.md`](oanda_fx.md)); named closers: a dated OANDA UK operator
  artifact stating the changeover, or a separately reviewed per-era
  cross-zone selector build for the intersection.
- The twenty `Unsourced` dates close with UK-scoped operator artifacts
  printing the book's arrangements (#332); the page's own regular-hours
  vocabulary is the affirmative form to look for.
- The ET-to-London conversion rests on every row being a five-offset date;
  a future holiday landing inside a DST-disagreement window needs its own
  offset check before conversion.

## Publication audit — 2026-10-11 UTC

The source's minute values are literal. The 2025 18:00 ET US reopens and
20:00 ET Brent reopens are not rounded to 18:01 or 20:01. Evening opens
attach to the following trade date. Replacement blocks retain the entire
trading day, including any next-day early close and Brent's late segment.

Monday's daytime session begins on Sunday at 23:01 London; there is no
additional Monday 01:01 opening. The 01:01 rule applies Tuesday–Friday.
The Monday 22:05–22:59 segment remains separate.

Pending-order storage outside the printed trading windows is a broker facility,
not a timed session phase; see [the shared scope decision](oanda_fx.md#pending-orders-and-session-scope--2026-10-11-utc) (#333).

## Archived 2024 scope — 2026-10-11 UTC

The March 2025 UK archive explicitly names Brent/BCO in the 2024 Good Friday, Memorial, Juneteenth, Independence, Labor, Thanksgiving and Christmas/New Year sections. Its 2024-05-01 and 2024-05-06 BCO/USD `is open` statements affirm ordinary trading. The book's regular-hours vocabulary makes the 2024-04-01 Easter, 2024-07-03 Independence eve and 2024-08-26 UK bank-holiday sections' Brent silence a withholding. Four additional following dates (2024-05-28, 2024-06-20, 2024-07-05, 2024-09-03) withhold exact sessions: the preceding sections specify Brent's early close but no Brent reopen; separate `Commodities` late-open wording does not establish this book's interval. Closing condition: UK-scoped operator statements fixing these seven arrangements (#332). Thanksgiving alone explicitly prints Brent's 20:00 ET reopen and Friday 15:00 ET close, producing the 01:00–20:00 London replacement. All seven converted early-close instants fall on five-hour ET-to-London dates; Good Friday's closure needs no scalar conversion inside the March DST mismatch. Earlier dates are outside the 2024-02-21 holiday window; no pre-witness close is derived. The table has 47 rows, including seventeen withheld dates. All seventeen new rows cite the byte-identical Carter archive through oanda_us_index_cfd.md's Documents table.

## Consistent UK holiday scope — 2026-10-11 UTC

The same silence rule applies to Easter Monday 2025-04-21 and 2026-04-06, UK Summer Bank Holiday 2025-08-25 and 2026-08-31, Labour Day 2026-05-01, Early May Bank Holiday 2026-05-04, Thanksgiving eve 2026-11-25, Boxing Day (Observed) 2026-12-28 and MLK Day 2027-01-18. These nine sections name other books but do not affirm Brent trading. The corresponding May 2024 and May 2025 sections explicitly name BCO/USD as open, so those dates remain audited normal. The 2026-09-07 Brent statement prints only the 13:29 ET close; the section's 20:01 reopen is Agricultural wording and does not provide this book's reopening. No Brent reopen is attributed to that statement. Seven 2024, six 2025, six 2026 and one 2027 dates (20 total) are withheld; UK-scoped operator arrangements close those gaps (#332).
