<!-- SPDX-License-Identifier: MIT-0 -->

# `oanda_metal_crosses` — evidence

- **Kind:** `MarketHoursKey`
- **Owner module:** [`oanda.rs`](../../src/calendar/schedules/futures/international/oanda.rs)
- **Source sets:** [`CFD-OANDA`](../schedules/sources.md#cfd-oanda)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-12-22 UTC)

OANDA's gold and silver crosses: `XAU` and `XAG` against AUD, CAD, CHF, EUR,
GBP, HKD, JPY, NZD and SGD, and `XAU/XAG`. They share the grid and holidays of
the USD pairs in [`oanda_metals`](oanda_metals.md) from opening day
2024-02-11. Before it they opened seven minutes later than the USD pairs. One
calendar can hold only one normal week per day, so they need their own key.

The key is dormant. The planned market is OANDA's 19 spot gold and silver
crosses, whose hours were read from `oanda_metals` until this key. It becomes
served, with the review cadence that brings, when a consumer routes a cross to
it.

## Revision rows

- 2024-02-11 — T2 — `OANDA-CANDLES-METALS-FINDINGS` — first New York
opening day on the current grid, encoded by a selector constant rather than a
`revisions!` block.

## The normal week

The page saved on 2026-12-19 prints every cross as it prints the USD pairs
(`OANDA-UK-HOURS-2026-12-19`; `OANDA-UK-HOURS-2024-WAYBACK` is the first capture
to do so). The operator's Canadian and Singapore pages saved that day agree on
all 19:

> `XAU/EUR | EUR | New York | 100 | Sun-Fri: 18:05 - 16:59`

The 2023-06-05 page (`OANDA-UK-HOURS-2023-JUN-WAYBACK`) prints two opens:

> `XAU/USD | USD | New York | 100 | Sun-Fri: 18:03 - 16:58`
>
> `XAU/EUR | EUR | New York | 100 | Sun-Fri: 18:10 - 16:58`

Every other cross has the `XAU/EUR` hours there, and the two NZD crosses add a
break:

> `XAU/NZD | NZD | New York | 100 | Sun-Fri: 18:10 - 12:58; 13:03 - 16:58`

The rows print no daylight-saving marker, so `America/New_York` carries the
transitions. The operator names no separate regular session or timed
order-entry phase: the whole window is `regular`, as for the USD pairs.

## Holidays

**Coverage:** 2024-02-21..2027-01-26 (inclusive trade dates).

This key reads the [`oanda_metals` table](oanda_metals.md#holidays), where the
rows and their documents are recorded. The operator's page puts both in one
group, and where it names them it names them together: `Gold, Silver and their
crosses reopen at 18:05` for Memorial Day 2026, and `Copper, Platinum,
Palladium, Gold, Silver (including crosses)` for Christmas 2026 and New Year
2027.

## Dated selectors

- **Opening days 2021-12-14 through 2024-02-08 — `18:10 - 16:58`.** The
  2021-12-14 page is the first to print the crosses. The 2021-12-08 page that
  starts the USD pairs' history lists only `Gold (XAU/USD)` and `Silver
  (XAG/USD)`, so the crosses' witness starts six days later.
- 2024-02-11 — T2 — `OANDA-CANDLES-METALS-FINDINGS` — the current
  `18:05 - 16:59` grid from this opening day.
- **Below 2021-12-14**: carried, and refused by date-aware queries (#332). The
  2021-03-03..2021-08-18 pages print one coarse `18:00 - 17:00` row for all
  gold and one for all silver.

The 2021-12-14 page prints `18:10` for all 19 crosses, but its closes run
`16:58`, `16:59`, `16:60`, `16:61` down the column, a spreadsheet fill error.
`XAU/AUD` and both NZD crosses print `16:58`, and the 2022-05-18 page prints it
for every cross. The note under the 2021-12-14 table disagrees with its rows on
the open:

> `*Metals trading will be closed from 16:58 until to 18:03 (New York time) daily.`

The 2021-12-08 page carries the same note under a table that lists only the USD
pairs, which do open at 18:03. The 2022-05-18 page has dropped it. The key serves
`18:10` because that is the open both statements allow.

## Dating the change — 2026-12-22 UTC

Candles from the operator's practice price service were read for all 21 gold
and silver instruments. The candle data is retained privately under OANDA's
terms. `OANDA-CANDLES-METALS-FINDINGS` holds the counts and results used here.
Anyone with their own practice key can repeat them with the scripts beside it in
the store. A candle's time is the start of its bucket, and it exists only if the price
updated then; the convention and its limits are in
[`oanda_fx.md`](oanda_fx.md#machine-channel-witnessing-and-the-dated-boundary--2026-10-16-utc-corrected-2026-10-17-in-review).
The minute values come from the pages. The candles only choose between the two
printed grids.

**The current grid from 2024-02-11 is proved by quotes.** The earlier grid is
closed from 16:58 and until 18:10. Five-second starts, New York time
(`OANDA-CANDLES-METALS-FINDINGS`):

| Crosses | Thu 02-08 open | Fri 02-09 last | Sun 02-11 open | Mon 02-12 last | Mon 02-12, after 16:58:00 and before 16:59:00 |
|---|---|---|---|---|---|
| 17, all but NZD | 18:10:00 | 16:58:00 or earlier | 18:04:55 | 16:59:00 or 16:59:05 | 3 to 11 |
| `XAU/NZD` | 18:10:00 | 16:57:55 | 18:07:40 | 16:59:45 | 9 |
| `XAG/NZD` | 18:10:00 | 16:57:50 | 18:10:40 | 16:59:45 | 7 |

All 19 quoted inside the earlier grid's break at Monday's close, so the session
opened Sunday 2024-02-11 is on the current grid. No session opens between it
and the one opened Thursday 2024-02-08. The close and the open moved together.

**The earlier grid cannot be proved by quotes alone.** It lies wholly inside
the current one, so a quote that fits it fits both. It rests on the pages from
2021-12-14 to 2023-06-05 and on the one-minute record
(`OANDA-CANDLES-METALS-FINDINGS`). From 2021-12-14 to 2024-02-08 there were
563 Sunday-to-Thursday evenings, 555 of them with quotes. Across the 19 crosses
that gives 10,535 evenings with a quote, ten short of the full count because ten
crosses have no candle by 18:20 on 2022-06-26. Of those:

- 10,504 begin in the 18:10 minute;
- 30, all silver, `XAU/XAG` included, begin at 18:12 to 18:14 on 2023-10-02,
  2023-10-11 and 2023-10-15, when `XAG/USD` was as late;
- one, `XAU/XAG` on 2023-10-25, begins at 18:09.

`XAU/USD` has an 18:03 candle on 553 of those evenings, so the feed was live
while the crosses were silent. Of these, 177 evenings follow the last page of
that grid, and all fit it but for that one `XAU/XAG` minute. Serving it through
2024-02-08 is also the sourced intersection of the two printed grids: no instant
it calls open is closed under either.

## The NZD crosses

`XAU/NZD` and `XAG/NZD` use this key. Their extra break is instrument data for
the caller, as it is for the NZD currency pairs. What a caller needs, in
Auckland time (`OANDA-CANDLES-METALS-FINDINGS`):

| Auckland dates | Break | Rests on |
|---|---|---|
| 2021-12-14 to 2023-10-21 | 06:58 to 07:03 | The pages quoted below; no quote from 06:59 to 07:02 on any date |
| 2023-10-24 to 2024-02-10 | none seen | Quotes in every break minute on all 78 dates with candles |
| from 2024-02-13 | 06:59 to 07:05 | The 2024-02-21 page and later; last start 06:59, first 07:04 |

The break follows the Auckland clock. The 2021-12-14 and 2022-05-18 pages
(`OANDA-UK-HOURS-2021-DEC-14-WAYBACK`, `OANDA-UK-HOURS-2022-WAYBACK`) state it
that way in their FX section, for all NZD pairs:

> `Note: There is an additional 5-minute break for NZD pairs starting at 06:58 Auckland time.`

The metals rows' `12:58; 13:03` New York matches it only while Auckland is 18
hours ahead; it falls at 13:58 or 14:58 New York in the rest of the year. No
operator statement says the break was lifted in October 2023, so that row is an observation, not a dated change.

On the evening of Monday 2024-02-12 both quoted inside the daily break:
`XAU/NZD` from 17:01 to 17:38, 17:46 to 17:50 and 18:00 to 18:04, `XAG/NZD`
from 18:00 to 18:04. Both were then silent until 18:33
(`OANDA-CANDLES-METALS-FINDINGS`). No other evening read has either inside that
break. This key keeps the printed 18:05 open for that evening.

The key serves Good Friday, trade date 2024-03-29, as closed because
OANDA's holiday page says so, although `XAU/NZD` has candles at 18:04, 18:05,
18:06, 18:11 and 18:13 New York the evening before and at 14:04 that day, and
`XAG/NZD` at 18:04 and 14:04. No operator statement explains either date's strays.

## Sources

The operator's hours page and its archived captures, and the operator's
practice price service.

### Documents

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `OANDA-UK-HOURS-2026-12-19` | current observation 2026-12-19 | <https://www.oanda.com/uk-en/trading/hours-of-operation/> | retrieved 2026-12-19 UTC (`reviews/2026-12-19-sweep/oanda/`) | T1 | `db1e20b8acea4599330744860e690b6835dde62585b5250da3c5674d5502c66d` |
| `OANDA-UK-HOURS-2024-WAYBACK` | 2024-02-21 | <https://web.archive.org/web/20240221005503id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | Wayback `id_` replay of capture `20240221005503`, retrieved 2026-10-10 UTC | T1 | `aab9b3032c1d53e6155009fce6a5156983c2d21a2f0bd768f1860f465b8b6a63` |
| `OANDA-UK-HOURS-2023-JUN-WAYBACK` | 2023-06-05 observation; not a cutover | <https://web.archive.org/web/20230605093523id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | capture 2023-06-05; retrieved 2026-10-11 UTC | T1 | `98ddc07cf38727b2a861fd1f48c503b1b597054cbec9d1dde4b3dde1801ffb56` |
| `OANDA-UK-HOURS-2022-WAYBACK` | 2022-05-18 | <https://web.archive.org/web/20220518092953id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | Wayback `id_` replay of capture `20220518092953`, retrieved 2026-10-10 UTC | T1 | `8dd71db7accc2a40faeb531f0c5c29db0eb289c9ef45a69bc14b75148257cbea` |
| `OANDA-UK-HOURS-2021-DEC-14-WAYBACK` | 2021-12-14 observation; not a cutover | <https://web.archive.org/web/20211214174356id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | capture 2021-12-14; retrieved 2026-10-11 UTC | T1 | `2bb00b45f21e14a5c3250cd374e5e2204d7ea7a7d4833fe3824c1effa7f452e7` |
| `OANDA-UK-HOURS-2021-DEC-WAYBACK` | 2021-12-08 observation; not a cutover | <https://web.archive.org/web/20211208123011id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | capture 2021-12-08; retrieved 2026-10-11 UTC | T1 | `63e6d54029b72e0ef1ec32f92b8c3412bd24edf05df9fda9fa2b4dce98cb78fb` |
| `OANDA-CANDLES-METALS-FINDINGS` | 2021-12-01 .. 2024-03-31 | <https://api-fxpractice.oanda.com/v3/instruments/> | retrieved 2026-12-22 UTC | T2 | `b93fc52d19b5042adaed9338ea40469879a8f0c906c2c238d6a4c5940484752f` |

The findings, their limits and the scripts that produce them are in the research
store at `normal-weeks/oanda-metal-cross-opens-2026-12-22/`. The three pages
saved on 2026-12-19 are in `reviews/2026-12-19-sweep/oanda/`. The 2021-12-14 page is at
`normal-weeks/oanda-uk-wayback-audit-2026-10-11/hours-captures/20211214174356.html`.
Store paths for the other pages: see [`oanda_fx.md`](oanda_fx.md).

## Gaps and residual risks

- Opening days below 2021-12-14 and holidays before 2024-02-21 stay open in
  #332.
- Between 2023-06-05 and 2024-02-08 the earlier grid rests on the
  repeated 18:10 first quote, not on a page.
- The practice service was read. That the live service matches is not
  established (#332).
- The NZD crosses' missing break, and their quotes on 2024-02-12 and Good Friday
  2024, are unexplained. An operator notice would close them.
