<!-- SPDX-License-Identifier: MIT-0 -->

# `oanda_singapore30_cfd` — evidence

- **Kind:** `MarketHoursKey`
- **Owner module:** [`oanda_asia.rs`](../../src/calendar/schedules/futures/international/oanda_asia.rs)
- **Source sets:** [`CFD-OANDA`](../schedules/sources.md#cfd-oanda)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-10-12 UTC)

The broker current day/night grid and bounded holiday audit are documented below.

## Revision rows

None. No `revisions!` block exists and no changeover day is asserted: the
module's era bounds are the archived page-print observations listed under
`## Dated selectors`, and the machine-channel witnessing (recorded in
[`oanda_china50_cfd.md`](oanda_china50_cfd.md)) dates no current-grid day.

## The normal week

OANDA Europe Limited's UK hours page listed `Singapore 30`, timezone `Singapore`,
with `Mon - Fri 08:31 - 17:19; 17:51 - 05:14` through the 2026-12-08 capture
(`OANDA-UK-HOURS-2024-WAYBACK`, `OANDA-UK-HOURS-HTML`, `OANDA-UK-HOURS-PDF`,
`OANDA-UK-HOURS-CURRENT-2026-10-12`, `OANDA-UK-HOURS-2026-12-08`). The 2026-12-19 capture prints
`Mon - Fri 08:31 - 17:19; 17:51 - 04:44` (`OANDA-UK-HOURS-2026-12-19`, see
Holidays below). Singapore is UTC+08:00 with no seasonal offset.
The first block is daytime and the second opens on each Monday–Friday and
wraps into the next civil day. Friday night therefore ends on Saturday.
The containing block's closing civil day supplies its trade date; Monday night and Tuesday daytime both carry Tuesday's
closing civil trade date, while session bounds preserve the separate blocks. This is the
crate's closing-day convention, not SGX's futures trade-date assignment.

The operator publishes no separate regular-hours designation or timed
order-entry phase for this CFD. `regular` is empty; both published executable
blocks are `extended`, and `order_entry` is empty. Pending-order storage is a
broker facility rather than a sourced timed phase (#333).
No SGX expiry, last-trading-day, first-settlement-day, auction or futures
maintenance time is copied into the broker profile.

## Holidays

**Coverage:** 2026-10-10..2027-01-26 (inclusive trade dates).

Reviewed 2026-12-27 UTC. The [UK hours captures](oanda_platinum_palladium.md#documents)
of 2026-10-31 and 2026-12-08 both still give the 05:14 SGT close.
`OANDA-UK-HOURS-2026-12-08` was captured at 12:21 UTC, 20:21 in Singapore,
during the Tuesday night session. That session keeps its Wednesday
05:14 close. From opening day 2026-12-09 the calendar uses only hours
common to this grid and the 2026-12-19 publication.

`OANDA-UK-HOURS-2026-12-11` anomalously lists 00:31–09:19 and 09:51–20:44
under a local-time heading. Every boundary is exactly eight hours earlier
than the unambiguous Singapore times in `OANDA-UK-HOURS-2026-12-19` and
[the December 27 capture](oanda_us_commodity_cfd.md#documents).
The four values correspond to the UTC display of that same grid. No
dated operator notice supports a separate eight-hour move and reversal.
The selector uses the two consistent local-time publications on either
side of this anomalous print. The exact date of the shorter night
session remains unknown (#332).

The December 27 UK holiday page still conflicts with the weekly hours.
On `2026-12-24` and `2026-12-31`, the holiday
page (`OANDA-UK-HOLIDAYS-CURRENT-2026-12-19`) prints
`SG30: Early close at 16:14` ET (= `05:14` SGT next day, matching the *prior*
night close), and `CN50, SG30: Closed` on `2026-12-25` and `2027-01-01`. Both
Friday rows serve the sourced intersection (`17:51-04:44` SGT prior-night leg,
Friday day closed) and Saturday trade dates `2026-12-26` and `2027-01-02` ship
`Closed` to close the Friday-night legs; the `04:44` vs `05:14` half-hour
conflict is disclosed here and in #332.

### 2026

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2026-12-25 | replacement blocks | `17:51; 04:44` (SGT; prior night leg only, intersection) | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-19` | T1 | SG30: 12/24 `Early close at 16:14` ET (= `05:14` SGT on 2026-12-25) conflicts with the live hours page's `04:44` SGT night close; intersection serves the Thursday-night leg `17:51`–`04:44` SGT while Friday day is closed (12/25 `Closed`); Friday night is closed by the `2026-12-26` row. |
| 2026-12-26 | closed | `Closed` (Friday night leg) | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-19` | T1 | SG30: 12/25 `Closed` ET. Under the closing-day trade-date rule, Friday night (`17:51` SGT 2026-12-25 to `04:44` SGT 2026-12-26 = `04:51`–`15:44` ET 2026-12-25) carries Saturday trade date `2026-12-26` and is closed here. |

### 2027

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2027-01-01 | replacement blocks | `17:51; 04:44` (SGT; prior night leg only, intersection) | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-19` | T1 | SG30: 12/31 `Early close at 16:14` ET (= `05:14` SGT on 2027-01-01) conflicts with the live hours page's `04:44` SGT night close; intersection serves the Thursday-night leg `17:51`–`04:44` SGT while Friday day is closed (01/01 `Closed`); Friday night is closed by the `2027-01-02` row. |
| 2027-01-02 | closed | `Closed` (Friday night leg) | `OANDA-UK-HOLIDAYS-CURRENT-2026-12-19` | T1 | SG30: 01/01 `Closed` ET. Under the closing-day trade-date rule, Friday night (`17:51` SGT 2027-01-01 to `04:44` SGT 2027-01-02 = `04:51`–`15:44` ET 2027-01-01) carries Saturday trade date `2027-01-02` and is closed here. |

## Dated selectors

The module serves the witnessed normal-week eras; `profile_at` keys each
Singapore opening day to its era. `sourcing.rs` declares the normal week
witnessed from **2021-03-03**, the operator's archived page print that first
lists the Singapore 30 row.

The spans, and what each rests on (the module's era-bound constants are
keyed observations, not effective days — LAW-NO-FABRICATED-DATES):

- 2023-06-06 — T1 — the 2023-06-05 05:35 UTC page print (`OANDA-UK-HOURS-2023-JUN-WAYBACK`) is the last earlier-grid observation, taken 13:35 Singapore inside that day's day session; the era-bound constant keys the following opening day.
- 2024-02-21 — T1 — the 2024-02-21 00:55 UTC page print (`OANDA-UK-HOURS-2024-WAYBACK`) is the first current-grid observation, taken 08:55 Singapore inside that day's day session; the era-bound constant keys this opening day.
- 2026-12-09 — T1 — `OANDA-UK-HOURS-2026-12-08` and `OANDA-UK-HOURS-2026-12-19` — `SINGAPORE30_INTERSECTION_2026_FIRST_OPEN_DAY` in `oanda_asia.rs` bounds the first opening day after the last 05:14 SGT observation.
- **Opening days 2021-03-03 through 2023-06-05 — the earlier grid
  `Mon - Fri 08:30 - 17:20; 17:50 - 04:45`.** The 2021-03-03 capture prints
  it (`OANDA-UK-HOURS-2021-WAYBACK`); the 2023-06-05 capture — taken 13:35
  Singapore, inside that day's day session — still prints it
  (`OANDA-UK-HOURS-2023-JUN-WAYBACK`), and every intervening replay prints
  the identical grid.
- **Opening days 2023-06-06 through 2024-02-20 — the sourced intersection.**
  The changeover is undated (last earlier-grid print 2023-06-05, first
  current-grid print 2024-02-21 08:55 Singapore; no Wayback capture sits
  between). The span serves the window both witnessed states hold — day
  `08:31 - 17:19`, night `17:51 - 04:45`, the night close held at the
  earlier 04:45 rather than adopting the current 05:14 — per the charter's
  2026-10-04 rule; the residual is disclosed below. The machine-channel
  witnessing includes an earlier-day-grid observation in
  the retained February 9 day-close sample but cannot date the current
  day state; the night leg has its own record below.
- **Opening days 2024-02-21 through 2026-12-08 — the prior grid
  `08:31 - 17:19; 17:51 - 05:14`** (the 2024-02-21 capture,
  `OANDA-UK-HOURS-2024-WAYBACK`; the 2026-10-10, 2026-10-12, 2026-10-31 and 2026-12-08 captures
  corroborate).
- **Opening days from 2026-12-09 — the `04:44` night-close sourced intersection**
  (`08:31 - 17:19; 17:51 - 04:44`, matching the live 2026-12-19 hours page
  `OANDA-UK-HOURS-2026-12-19`; the holiday page's `16:14 ET = 05:14 SGT`
  conflict is disclosed above and in #332).
- **Holiday dates below the current audited window remain unclassified**;
  the coverage bridge answers their session questions from the served week
  while the classification refuses typed. Historical normal-week proof below
  the 2021-03-03 witness and holiday history remain disclosed in #332;
  closing evidence is a UK-scoped broker artifact establishing the missing
  earlier sessions.
The last audited Tuesday night opens on 2027-01-26 and closes on the local
Wednesday 2027-01-27. On the audited Tuesday, `is_open` answers and `session_bounds` returns the
complete running block through its Wednesday end-exclusive close. Instant
queries at and after Singapore midnight on the unaudited Wednesday refuse,
even while that returned Tuesday block is still running.
`trade_date` refuses its January 27 closing-date classification because that
date is beyond the holiday audit. The night close and later instant queries likewise refuse rather than
certify the unaudited Wednesday or next opening;
a monthly candle begun in January also refuses when it needs January 27.
A sufficiently specified UK holiday publication must extend the audited
window before those classifications or later sessions can answer. This scope
is served and reviewed monthly after current-scope activation on 2026-10-12 UTC
under the dated AGENTS.md exception; historical gaps remain #332.

## Sources

The operator UK normal-hours and holiday pages are the monitoring entry points.

### Documents

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `OANDA-UK-HOURS-2021-WAYBACK` | 2021-03-03 | <https://web.archive.org/web/20210303210448id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | Wayback `id_` replay of capture `20210303210448`, retrieved 2026-10-10 UTC; prints no Forex table | T1 | `ec5987239f2c79dd29fcfc40abe5a0d58c6e4ed446fa7dea653f1791b186cbed` |
| `OANDA-UK-HOURS-2022-WAYBACK` | 2022-05-18 | <https://web.archive.org/web/20220518092953id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | Wayback `id_` replay of capture `20220518092953`, retrieved 2026-10-10 UTC | T1 | `8dd71db7accc2a40faeb531f0c5c29db0eb289c9ef45a69bc14b75148257cbea` |
| `OANDA-UK-HOURS-2023-JUN-WAYBACK` | 2023-06-05 observation; not a cutover | <https://web.archive.org/web/20230605093523id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | capture 2023-06-05; retrieved 2026-10-11 UTC | T1 | `98ddc07cf38727b2a861fd1f48c503b1b597054cbec9d1dde4b3dde1801ffb56` |
| `OANDA-UK-HOURS-2024-WAYBACK` | 2024-02-21 | <https://web.archive.org/web/20240221005503id_/https://www.oanda.com/uk-en/trading/hours-of-operation/> | Wayback `id_` replay of capture `20240221005503`, retrieved 2026-10-10 UTC | T1 | `aab9b3032c1d53e6155009fce6a5156983c2d21a2f0bd768f1860f465b8b6a63` |
| `OANDA-UK-HOURS-HTML` | current | <https://www.oanda.com/uk-en/trading/hours-of-operation/> | captured 2026-10-10 22:36 | T1 | `60f6143dd5d678b1a34a9937aa938d2884380a33bf3542a4c72f8f03fa3607b7` |
| `OANDA-UK-HOURS-PDF` | current | <https://www.oanda.com/uk-en/trading/hours-of-operation/> | rendered 2026-10-10 (maintainer-saved page-to-PDF) | T1 | `d8a853cd621313feec96eb1ee0f45b81b7674dea2e0e6cb50b175e78347153d7` |
| `OANDA-UK-HOURS-CURRENT-2026-10-12` | current observation 2026-10-12; no cutover asserted | <https://www.oanda.com/uk-en/trading/hours-of-operation/> | retrieved 2026-10-12 00:39 UTC | T1 | `1c986aee21fdd7b76d04cabc2a8846fe00e08bb28257a27cfada828291c7e063` |
| `OANDA-UK-HOLIDAYS-CURRENT-2026-10-12` | published changes through 2026-10-30; current observation 2026-10-12 | <https://www.oanda.com/uk-en/trading/holiday-trading-hours/> | retrieved 2026-10-12 00:39 UTC | T1 | `ce7cd4c3d4db0e32ec629715ee321bdd4d48455845894bee1eb8df768d066eff` |
| `OANDA-UK-HOURS-2026-12-19` | current observation 2026-12-19 | <https://www.oanda.com/uk-en/trading/hours-of-operation/> | retrieved 2026-12-19 UTC (`reviews/2026-12-19-sweep/oanda/`) | T1 | `db1e20b8acea4599330744860e690b6835dde62585b5250da3c5674d5502c66d` |
| `OANDA-UK-HOLIDAYS-CURRENT-2026-12-19` | 2026-11-26 .. 2027-01-26 | <https://www.oanda.com/uk-en/trading/holiday-trading-hours/> | retrieved 2026-12-19 UTC (`reviews/2026-12-19-sweep/oanda/`) | T1 | `8a47caa1687c1c23d51594dbfc9e8da4a4e120c852beea17ba8144701dcbeaa9` |

Store paths: `normal-weeks/oanda-uk-hours-2026-10-10/` for the original HTML/PDF and
`oanda-uk-hours-of-operation@2024-02-21-wayback.html` historical corroboration;
`normal-weeks/oanda-current-source-audit-2026-10-12/uk-hours.html` and
`uk-holidays.html` for the fresh corroboration and current holiday audit.

## Gaps and residual risks

- **The changeover stays undated after the machine-channel witnessing
  (2026-10-16, reviewed 2026-10-17).** The first pass claimed a 2024-02-12
  boundary; retracted — the day session nests (current `08:31 - 17:19`
  inside legacy `08:30 - 17:20`), so its ticks cannot prove the current
  state. This book is **not** nested on the night leg (legacy night close
  `04:45`, current `05:14` — the current night session runs later), so a
  quote well inside 04:45–05:14 Singapore can reveal a disagreement with
  the earlier night close; the probe below dates no changeover. What stands: deep day-close-minute ticks to 17:19:45
  Singapore support the legacy day candidate on the retained February 9
  read; the 2024-02-12/13 day close minutes are wholly silent and witness nothing
  either way. The archived page-print bounds stand; the span keeps the
  sourced intersection (night close 04:45 through it, 05:14 from the
  2024-02-21 page-print bound). The unaudited holiday dates inside the
  witnessed span keep their typed refusals; they are the remaining #332
  residual here.

## Night-leg machine-channel record — 2026-10-17 UTC

The two page states close the night leg at `04:45` and `05:14` Singapore.
Independent S5 reads cover `04:44:00–05:15:00` on eleven February-2024
mornings. Each complete typed response and its request metadata is retained
under `~/Developer/oanda-feed-captures-2026-10-16/` as
`raw/validation-2026-10-17/SG-night-<morning-date>.json`, with the digest in
`SHA256SUMS.txt` and the input inventory in `MANIFEST.md`. The request's UTC
date is the preceding evening; the filename names the Singapore morning.

| Singapore morning | Candles in the requested window | Last S5 start, Singapore |
|---|---|---|
| 2024-02-06 | 77 | 05:14:00 |
| 2024-02-07 | 73 | 05:14:10 |
| 2024-02-08 | 76 | 05:14:00 |
| 2024-02-09 | 59 | 05:14:00 |
| 2024-02-12 | 0 | none |
| 2024-02-13 | 72 | 05:14:00 |
| 2024-02-14 | 102 | 05:13:50 |
| 2024-02-15 | 37 | 05:14:00 |
| 2024-02-16 | 89 | 05:14:00 |
| 2024-02-19 | 0 | none |
| 2024-02-20 | 4 | 05:00:00 |

All nine nonempty mornings have a bucket after `04:45:15`, on both flanks
of the proposed day-session changeover. They do not all end at `05:14:00`
and do not quote in every intervening S5 bucket. In particular February
7's last start is ten seconds after the candidate `05:14` close; the record
does not establish a universal five-second quote envelope. Thin or empty
samples do not prove an earlier close or a market closure.

The retained February 9 day-close observation supports the earlier day
candidate; the later nested day-session observations identify neither
state. The night quoting on both flanks therefore dates no day-session
changeover. It instead records a standing conflict with the legacy T1
page's `04:45` night close. The served intersection retains `04:45` through
the undated span, with `[04:45, 05:14]` disputed; the archived first-current
observation remains the 2024-02-21 opening-day bound. Closing condition:
a legacy-era operator artifact or desk answer resolving the night close
(#332). `MARKET-DATA` — T2, retrieved 2026-10-17 UTC.

Pre-witness history and the forward publication horizon remain explicit in #332.
