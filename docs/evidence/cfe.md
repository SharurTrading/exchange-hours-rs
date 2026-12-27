<!-- SPDX-License-Identifier: MIT-0 -->

# `cfe` — evidence

- **Kind:** `Exchange`
- **Owner module:** [`cfe.rs`](../../src/calendar/schedules/futures/us/cfe.rs)
- **Source sets:** [`US-CFE`](../schedules/sources.md#us-cfe)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-09-12 UTC)

The VIX matching schedule is sourced from January 2010. Historical morning
order-entry coverage is partial (#420). The 2018-02-25 and 2018-08-12
revisions use the conservative three- and six-second queue starts.

## Revision rows

- 2010-12-10 — T1 — Cboe SR-CFE-2010-013 — a 07:20–08:30 CT extended session is added ahead of the unchanged 08:30–15:15 RTH.
- 2011-09-26 — T1 — Cboe SR-CFE-2011-019 — the extended session start moves from 07:20 to 07:00 CT.
- 2013-10-28 — T1 — Cboe IC13-041 — the Monday–Thursday 15:30–16:15 CT session opens, with its 15:29–15:30 pre-open queue.
- 2013-11-04 — T1 — Cboe IC13-041 — the morning open moves from 07:00 to 02:00 CT.
- 2014-06-22 — T1 — Cboe RG-CFE-2014-020 — near-24-hour VX trading begins, adding the Sunday 16:15–17:00 CT pre-open.
- 2018-02-25 — T1 — Cboe RG-CFE-2018-005 — system migration: a 15:15–15:30 CT queue, 15:30–16:00 ETH, and the 16:00:03 / 16:45:03 CT queue edges.
- 2018-08-12 — T1 — Cboe C2018071603 — TAS queue commencement widens to six seconds, so the conservative edges become 16:00:06 and 16:45:06 CT.
- 2021-12-06 — T1 — Cboe C2021102603 — the current grid: RTH 08:30–15:00 CT, ETH 15:00–16:00 and 17:00–08:30, queues at 16:00:06 and 16:45:06 CT.

## Holidays

**Coverage:** 2011-11-23..2011-11-25, 2012-07-03..2012-07-04, 2012-10-29..2012-10-31, 2012-11-21..2012-11-23, 2012-12-24..2012-12-25, 2012-12-31..2013-01-01, 2013-07-03..2013-07-04, 2013-11-27..2013-11-29, 2013-12-23..2013-12-26, 2013-12-30..2014-01-02, 2014-01-20..2014-01-21, 2014-02-17..2014-02-18, 2014-04-17..2014-04-21, 2014-05-26..2014-05-27, 2014-07-03..2014-07-04, 2014-08-31..2014-09-02, 2014-11-26..2014-11-28, 2014-12-24..2015-01-02, 2015-01-18..2015-01-20, 2015-02-15..2016-01-20, 2016-02-14..2016-02-16, 2016-03-24..2016-03-28, 2016-05-29..2016-05-31, 2016-07-03..2016-07-05, 2016-09-04..2016-09-06, 2016-11-24..2016-11-25, 2016-12-23..2016-12-27, 2016-12-30..2027-12-31 (inclusive trade dates). Tier: T1 throughout.

One table serves the `cfe` venue and the `cfe_vix` key: Cboe publishes one holiday schedule for all CFE futures, and VIX futures are the only family the crate routes to the venue, so the venue intersection is that one family's own table.

Four document families key the windows. The **rules page** — the operator's own `CFE Holiday Schedule` page on `cfe.cboe.com/about-cfe/holiday-calendar`, read through Wayback `id_` captures — prints the complete holiday calendar for the years it shows (2017, then 2018 and 2019, then 2019 and 2020) and the per-holiday-type hours tables in session language; it keys the 2017 rows without a controlling circular and the 2018 New Year pair. The dated 2017 Independence Day, Memorial Day and Thanksgiving circulars control the rows they specify. The **per-holiday notices** under `cdn.cboe.com/resources/schedule_update/<publication year>/` state each 2018-2025 holiday's session instants and the observed-day arrangements, and key every other row of those years; the 2026 and 2027 rows key on the operator's own Cboe US-futures hours page and its CSV twin, which print the full year's two-column holiday table (`CBOE-HOURS-USFUT-2026` retrieved 2026-09-12, `CBOE-HOURS-USFUT-2027` retrieved 2026-11-03 UTC). The third family — **recovered 2026-10-06 UTC** in the below-window sweep recorded under `holidays/raw/cfe-2010-2026/` in the research store — is the operator's own pre-2017 material: the CBOE Holdings holiday press releases of 2014-2017 (each printing a `CBOE, C2 and CFE Trading Schedule` table on the operator's own `ir.cboe.com` news directory, read through Wayback `id_` replays) and the CFE information circulars IC15-011, IC15-023, IC15-028 and IC15-039 of the archived `CFEinfocirc` series, which state the 2014 Christmas and 2015 arrangements in the operators' own session language. The document ids record which: `CBOE-SU-<holiday year>-<HOLIDAY>` for a per-holiday notice, `cfe-holiday-calendar @<capture instant>` for a rules-page capture, `CBOE-PR-<holiday year>-<HOLIDAY>` for a press release, and `CFE-IC<issue year>-<number>` for an information circular. A notice's id year is the **holiday year the notice governs**, not the year of the directory it is served from: Cboe files each New Year's and MLK notice under the *previous* year, so the notices governing 2025-01-01 and 2025-01-20 are served from `schedule_update/2024/` and the ones governing 2026-01-01 and 2026-01-19 from `schedule_update/2025/`.

**Shapes that repeat across the windows.** The Monday/Thursday and mid-week floating holidays keep the overnight leg running to 10:30 CT with no regular session (`early close 10:30`), in 2015 and 2017–2026 — the rules page's Monday-holiday chart, the 2015 releases and circulars, and each year's notice or hours-page row agree. Good Friday is a closure in 2017, 2018, 2019, 2020, 2022, 2024, 2025 and 2027 — each stated outright by its own document — and an early close at the regular open in 2021, 2023, 2026 — the overnight leg stops at 8:30 a.m., Regular `None`; the 2015-04-03 08:15 CT halt ends the first extended interval of the 2015-04-06 trade date. New Year's Day and Christmas falling Monday-Thursday print no holiday-day session at all and reopen at 17:00 CT on the holiday, so the trade date is `Closed` and the prior-evening leg is deleted with it. The Independence Day and Christmas eves close at 12:15 CT where the year's document says so (2014-12-24, 2015-12-24, 2019-07-03, 2023-07-03, 2024-07-03, and the December eves of 2018, 2019, 2020 and 2024) and trade normally where it does not (2018-07-03, whose notice's holiday leg opens 5:00 p.m. Tuesday, and 2022-12-23, whose notice prints the normal 3:00/4:00 PM closes). Juneteenth enters the observed set in 2022; the operator's own notice states CFE traded unadjusted hours in 2021.

**The pre-migration next-day legs (2014-2018-02-24).** On the 2014-06-22 grid the next business day's session begins 15:30 CT the previous afternoon, but every pre-migration holiday chart and notice prints the day-after column as beginning **5:00 p.m. on the holiday itself** — the rules page's Monday chart prints the Tuesday leg `5:00 p.m. (Monday) to 8:30 a.m.`, the Thanksgiving chart prints the Friday leg `5:00 p.m. (Thursday) to 8:30 a.m.`, and the 2014 release prints the 12/26 leg `5:00 p.m. CT on Thur, 12/25 to 8:30 a.m. CT on Fri, 12/26` — so the holiday's own 15:30-17:00 stretch did not trade. The scalar adjustments use `LateOpen` to move the next business day’s first open. The 2015 Memorial Day and Labor Day, the 2017 Memorial Day and Independence Day, and the 2015–2017 Thanksgiving circulars place both matching legs and their order-entry windows on the next business day, so those pairs use a closed holiday trade date and a full replacement. After the 2018-02-25 migration the native evening open is 17:00 CT; the 2018-01-16 and 2018-02-20 rows are the last ones keyed to the old grid's notices.

**Unaudited spans.** Trade dates below the first window (2010-01-01 through
2011-11-22) and dates between the windows remain unaudited. Within those
spans, the sourced normal week can answer session questions under #296. The
holiday layer has no audited verdict, and holiday classification in the
below-first span returns a typed coverage error. [#420](https://github.com/SharurTrading/exchange-hours-rs/issues/420)
tracks finding operator evidence for the remaining historical spans.

**Recovered CFE circulars, 2026-12-11 UTC.** The operator's document CDN
supplied twelve original information circulars. IC15-004 and IC16-001
supersede the scalar rows previously derived from the shorter issuer releases.
Nine Monday-holiday circulars assign both matching legs to the next Tuesday
and allow new orders through the Monday halt and pre-open. The crate's
order-entry phase describes new order admission. Quote admission differs at
the 16:15 CT transition without interrupting order admission. The 2016 Good
Friday and the 2016–2017 year-end circulars separately specify their closures
and reopening times. The bytes are in
`holidays/raw/cfe-2015-2017-circulars-2026-12-11/` in the evidence store.
The 2017 rules-page calendar covers the full year, and the recovered New
Year's Day, MLK Day and Presidents' Day circulars now supply each omitted
early-2017 arrangement.

**Earlier circulars, retrieved 2026-12-11 UTC.** The operator CDN supplies
the original notices for the holiday windows below. The exact files and
SHA-256 digests are recorded in `holidays/raw/cfe-2011-2014-circulars-2026-12-11/` in the evidence store.
Dates outside these notices’ audited windows still require operator evidence
under [#420](https://github.com/SharurTrading/exchange-hours-rs/issues/420).

### 2011

IC11-69 states normal trading on Wednesday, November 23, and the Thanksgiving
closure and Friday VX close.

| Trade date | Kind | Published Chicago time | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2011-11-24 | closed | CFE closed for Thanksgiving. | `CFE-IC11-69` | T1 | The closure removes the holiday trade date and any session that would lead into it. |
| 2011-11-25 | early close | VX matching closes at 12:15 CT. | `CFE-IC11-69` | T1 | The VX market closes at the published time. The earlier TAS or other product cutoffs have a separate scope. |

### 2012

**Rule 418 closures, verified 2026-12-27 UTC (#420).** The
[2012 CFE information circular index](https://www.cboe.com/markets/us/futures/regulation/circulars/cfe/general/2012/)
links the October 29 and 30 closure notices and the resumption notice.
Both closures cover the whole market. IC12-064 states that CFE
“will resume trading on Wednesday, October 31, 2012”. It specifies no
special opening or closing time. The standing VX schedule (SR-CFE-2011-019
and IC11-53) supplies the 07:00–08:30 extended and 08:30–15:15 regular
sessions in Chicago time. Wednesday therefore has no holiday row.
Trading and the local civil date coincide on this grid. The three-day
window leaves the surrounding unaudited dates unchanged. The original
PDFs are in `reviews/2026-12-27-sweep/cfe/`.

IC12-45, IC12-067 and IC12-075 state the Independence Day, Thanksgiving,
Christmas and New Year arrangements. IC12-067 expressly retains normal
November 21 hours and IC12-075 expressly retains normal December 31 hours.
The July notice identifies July 5 as the next regular session in its reporting
instructions without a full session grid.

| Trade date | Kind | Published Chicago time | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2012-07-03 | early close | VX matching closes at 12:15 CT. | `CFE-IC12-45` | T1 | The VX market closes at the published time. The earlier TAS or other product cutoffs have a separate scope. |
| 2012-07-04 | closed | CFE closed for Independence Day. | `CFE-IC12-45` | T1 | The closure removes the holiday trade date and any session that would lead into it. |
| 2012-10-29 | closed | `closed for trading on October 29, 2012` | `CFE-IC12-062` | T1 | Rule 418 suspends the Monday session. |
| 2012-10-30 | closed | `remain CLOSED for trading on Tuesday, October 30, 2012` | `CFE-IC12-063` | T1 | The suspension continues on Tuesday. |
| 2012-11-22 | closed | CFE closed for Thanksgiving. | `CFE-IC12-067` | T1 | The closure removes the holiday trade date and any session that would lead into it. |
| 2012-11-23 | early close | VX matching closes at 12:15 CT. | `CFE-IC12-067` | T1 | The VX market closes at the published time. The earlier TAS or other product cutoffs have a separate scope. |
| 2012-12-24 | early close | VX matching closes at 12:15 CT. | `CFE-IC12-075` | T1 | The VX market closes at the published time. The earlier TAS or other product cutoffs have a separate scope. |
| 2012-12-25 | closed | CFE closed for Christmas. | `CFE-IC12-075` | T1 | The closure removes the holiday trade date and any session that would lead into it. |

### 2013

IC13-048 assigns the Wednesday afternoon and Thursday Thanksgiving matching
to Friday, November 29. Its table’s `November 28, 2103` is a transposed year
resolved by the notice date, heading, clearing statement and contiguous
November 27–29 table. IC13-053 gives both year-end phase charts. Its December
31 submission row prints December 24 after the overnight halt, and a reporting
paragraph prints January 1, 2013. The dated headings, weekdays and consecutive
December 30–January 2 rows identify December 31, 2013 and January 1, 2014.

| Trade date | Kind | Published Chicago time | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2013-01-01 | closed | CFE closed for New Year’s Day. | `CFE-IC12-075` | T1 | The closure removes the holiday trade date and any session that would lead into it. |
| 2013-07-03 | early close | VX matching closes at 12:15 CT. | `CFE-IC13-023` | T1 | The VX market closes at the published time. The earlier TAS or other product cutoffs have a separate scope. |
| 2013-07-04 | closed | CFE closed for Independence Day. | `CFE-IC13-023` | T1 | The closure removes the holiday trade date and any session that would lead into it. |
| 2013-11-28 | closed | The holiday is part of the next business day. | `CFE-IC13-048` | T1 | Any matching on the holiday civil date uses the next business day’s replacement blocks. |
| 2013-11-29 | replacement blocks | Wed 15:29–15:30 order entry, 15:30–16:15 ETH, then order entry through Thu 02:00. Thu 02:00–10:30 ETH, then order entry through Fri 02:00. Fri 02:00–08:30 ETH and 08:30–12:15 RTH. | `CFE-IC13-048` | T1 | The Wednesday and holiday matching legs are part of Friday’s business day. Quotes join queued orders at the 01:15 transition before each morning open. |
| 2013-12-24 | replacement blocks | Mon 15:29–15:30 order entry and 15:30–16:15 ETH, then order entry through Tue 02:00. Tue 02:00–08:30 ETH and 08:30–12:15 RTH. | `CFE-IC13-053` | T1 | The order-admitting halt and pre-open run consecutively. No 15:30 leg opens for Christmas. |
| 2013-12-25 | closed | CFE closed for Christmas. | `CFE-IC13-053` | T1 | The closure removes the holiday trade date and any session that would lead into it. |
| 2013-12-26 | replacement blocks | Thu 01:15–02:00 order entry, 02:00–08:30 ETH and 08:30–15:15 RTH. | `CFE-IC13-053` | T1 | The chart and closure paragraph exclude the prior Wednesday afternoon session. |
| 2013-12-31 | replacement blocks | Mon 15:29–15:30 order entry and 15:30–16:15 ETH, then order entry through Tue 02:00. Tue 02:00–08:30 ETH and 08:30–15:15 RTH. | `CFE-IC13-053` | T1 | The complete submission chart gives the overnight order-admitting halt. No 15:30 leg opens for New Year’s Day. |

### 2014

IC14-003, IC14-010 and IC14-029 use the pre-June morning grid. IC13-041
establishes the normal 01:15 CT pre-open and the 02:00 matching start after the
second extended-hours rollout. The morning reopening after Good Friday uses
those standing phases and the 02:00 CT reopening explicitly stated in IC14-025.
The July notice states the VX close and full Friday closure. The Labor Day and
Thanksgiving circulars use the June grid and assign both matching legs to the
next business day. IC14-074 and IC14-075 agree with the December 16 issuer
release on the VX matching hours and supply the 16:15 pre-opens. IC14-074’s
isolated `December 24, 2015` table cell is resolved by the December 2014 issue
date, the December 24, 2014 heading and the Wednesday–Friday dates alongside it.
Conditional early cancellations or submissions and occasional maintenance
have no fixed interval in these notices. The replacement blocks use the
published order-acceptance boundaries, combining adjacent intervals when
permission to submit new orders continues through the transition.

| Trade date | Kind | Published Chicago time | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2014-01-01 | closed | CFE closed for New Year’s Day. | `CFE-IC13-053` | T1 | The closure removes the holiday trade date and any session that would lead into it. |
| 2014-01-02 | replacement blocks | Thu 01:15–02:00 order entry, 02:00–08:30 ETH and 08:30–15:15 RTH. | `CFE-IC13-053` | T1 | The chart and closure paragraph exclude the prior Wednesday afternoon session. |
| 2014-01-20 | closed | The holiday is part of the next business day. | `CFE-IC14-003` | T1 | Any matching on the holiday civil date uses the next business day’s replacement blocks. |
| 2014-01-21 | replacement blocks | Mon 01:15–02:00 order entry, 02:00–10:30 ETH, and order entry from 10:30 through Tue 02:00. Tue 02:00–08:30 ETH and 08:30–15:15 RTH. | `CFE-IC14-003` | T1 | The holiday circular assigns Monday to Tuesday and permits orders until the 01:15 pre-open, which continues order admission under IC13-041. |
| 2014-02-17 | closed | The holiday is part of the next business day. | `CFE-IC14-010` | T1 | Any matching on the holiday civil date uses the next business day’s replacement blocks. |
| 2014-02-18 | replacement blocks | Mon 01:15–02:00 order entry, 02:00–10:30 ETH, and order entry from 10:30 through Tue 02:00. Tue 02:00–08:30 ETH and 08:30–15:15 RTH. | `CFE-IC14-010` | T1 | The holiday circular assigns Monday to Tuesday and permits orders until the 01:15 pre-open, which continues order admission under IC13-041. |
| 2014-04-18 | closed | CFE closed for Good Friday. | `CFE-IC14-025` | T1 | The closure removes the holiday trade date and any session that would lead into it. |
| 2014-04-21 | replacement blocks | Mon 01:15–02:00 order entry, 02:00–08:30 ETH and 08:30–15:15 RTH. | `CFE-IC14-025` | T1 | IC14-025 fixes the 02:00 reopen after the Friday closure. IC13-041 supplies the published morning pre-open and normal matching phases. |
| 2014-05-26 | closed | The holiday is part of the next business day. | `CFE-IC14-029` | T1 | Any matching on the holiday civil date uses the next business day’s replacement blocks. |
| 2014-05-27 | replacement blocks | Mon 01:15–02:00 order entry, 02:00–10:30 ETH, and order entry from 10:30 through Tue 02:00. Tue 02:00–08:30 ETH and 08:30–15:15 RTH. | `CFE-IC14-029` | T1 | The holiday circular assigns Monday to Tuesday and permits orders until the 01:15 pre-open, which continues order admission under IC13-041. |
| 2014-07-03 | early close | VX matching closes at 12:15 CT. | `CFE-IC14-037` | T1 | The VX market closes at the published time. The earlier TAS or other product cutoffs have a separate scope. |
| 2014-07-04 | closed | CFE closed for Independence Day. | `CFE-IC14-037` | T1 | The closure removes the holiday trade date and any session that would lead into it. |
| 2014-09-01 | closed | The holiday is part of the next business day. | `CFE-IC14-046` | T1 | Any matching on the holiday civil date uses the next business day’s replacement blocks. |
| 2014-09-02 | replacement blocks | Sun 16:15–17:00 order entry and Sun 17:00–Mon 10:30 ETH. Mon 10:30–17:00 order entry and Mon 17:00–Tue 08:30 ETH, then Tue 08:30–15:15 RTH. | `CFE-IC14-046` | T1 | The clearing footnote assigns the holiday trading session to Tuesday. The order-admitting halt and pre-open join at 16:15. |
| 2014-11-27 | closed | The holiday is part of the next business day. | `CFE-IC14-065` | T1 | Any matching on the holiday civil date uses the next business day’s replacement blocks. |
| 2014-11-28 | replacement blocks | Wed 15:29–15:30 order entry and Wed 15:30–Thu 10:30 ETH. Thu 10:30–17:00 order entry and Thu 17:00–Fri 08:30 ETH, then Fri 08:30–12:15 RTH. | `CFE-IC14-065` | T1 | The house holiday trading session clears Friday. The order-admitting halt and pre-open join at 16:15. |
| 2014-12-24 | early close | VX matching closes at 12:15 CT. | `CFE-IC14-074` | T1 | The VX market closes at the published time. The earlier TAS or other product cutoffs have a separate scope. |
| 2014-12-25 | closed | No separate VX business day. Matching resumes at 17:00 CT for December 26. | `CFE-IC14-074` | T1 | The evening matching session and its pre-open belong to the following trade date. |
| 2014-12-26 | replacement blocks | Thu 16:15–17:00 order entry and Thu 17:00–Fri 08:30 ETH, then Fri 08:30–15:15 RTH. | `CFE-IC14-074` | T1 | The exchange circular supplies the pre-open in addition to the matching times in the issuer release. |

### 2015

The February-through-January window combines the archived Cboe press releases with their CFE circulars. The original January MLK Day and February Presidents’ Day circulars now supply both sets of exact phases.

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2015-01-01 | closed | No separate VX business day. Matching resumes at 17:00 CT for January 2. | `CFE-IC14-075` | T1 | The evening matching session and its pre-open belong to the following trade date. |
| 2015-01-02 | replacement blocks | Thu 16:15–17:00 order entry and Thu 17:00–Fri 08:30 ETH, then Fri 08:30–15:15 RTH. | `CFE-IC14-075` | T1 | The exchange circular supplies the pre-open in addition to the matching times in the issuer release. |
| 2015-01-19 | closed | Holiday session is part of the next Business Day | `CFE-IC15-001` | T1 | The clearing footnote assigns the holiday trading session to the following Tuesday. |
| 2015-01-20 | replacement blocks | Sun 16:15–17:00 order entry and Sun 17:00–Mon 10:30 ETH; Mon 10:30–17:00 order entry, Mon 17:00–Tue 08:30 ETH, Tue 08:30–15:15 RTH (CT) | `CFE-IC15-001` | T1 | The submission table permits orders during the Monday halt and pre-open, and the hours table assigns both matching legs to the Tuesday business day. |
| 2015-02-16 | closed | Holiday session is part of the next Business Day | `CFE-IC15-004` | T1 | The clearing footnote assigns the holiday trading session to the following Tuesday. |
| 2015-02-17 | replacement blocks | Sun 16:15–17:00 order entry and Sun 17:00–Mon 10:30 ETH; Mon 10:30–17:00 order entry, Mon 17:00–Tue 08:30 ETH, Tue 08:30–15:15 RTH (CT) | `CFE-IC15-004` | T1 | The submission table permits orders during the Monday halt and pre-open, and the hours table assigns both matching legs to the Tuesday business day. |
| 2015-04-03 | closed | VX holiday session clears on Monday, April 6 | `CFE-IC15-011` | T1 | `CBOE-PR-2015-GOOD-FRIDAY` assigns the holiday trading outright to Monday, April 6. |
| 2015-04-06 | replacement blocks | Thu 15:29–15:30 queue and Thu 15:30–Fri 08:15 ETH; Sun 16:15–17:00 queue, Sun 17:00–Mon 08:30 ETH, Mon 08:30–15:15 RTH (CT) | `CFE-IC15-011` | T1 | The VX submission table specifies Friday's close, Sunday's queue and resumption, and Monday's regular session. The first interval starts at the ordinary weekday 15:30 CT matching open and retains the 15:29 CT queue from IC13-041. Only cancels may have been accepted between Friday’s close and Sunday’s queue. |
| 2015-05-25 | closed | Holiday session is part of the next Business Day | `CFE-IC15-023` | T1 | The circular’s footnote excludes a separate holiday trade date. |
| 2015-05-26 | replacement blocks | Sun 16:15–17:00 queue and Sun 17:00–Mon 10:30 ETH; Mon 10:30–17:00 queue, Mon 17:00–Tue 08:30 ETH, Tue 08:30–15:15 RTH (CT) | `CFE-IC15-023` | T1 | The submission table permits orders throughout the holiday halt and pre-open. The next day retains its 08:30–15:15 RTH. |
| 2015-07-03 | closed | `CBOE Futures Exchange, LLC (CFE) will be closed for trading in all products in observance of the Independence Day holiday on Friday, July 3, 2015.` — `Trading on CFE will close at 3:15 p.m. (Chicago time) on Thursday, July 2, 2015.` and `CFE will have a normal trading schedule on Sunday, July 5, 2015 when CFE reopens following the holiday.` | `CFE-IC15-028` | T1 | Cboe event date 2015-07-03; the circular states the closure outright, the Thursday 15:15 close, and the normal Sunday reopen — so the Thursday-evening wrap is deleted with the closed Friday. The operator's release of 2015-06-24 (`CBOE-PR-2015-INDEPENDENCE`) states the same three cells |
| 2015-09-07 | closed | Holiday session is part of the next Business Day | `CFE-IC15-039` | T1 | The circular’s footnote excludes a separate holiday trade date. |
| 2015-09-08 | replacement blocks | Sun 16:15–17:00 queue and Sun 17:00–Mon 10:30 ETH; Mon 10:30–17:00 queue, Mon 17:00–Tue 08:30 ETH, Tue 08:30–15:15 RTH (CT) | `CFE-IC15-039` | T1 | The submission table permits orders throughout the holiday halt and pre-open. The next day retains its 08:30–15:15 RTH. |
| 2015-11-26 | closed | No separate Thursday trade date | `CBOE-CFEIC15-053` | T1 | The circular’s calendar and clearing footnote assign holiday trading to Friday, November 27, 2015. |
| 2015-11-27 | replacement blocks | Wed 15:30–Thu 10:30 ETH; Thu 17:00–Fri 08:30 ETH; Fri 08:30–12:15 RTH (CT) | `CBOE-CFEIC15-053` | T1 | Wednesday pre-open runs 15:29–15:30 CT. Thursday accepts orders throughout the 10:30–16:15 halt and the 16:15–17:00 pre-open. The 2014 date in the Thursday submission row’s parenthetical is a carryover: the dated table, clearing footnote, Friday’s own submission row and `CBOE-PR-2015-THANKSGIVING` all identify November 27, 2015. |
| 2015-12-24 | early close | `12:15 p.m. CT – Early close for VX futures and all other CFE products*` — `Trading in VX and VXT futures closed from 12:15 p.m. CT on Thursday, 12/24 until 5:00 p.m. CT on Sunday, 12/27` | `CBOE-PR-2015-CHRISTMAS-NEW-YEAR` | T1 | Cboe event date 2015-12-24; the 12:15 cell is the VX row (12:12 is VXT's), so the leg that opened 15:30 CT on 2015-12-23 stops there |
| 2015-12-25 | closed | `Closed` (the release's December 25 column); trading `resumes at 5:00 p.m. CT (VX & VXT futures)*` `*Trading for business day, 12/28/15` | `CBOE-PR-2015-CHRISTMAS-NEW-YEAR` | T1 | Cboe event date 2015-12-25; no holiday-day session is printed and the first open is the printed Sunday 17:00 CT resume, so the trade date is deleted and its prior-evening wrap with it |

The separately recovered January MLK Day circular opens a narrow coverage window. The February-through-January window and its sourced rows remain covered.

### 2016

The 2016 circulars establish full holiday phases on the covered dates. The earlier issuer release corroborates the MLK Day matching boundaries, and the original circular supplies its order-entry phases and Tuesday assignment.

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2016-01-01 | closed | `Closed` (the release's January 1 column) with the CFE New Year row printing `Trading in VX and VXT futures closed from 3:15 p.m. CT on Thursday, 12/31 until 5:00 p.m. CT on Sunday, 1/3` | `CBOE-PR-2015-CHRISTMAS-NEW-YEAR` | T1 | Cboe event date 2016-01-01; no holiday-day session is printed, the 2015-12-31 evening wrap is deleted by the printed closure, and the Sunday 17:00 CT resume opens trade date 2016-01-04 |
| 2016-01-18 | closed | Holiday session is part of the next Business Day | `CFE-IC16-001` | T1 | The clearing footnote assigns the holiday trading session to the following Tuesday. |
| 2016-01-19 | replacement blocks | Sun 16:15–17:00 order entry and Sun 17:00–Mon 10:30 ETH; Mon 10:30–17:00 order entry, Mon 17:00–Tue 08:30 ETH, Tue 08:30–15:15 RTH (CT) | `CFE-IC16-001` | T1 | The submission table permits orders during the Monday halt and pre-open, and the hours table assigns both matching legs to the Tuesday business day. |
| 2016-02-15 | closed | Holiday session is part of the next Business Day | `CFE-IC16-005` | T1 | The clearing footnote assigns the holiday trading session to the following Tuesday. |
| 2016-02-16 | replacement blocks | Sun 16:15–17:00 order entry and Sun 17:00–Mon 10:30 ETH; Mon 10:30–17:00 order entry, Mon 17:00–Tue 08:30 ETH, Tue 08:30–15:15 RTH (CT) | `CFE-IC16-005` | T1 | The submission table permits orders during the Monday halt and pre-open, and the hours table assigns both matching legs to the Tuesday business day. |
| 2016-03-25 | closed | Trading will be closed for all CFE products on Friday, March 25, 2016 | `CFE-IC16-008` | T1 | Thursday ends at 15:15 CT. The circular states the next matching open at 17:00 CT on Sunday, March 27. |
| 2016-05-30 | closed | Holiday session is part of the next Business Day | `CFE-IC16-018` | T1 | The clearing footnote assigns the holiday trading session to the following Tuesday. |
| 2016-05-31 | replacement blocks | Sun 16:15–17:00 order entry and Sun 17:00–Mon 10:30 ETH; Mon 10:30–17:00 order entry, Mon 17:00–Tue 08:30 ETH, Tue 08:30–15:15 RTH (CT) | `CFE-IC16-018` | T1 | The submission table permits orders during the Monday halt and pre-open, and the hours table assigns both matching legs to the Tuesday business day. |
| 2016-07-04 | closed | Holiday session is part of the next Business Day | `CFE-IC16-022` | T1 | The clearing footnote assigns the holiday trading session to the following Tuesday. |
| 2016-07-05 | replacement blocks | Sun 16:15–17:00 order entry and Sun 17:00–Mon 10:30 ETH; Mon 10:30–17:00 order entry, Mon 17:00–Tue 08:30 ETH, Tue 08:30–15:15 RTH (CT) | `CFE-IC16-022` | T1 | The submission table permits orders during the Monday halt and pre-open, and the hours table assigns both matching legs to the Tuesday business day. |
| 2016-09-05 | closed | Holiday session is part of the next Business Day | `CFE-IC16-029` | T1 | The clearing footnote assigns the holiday trading session to the following Tuesday. |
| 2016-09-06 | replacement blocks | Sun 16:15–17:00 order entry and Sun 17:00–Mon 10:30 ETH; Mon 10:30–17:00 order entry, Mon 17:00–Tue 08:30 ETH, Tue 08:30–15:15 RTH (CT) | `CFE-IC16-029` | T1 | The submission table permits orders during the Monday halt and pre-open, and the hours table assigns both matching legs to the Tuesday business day. |
| 2016-11-24 | closed | No separate Thursday trade date | `CBOE-CFEIC16-041` | T1 | The holiday session is part of the next business day, Friday, November 25. |
| 2016-11-25 | replacement blocks | Wed 15:30–Thu 10:30 ETH; Thu 17:00–Fri 08:30 ETH; Fri 08:30–12:15 RTH (CT) | `CBOE-CFEIC16-041` | T1 | Wednesday pre-open is 15:29–15:30 CT. Thursday accepts orders throughout its 10:30–16:15 halt and 16:15–17:00 pre-open. This two-trade-date window covers Thanksgiving only. |
| 2016-12-26 | closed | CFE reopens at 17:00 CT after the holiday | `CFE-IC16-043` | T1 | The Friday close through the Monday pre-open leaves no separate Monday trade date. |
| 2016-12-27 | replacement blocks | Mon 16:15–17:00 order entry, Mon 17:00–Tue 08:30 ETH, Tue 08:30–15:15 RTH (CT) | `CFE-IC16-043` | T1 | The circular states the Monday queue and matching reopen, and Tuesday’s own day session is normal under the standing grid. |

### 2017

The operator's CFE Holiday Schedule captures from April 10, June 26,
November 13 and December 29, 2017 all list the same nine 2017 holidays.
The April and June hours tables print different July 3 extended opens:
17:00 in April and 15:30 in June. Both give a July 4 halt of 10:30 CT.
Dated circular IC17-022 supplies the July 3 schedule. The December 2019
capture documents 2019 and 2020.

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2017-01-02 | closed | CFE reopens at 17:00 CT after the holiday | `CFE-IC16-045` | T1 | The Friday close through the Monday pre-open leaves no separate Monday trade date. |
| 2017-01-03 | replacement blocks | Mon 16:15–17:00 order entry, Mon 17:00–Tue 08:30 ETH, Tue 08:30–15:15 RTH (CT) | `CFE-IC16-045` | T1 | The circular states the Monday queue and matching reopen, and Tuesday’s own day session is normal under the standing grid. |
| 2017-01-16 | closed | Holiday session is part of the next Business Day | `CFE-IC17-001` | T1 | The clearing footnote assigns the holiday trading session to the following Tuesday. |
| 2017-01-17 | replacement blocks | Sun 16:15–17:00 order entry and Sun 17:00–Mon 10:30 ETH; Mon 10:30–17:00 order entry, Mon 17:00–Tue 08:30 ETH, Tue 08:30–15:15 RTH (CT) | `CFE-IC17-001` | T1 | The submission table permits orders during the Monday halt and pre-open, and the hours table assigns both matching legs to the Tuesday business day. |
| 2017-02-20 | closed | Holiday session is part of the next Business Day | `CFE-IC17-004` | T1 | The clearing footnote assigns the holiday trading session to the following Tuesday. |
| 2017-02-21 | replacement blocks | Sun 16:15–17:00 order entry and Sun 17:00–Mon 10:30 ETH; Mon 10:30–17:00 order entry, Mon 17:00–Tue 08:30 ETH, Tue 08:30–15:15 RTH (CT) | `CFE-IC17-004` | T1 | The submission table permits orders during the Monday halt and pre-open, and the hours table assigns both matching legs to the Tuesday business day. |
| 2017-04-14 | closed | `If the holiday is on a Friday: New Year's Day, Good Friday, Independence Day and Christmas — Extended None / Regular None` | `cfe-holiday-calendar @2017-04-10T21:04:29Z` | T1 | The 2017 calendar names `Good Friday – Friday, April 14`; the Friday chart prints no session at all for the day, so the Thursday-evening leg is deleted with it |
| 2017-05-29 | closed | No separate Memorial Day trade date | `CBOE-CFEIC17-020` | T1 | The notice assigns the holiday session to Tuesday. |
| 2017-05-30 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH (CT) | `CBOE-CFEIC17-020` | T1 | Sunday pre-open is 16:15–17:00 CT. Monday accepts new orders throughout the 10:30–16:15 halt and 16:15–17:00 pre-open, so the adjacent states form one order-entry block. The circular assigns each matching interval to Tuesday. |
| 2017-07-03 | early close | `Trading in all CFE products will close at 12:15 p.m. on Monday, July 3, 2017.` — 12:15 CT | `CFE-IC17-022` | T1 | circular dated June 16, 2017, first schedule paragraph, in session language; the rules page's `typically close at 12:15 p.m. on July 3` default is this year's controlling statement |
| 2017-07-04 | closed | Holiday session is part of the next Business Day | `CFE-IC17-022` | T1 | The circular’s footnote excludes a separate holiday trade date. |
| 2017-07-05 | replacement blocks | Mon 15:29–15:30 queue and Mon 15:30–Tue 10:30 ETH; Tue 10:30–17:00 queue, Tue 17:00–Wed 08:30 ETH, Wed 08:30–15:15 RTH (CT) | `CFE-IC17-022` | T1 | The submission table permits orders throughout the holiday halt and pre-open. The next day retains its 08:30–15:15 RTH. |
| 2017-09-04 | closed | Holiday session is part of the next Business Day | `CBOE-CFEIC17-030` | T1 | Footnote 1 excludes a separate Labor Day trade date. |
| 2017-09-05 | replacement blocks | Sun 16:15–17:00 queue and Sun 17:00–Mon 10:30 ETH; Mon 10:30–17:00 queue, Mon 17:00–Tue 08:30 ETH, Tue 08:30–15:15 RTH (CT) | `CBOE-CFEIC17-030` | T1 | The submission table permits orders throughout the holiday halt and pre-open. |
| 2017-11-23 | closed | No separate Thursday trade date | `CBOE-CFEIC17-045` | T1 | The circular assigns the holiday trading session to Friday. |
| 2017-11-24 | replacement blocks | Wed 15:30–Thu 10:30 ETH; Thu 17:00–Fri 08:30 ETH; Fri 08:30–12:15 RTH (CT) | `CBOE-CFEIC17-045` | T1 | Wednesday pre-open runs 15:29–15:30 CT. Thursday accepts orders throughout the 10:30–16:15 halt and the 16:15–17:00 pre-open. The circular calls Wednesday’s day session normal and expressly includes the Wednesday 15:30 ETH opening in Friday’s trade date. |
| 2017-12-25 | closed | `If New Years Day or Christmas is on a Monday - Thursday: Extended 5:00 p.m. (on holiday) to 8:30 a.m. (day after holiday) / Regular 8:30 a.m. to 3:15 p.m. (day after holiday)` | `cfe-holiday-calendar @2017-11-13T01:40:35Z` | T1 | The 2017 calendar names `Christmas Day – Monday, December 25`; the chart prints no holiday-day session and the first block opens 17:00 CT on the holiday itself, so the trade date is deleted and the Sunday-evening leg with it. December 24 2017 was a Sunday, so the `typically 12:15` Christmas-Eve default has no session to shorten |
| 2017-12-26 | late open | `If New Years Day or Christmas is on a Monday - Thursday … 5:00 p.m. (on holiday) to 8:30 a.m. (day after holiday)` | `cfe-holiday-calendar @2017-11-13T01:40:35Z` | T1 | The same chart's day-after column prints the leg beginning 5:00 p.m. CT on the holiday, so the day's first open moves from 15:30 CT to 17:00 CT |

**The 2017-07-03 withholding closed 2026-10-10 UTC.** The controlling circular the old closing condition named — a 2017 CFE holiday circular — surfaced as **CFEIC17-022, "Modified Trading Hours for Independence Day Holiday", dated June 16, 2017**. The channel it came through is not the one the earlier hunts swept: `cfecirculars.com` proved dead (NXDOMAIN, zero Wayback captures under every match type, zero Common Crawl captures), but the operator's own circulars index on `cfe.cboe.com` survives in the Wayback Machine, and its capture of 2017-08-20T09:31:45Z names `CFEIC17-022 Modified Trading Hours for Independence Day Holiday` with its June 16 date and links `/publish/CFEinfocirc/CFEIC17-022.pdf`. The Wayback Machine holds no capture of the PDF; Common Crawl's **CC-MAIN-2017-34** crawled it on 2017-08-18T16:16:38Z, and the record — fetched from `data.commoncrawl.org` by range request and decompressed, with the origin server's own `Last-Modified: Fri, 16 Jun 2017 18:29:48 GMT` — states, in session language: `Modified Trading Schedule for Monday, July 3, 2017: Trading in all CFE products will close at 12:15 p.m. on Monday, July 3, 2017.` So the rules page's `typically close at 12:15 p.m. on July 3` default was the year's actual arrangement, and 2017-07-03 ships the 12:15 CT early close as CFEIC17-022's own row. The same circular's chart corroborates the two rows beside it — the Tuesday July 4 holiday session (extended `3:30 p.m. (Monday) to 10:30 a.m.`, regular `None`) and the July 5 column (regular `8:30 a.m. to 3:15 p.m.` after a `5:00 p.m. (Tuesday)` open) — whose rows stay keyed to the rules page. The circular's TAS end (12:13 p.m.) and block-trade and ECRP reporting deadlines are trade-type restrictions and reporting windows, not session boundaries (LAW-SESSION-NOT-EXPIRY), and key nothing. Artifacts: store `holidays/raw/cfe-ic17-022/`.

### 2018

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2018-01-01 | closed | `If New Years Day or Christmas is on a Monday - Thursday: Extended 5:00 p.m. (on holiday) to 8:30 a.m. (day after holiday)` | `cfe-holiday-calendar @2017-12-29T07:06:24Z` | T1 | The page's `2018 Exchange Holiday Calendar` names `New Year's Day – Monday, January 1`; the Monday-Thursday chart prints no holiday-day session, so the trade date is deleted and the Sunday-evening leg with it |
| 2018-01-02 | late open | `If New Years Day or Christmas is on a Monday - Thursday … 5:00 p.m. (on holiday) to 8:30 a.m. (day after holiday)` | `cfe-holiday-calendar @2017-12-29T07:06:24Z` | T1 | The same chart's day-after column prints the leg beginning 5:00 p.m. CT on the holiday, so the day's first open moves from 15:30 CT to 17:00 CT — the last day-after row keyed to the rules page |
| 2018-01-15 | closed | No separate holiday trade date | `CBOE-SU-2018-MLK` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2018-01-16 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH (CT) | `CBOE-SU-2018-MLK` | T1 | Sunday order entry begins at 16:15 and resumes Monday at 10:30 during the halt. |
| 2018-02-19 | closed | No separate holiday trade date | `CBOE-SU-2018-PRESIDENTS` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2018-02-20 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH (CT) | `CBOE-SU-2018-PRESIDENTS` | T1 | Sunday order entry begins at 16:15 and resumes Monday at 10:30 during the halt. |
| 2018-03-30 | closed | `Trading will be closed for all CFE products on Friday, March 30, 2018.` | `CBOE-SU-2018-GOOD-FRIDAY` | T1 | Cboe event date 2018-03-30; the notice states the closure outright and the reopen `at 5:00 p.m. on April 1, 2018 with the regularly scheduled start of extended trading hours` |
| 2018-05-28 | closed | No separate Memorial Day trade date | `CBOE-SU-2018-MEMORIAL` | T1 | The notice assigns the holiday session to Tuesday. |
| 2018-05-29 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH (CT) | `CBOE-SU-2018-MEMORIAL` | T1 | The submission table gives the Sunday queue at 16:00 plus up to three seconds and the Monday queue at 16:45. Tuesday retains the standing 15:15–15:30 queue and 15:30–16:00 ETH from Cboe RG-CFE-2018-005. The notice modifies Memorial Day, and Tuesday’s table prints the resumption and daytime core without specifying an afternoon exception. |
| 2018-07-04 | closed | No separate holiday trade date | `CBOE-SU-2018-INDEPENDENCE` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2018-07-05 | replacement blocks | Prior evening 17:00 to holiday 10:30 ETH; holiday evening 17:00 to 08:30 ETH; 08:30–15:15 RTH; 15:30–16:00 ETH (CT) | `CBOE-SU-2018-INDEPENDENCE` | T1 | The notice assigns both legs to the following trade date, with queues at 16:45:03 and 16:45. The standing afternoon queue runs 15:15–15:30. |
| 2018-09-03 | closed | No separate holiday trade date | `CBOE-SU-2018-LABOR` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2018-09-04 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2018-LABOR` | T1 | Sunday and Monday queue edges are 16:00:06 and 16:45. The standing afternoon queue runs 15:15–15:30. |
| 2018-11-22 | closed | No separate Thursday trade date | `CBOE-SU-2018-THANKSGIVING` | T1 | The dated notice places the holiday session on the next Business Day. |
| 2018-11-23 | replacement blocks | Wed 17:00–Thu 10:30 ETH; Thu 17:00–Fri 08:30 ETH; Fri 08:30–12:15 RTH (CT) | `CBOE-SU-2018-THANKSGIVING` | T1 | The dated notice places the holiday session on the next Business Day. Wednesday 16:45:06 and Thursday 16:45 queues. |
| 2018-12-24 | early close | `Trading in all CFE products will close at 12:15 p.m. on Monday, December 24, 2018.` | `CBOE-SU-2018-CHRISTMAS` | T1 | Cboe trade date named verbatim; the first open is the normal Sunday 17:00 CT, so only the close moves |
| 2018-12-25 | closed | `CFE will reopen following the Christmas holiday at 5:00 p.m. on Tuesday, December 25, 2018 with the start of extended trading hours` | `CBOE-SU-2018-CHRISTMAS` | T1 | Cboe event date 2018-12-25; the reopen on the holiday itself means no session belongs to the trade date |

### 2019

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2019-01-01 | closed | `CFE will reopen following the New Year's Day holiday at 5:00 p.m. on Tuesday, January 1, 2019` and `CFE will have normal trading hours for all products on Monday, December 31, 2018.` | `CBOE-SU-2019-NEW-YEAR` | T1 | Cboe event date 2019-01-01; the reopen on the holiday itself means no session belongs to the trade date, and the notice states the prior Monday's normal hours |
| 2019-01-21 | closed | No separate holiday trade date | `CBOE-SU-2019-MLK` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2019-01-22 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2019-MLK` | T1 | Sunday and Monday queue edges are 16:00:06 and 16:45. The standing afternoon queue runs 15:15–15:30. |
| 2019-02-18 | closed | No separate holiday trade date | `CBOE-SU-2019-PRESIDENTS` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2019-02-19 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2019-PRESIDENTS` | T1 | Sunday and Monday queue edges are 16:00:06 and 16:45. The standing afternoon queue runs 15:15–15:30. |
| 2019-04-19 | closed | `Trading will be closed for all CFE products on Friday, April 19, 2019.` | `CBOE-SU-2019-GOOD-FRIDAY` | T1 | Cboe event date 2019-04-19; the notice states the closure and the Sunday 2019-04-21 reopen |
| 2019-05-27 | closed | No separate Memorial Day trade date | `CBOE-SU-2019-MEMORIAL` | T1 | The notice assigns the holiday session to Tuesday. |
| 2019-05-28 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2019-MEMORIAL` | T1 | The notice assigns both legs to Tuesday. Sunday and Monday order entry begin at 16:00:06 and 16:45 CT. The standing afternoon queue runs 15:15–15:30 CT on Tuesday. |
| 2019-07-03 | early close | `Trading in all CFE products will close at 12:15 p.m. on Wednesday, July 3, 2019.` | `CBOE-SU-2019-INDEPENDENCE` | T1 | Cboe trade date named verbatim; the 12:15 eve before the Thursday holiday |
| 2019-07-04 | closed | No separate holiday trade date | `CBOE-SU-2019-INDEPENDENCE` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2019-07-05 | replacement blocks | Prior evening 17:00 to holiday 10:30 ETH; holiday evening 17:00 to 08:30 ETH; 08:30–15:15 RTH; 15:30–16:00 ETH (CT) | `CBOE-SU-2019-INDEPENDENCE` | T1 | The notice assigns both legs to the following trade date, with queues at 16:45:03 and 16:45. The standing afternoon queue runs 15:15–15:30. |
| 2019-09-02 | closed | No separate holiday trade date | `CBOE-SU-2019-LABOR` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2019-09-03 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2019-LABOR` | T1 | Sunday and Monday queue edges are 16:00:06 and 16:45. The standing afternoon queue runs 15:15–15:30. |
| 2019-11-28 | closed | No separate Thursday trade date | `CBOE-SU-2019-THANKSGIVING` | T1 | The dated notice places the holiday session on the next Business Day. |
| 2019-11-29 | replacement blocks | Wed 17:00–Thu 10:30 ETH; Thu 17:00–Fri 08:30 ETH; Fri 08:30–12:15 RTH (CT) | `CBOE-SU-2019-THANKSGIVING` | T1 | The dated notice places the holiday session on the next Business Day. Wednesday 16:45:06 and Thursday 16:45 queues. |
| 2019-12-24 | early close | `Tuesday, December 24, 2019 … VX, AMW, AMB, VA, and VXTY futures 12:15 p.m.` | `CBOE-SU-2019-CHRISTMAS` | T1 | Cboe event date 2019-12-24; the notice's per-product closing table names 12:15 for the VX row, so only the close moves |
| 2019-12-25 | closed | `CFE will reopen following the Christmas holiday at 5:00 p.m. on Wednesday, December 25, 2019` | `CBOE-SU-2019-CHRISTMAS` | T1 | Cboe event date 2019-12-25; the reopen on the holiday itself means no session belongs to the trade date |

### 2020

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2020-01-01 | closed | `CFE will reopen following the New Year's Day holiday at 5:00 p.m. on Wednesday, January 1, 2020` and `CFE will have normal trading hours for all products on Tuesday, December 31, 2019.` | `CBOE-SU-2020-NEW-YEAR` | T1 | Cboe event date 2020-01-01; the reopen on the holiday itself means no session belongs to the trade date |
| 2020-01-20 | closed | No separate holiday trade date | `CBOE-SU-2020-MLK` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2020-01-21 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2020-MLK` | T1 | Sunday and Monday queue edges are 16:00:06 and 16:45. The standing afternoon queue runs 15:15–15:30. |
| 2020-02-17 | closed | No separate holiday trade date | `CBOE-SU-2020-PRESIDENTS` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2020-02-18 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2020-PRESIDENTS` | T1 | Sunday and Monday queue edges are 16:00:06 and 16:45. The standing afternoon queue runs 15:15–15:30. |
| 2020-04-10 | closed | `Trading will be closed for all CFE products on Friday, April 10, 2020.` | `CBOE-SU-2020-GOOD-FRIDAY` | T1 | Cboe event date 2020-04-10; the notice states the closure and the Sunday 2020-04-12 reopen |
| 2020-05-25 | closed | No separate Memorial Day trade date | `CBOE-SU-2020-MEMORIAL` | T1 | The notice assigns the holiday session to Tuesday. |
| 2020-05-26 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2020-MEMORIAL` | T1 | The notice assigns both legs to Tuesday. Sunday and Monday order entry begin at 16:00:06 and 16:45 CT. The standing afternoon queue runs 15:15–15:30 CT on Tuesday. |
| 2020-07-03 | closed | No separate holiday trade date | `CBOE-SU-2020-INDEPENDENCE` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2020-07-06 | replacement blocks | Thu 17:00–Fri 10:30 ETH; Sun 17:00–Mon 08:30 ETH; Mon 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2020-INDEPENDENCE` | T1 | The notice gives queues at 16:45:03 Thursday and 16:00 Sunday. The ordinary afternoon queue runs 15:15–15:30. |
| 2020-09-07 | closed | No separate holiday trade date | `CBOE-SU-2020-LABOR` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2020-09-08 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2020-LABOR` | T1 | Sunday and Monday queue edges are 16:00:06 and 16:45. The standing afternoon queue runs 15:15–15:30. |
| 2020-11-26 | closed | No separate Thursday trade date | `CBOE-SU-2020-THANKSGIVING` | T1 | The dated notice places the holiday session on the next Business Day. |
| 2020-11-27 | replacement blocks | Wed 17:00–Thu 10:30 ETH; Thu 17:00–Fri 08:30 ETH; Fri 08:30–12:15 RTH (CT) | `CBOE-SU-2020-THANKSGIVING` | T1 | The dated notice places the holiday session on the next Business Day. Wednesday 16:45:06 and Thursday 16:45 queues. |
| 2020-12-24 | early close | `Thursday, December 24, 2020 … VX, VXM, AMERIBOR (AMW, AMB1, AMB3), and VA/VAO futures 12:15 p.m.` | `CBOE-SU-2020-CHRISTMAS` | T1 | Cboe event date 2020-12-24; the notice's per-product closing table names 12:15 for the VX row |
| 2020-12-25 | closed | `Trading will be closed for all CFE products on Friday, December 25, 2020. There will be no extended trading hours on the evening of Thursday, December 24, 2020.` | `CBOE-SU-2020-CHRISTMAS` | T1 | Cboe event date 2020-12-25; the closure deletes the Thursday-evening leg |

### 2021

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2021-01-01 | closed | `Trading will be closed for all CFE products on Friday, January 1, 2021. There will be no extended trading hours on the evening of Thursday, December 31, 2020.` | `CBOE-SU-2021-NEW-YEAR` | T1 | Cboe event date 2021-01-01; the closure deletes the Thursday-evening leg |
| 2021-01-18 | closed | No separate holiday trade date | `CBOE-SU-2021-MLK` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2021-01-19 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2021-MLK` | T1 | Sunday and Monday queue edges are 16:00:06 and 16:45. The standing afternoon queue runs 15:15–15:30. |
| 2021-02-15 | closed | No separate holiday trade date | `CBOE-SU-2021-PRESIDENTS` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2021-02-16 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2021-PRESIDENTS` | T1 | Sunday and Monday queue edges are 16:00:06 and 16:45. The standing afternoon queue runs 15:15–15:30. |
| 2021-04-02 | closed | No separate holiday trade date | `CBOE-SU-2021-GOOD-FRIDAY-REMINDER` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2021-04-05 | replacement blocks | Thu 17:00–Fri 08:30 ETH; Sun 17:00–Mon 08:30 ETH; Mon 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2021-GOOD-FRIDAY-REMINDER` | T1 | The later reminder gives principal VX queues at 16:45:03 Thursday and 16:00 Sunday. The ordinary afternoon queue runs 15:15–15:30. |
| 2021-05-31 | closed | No separate Memorial Day trade date | `CBOE-SU-2021-MEMORIAL` | T1 | The notice assigns the holiday session to Tuesday. |
| 2021-06-01 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2021-MEMORIAL` | T1 | The notice assigns both legs to Tuesday. Sunday and Monday order entry begin at 16:00:06 and 16:45:06 CT. The standing afternoon queue runs 15:15–15:30 CT on Tuesday. |
| 2021-07-05 | closed | No separate holiday trade date | `CBOE-SU-2021-INDEPENDENCE` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2021-07-06 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2021-INDEPENDENCE` | T1 | Sunday and Monday queue edges are 16:00:06 and 16:45:06. The standing afternoon queue runs 15:15–15:30. |
| 2021-09-06 | closed | No separate holiday trade date | `CBOE-SU-2021-LABOR` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2021-09-07 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:15 RTH and 15:30–16:00 ETH (CT) | `CBOE-SU-2021-LABOR` | T1 | Sunday and Monday queue edges are 16:00:06 and 16:45:06. The standing afternoon queue runs 15:15–15:30. |
| 2021-11-25 | closed | No separate Thursday trade date | `CBOE-SU-2021-THANKSGIVING` | T1 | The dated notice places the holiday session on the next Business Day. |
| 2021-11-26 | replacement blocks | Wed 17:00–Thu 10:30 ETH; Thu 17:00–Fri 08:30 ETH; Fri 08:30–12:15 RTH (CT) | `CBOE-SU-2021-THANKSGIVING` | T1 | The dated notice places the holiday session on the next Business Day. Both queues begin conservatively at 16:45:06. |
| 2021-12-24 | closed | `Trading will be closed for all CFE products on Friday, December 24, 2021. There will be no extended trading hours on the evening of Thursday, December 23, 2021.` | `CBOE-SU-2021-CHRISTMAS` | T1 | Cboe event date observed Friday 2021-12-24 (Christmas fell on a Saturday); the notice states the closure of the observed day itself and the deletion of the Thursday-evening leg, and normal hours Monday 2021-12-27 from the Sunday 17:00 reopen |

**2021 witnesses with no row.** Two Cboe-wide notices state CFE days this table ships no row for, and both are listed in `### Documents` below as their witnesses: `C2021061701` states that `Cboe will not be adjusting trading hours for … CFE for Friday, June 18, 2021 or Monday, June 21, 2021` (Juneteenth's first year — the observed set gained it only in 2022), and `C2021121601` states that CFE `will follow normal trading hours` on Friday, December 31, 2021 (New Year's Eve before the Saturday holiday). Inside the window these dates are audited normal by those notices rather than by silence.

### 2022

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2022-01-17 | closed | No separate holiday trade date | `CBOE-SU-2022-MLK` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2022-01-18 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2022-MLK` | T1 | Sunday and Monday queue edges are 16:00:06 and 16:45:06 under the dated notice. |
| 2022-02-21 | closed | No separate holiday trade date | `CBOE-SU-2022-PRESIDENTS` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2022-02-22 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2022-PRESIDENTS` | T1 | Sunday and Monday queue edges are 16:00:06 and 16:45:06 under the dated notice. |
| 2022-04-15 | closed | `Trading will be closed for all CFE products on Friday, April 15th, 2022.` | `CBOE-SU-2022-GOOD-FRIDAY` | T1 | Cboe event date 2022-04-15; the notice states the closure and the Sunday 2022-04-17 reopen |
| 2022-05-30 | closed | No separate Memorial Day trade date | `CBOE-SU-2022-MEMORIAL` | T1 | The notice assigns the holiday session to Tuesday. |
| 2022-05-31 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2022-MEMORIAL` | T1 | The dated notice assigns both legs to Tuesday. The Sunday and Monday queues begin conservatively at 16:00:06 and 16:45:06 CT. |
| 2022-06-20 | closed | No separate holiday trade date | `CBOE-SU-2022-JUNETEENTH` | T1 | The operator notice assigns its holiday trading session to the next business day. |
| 2022-06-21 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2022-JUNETEENTH` | T1 | Sunday and Monday queue edges are 16:00:06 and 16:45:06 under the dated notice. |
| 2022-07-04 | closed | No separate holiday trade date | `CBOE-SU-2022-INDEPENDENCE` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2022-07-05 | replacement blocks | Sunday 17:00 to Monday 10:30 ETH, Monday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2022-INDEPENDENCE` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2022-09-05 | closed | No separate holiday trade date | `CBOE-SU-2022-LABOR` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2022-09-06 | replacement blocks | Sunday 17:00 to Monday 10:30 ETH, Monday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2022-LABOR` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2022-11-24 | closed | No separate Thursday trade date | `CBOE-SU-2022-THANKSGIVING` | T1 | The dated notice assigns both intervals to Friday in its Trade Date row. |
| 2022-11-25 | replacement blocks | Wed 17:00–Thu 10:30 ETH; Thu 17:00–Fri 08:30 ETH; Fri 08:30–12:15 RTH (CT) | `CBOE-SU-2022-THANKSGIVING` | T1 | The dated notice assigns both intervals to Friday in its Trade Date row. Both queues begin conservatively at 16:45:06. |
| 2022-12-26 | closed | `FRIDAY DECEMBER 23, 2022 RTH Close 3:00 PM, ETH Close 4:00 PM; SUNDAY DECEMBER 25, 2022 … MONDAY DECEMBER 26, 2022 … all empty` | `CBOE-SU-2022-CHRISTMAS` | T1 | Cboe event date observed Monday 2022-12-26 (Christmas fell on a Sunday); the notice's table prints the normal Friday 12-23 closes beside it (so 2022-12-23 is audited normal by its own notice) and no Sunday-evening or Monday session |

### 2023

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2023-01-02 | closed | `FRIDAY DECEMBER 30, 2022 RTH Close 3:00 PM, ETH Close 4:00 PM; MONDAY JANUARY 2, 2023 … all empty` | `CBOE-SU-2023-NEW-YEAR` | T1 | Cboe event date observed Monday 2023-01-02 (New Year's Day fell on a Sunday); the notice's table prints the normal Friday 12-30 closes beside it (so 2022-12-30 is audited normal by its own notice) and no Sunday-evening or Monday session |
| 2023-01-16 | closed | No separate holiday trade date | `CBOE-SU-2023-MLK` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2023-01-17 | replacement blocks | Sunday 17:00 to Monday 10:30 ETH, Monday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2023-MLK` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2023-02-20 | closed | No separate holiday trade date | `CBOE-SU-2023-PRESIDENTS` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2023-02-21 | replacement blocks | Sunday 17:00 to Monday 10:30 ETH, Monday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2023-PRESIDENTS` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2023-04-07 | closed | No separate holiday trade date | `CBOE-SU-2023-GOOD-FRIDAY` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2023-04-10 | replacement blocks | Thursday 17:00 to Friday 08:30 ETH, Sunday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2023-GOOD-FRIDAY` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2023-05-29 | closed | No separate Memorial Day trade date | `CBOE-SU-2023-MEMORIAL` | T1 | The notice assigns the holiday session to Tuesday. |
| 2023-05-30 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2023-MEMORIAL` | T1 | The notice gives one Tuesday Trade Date. The standing Sunday and weekday pre-open queues begin conservatively at 16:00:06 and 16:45:06. |
| 2023-06-19 | closed | No separate holiday trade date | `CBOE-SU-2023-JUNETEENTH` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2023-06-20 | replacement blocks | Sunday 17:00 to Monday 10:30 ETH, Monday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2023-JUNETEENTH` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2023-07-03 | early close | `TUESDAY JULY 2 … MONDAY JULY 3, 2023 … RTH Close 12:15 PM` — `Trade Date Monday, July 3, 2023` | `CBOE-SU-2023-INDEPENDENCE` | T1 | Cboe trade date named verbatim; the notice's table closes the Monday RTH at 12:15, the `typically 12:15` July 3 eve before the Tuesday holiday |
| 2023-07-04 | closed | No separate holiday trade date | `CBOE-SU-2023-INDEPENDENCE` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2023-07-05 | replacement blocks | Monday 17:00 to Tuesday 10:30 ETH, Tuesday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2023-INDEPENDENCE` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2023-09-04 | closed | No separate holiday trade date | `CBOE-SU-2023-LABOR` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2023-09-05 | replacement blocks | Sunday 17:00 to Monday 10:30 ETH, Monday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2023-LABOR` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2023-11-23 | closed | No separate Thursday trade date | `CBOE-SU-2023-THANKSGIVING` | T1 | The dated notice assigns both intervals to Friday in its Trade Date row. |
| 2023-11-24 | replacement blocks | Wed 17:00–Thu 10:30 ETH; Thu 17:00–Fri 08:30 ETH; Fri 08:30–12:15 RTH (CT) | `CBOE-SU-2023-THANKSGIVING` | T1 | The dated notice assigns both intervals to Friday in its Trade Date row. Both queues begin conservatively at 16:45:06. |
| 2023-12-25 | closed | `SUNDAY DECEMBER 24, 2023 … MONDAY DECEMBER 25, 2023 … all empty` — `Trade Date Tuesday, December 26, 2023` | `CBOE-SU-2023-CHRISTMAS` | T1 | Cboe event date 2023-12-25; the notice's table prints no Sunday-evening or Monday session, so the trade date is deleted with the Sunday-evening leg (December 24 was a Sunday, so the `typically 12:15` Christmas-Eve default has no session to shorten) |

### 2024

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2024-01-01 | closed | `SUNDAY DECEMBER 31, 2023 … MONDAY JANUARY 1, 2024 … all empty` | `CBOE-SU-2024-NEW-YEAR` | T1 | Cboe event date 2024-01-01; the notice's table prints no Sunday-evening or Monday session, so the trade date is deleted with the Sunday-evening leg |
| 2024-01-15 | closed | No separate holiday trade date | `CBOE-SU-2024-MLK` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2024-01-16 | replacement blocks | Sunday 17:00 to Monday 10:30 ETH, Monday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2024-MLK` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2024-02-19 | closed | No separate holiday trade date | `CBOE-SU-2024-PRESIDENTS` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2024-02-20 | replacement blocks | Sunday 17:00 to Monday 10:30 ETH, Monday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2024-PRESIDENTS` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2024-03-29 | closed | `...will be observed on Friday, March 29, 2024` — the `FRIDAY MARCH 29, 2024` column prints no RTH Start or RTH Close, and `Trade Date Thursday, March 28, 2024 … Monday, April 1, 2024` | `CBOE-SU-2024-GOOD-FRIDAY` | T1 | Cboe event date 2024-03-29; the notice's table prints no Friday session and its Trade Date row skips the day, so no session belongs to it |
| 2024-05-27 | closed | No separate Memorial Day trade date | `CBOE-SU-2024-MEMORIAL` | T1 | The notice assigns the holiday session to Tuesday. |
| 2024-05-28 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2024-MEMORIAL` | T1 | The notice gives one Tuesday Trade Date. The standing Sunday and weekday pre-open queues begin conservatively at 16:00:06 and 16:45:06. |
| 2024-06-19 | closed | No separate holiday trade date | `CBOE-SU-2024-JUNETEENTH` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2024-06-20 | replacement blocks | Tuesday 17:00 to Wednesday 10:30 ETH, Wednesday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2024-JUNETEENTH` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2024-07-03 | early close | `TUESDAY JULY 2, 2024 ETH Start 5:00 PM, RTH Start 8:30 AM, RTH Close 12:15 PM` — `Trade Date Wednesday, July 3, 2024` | `CBOE-SU-2024-INDEPENDENCE` | T1 | Cboe trade date named verbatim; the notice's table closes the Wednesday RTH at 12:15, the July 3 eve before the Thursday holiday |
| 2024-07-04 | closed | No separate holiday trade date | `CBOE-SU-2024-INDEPENDENCE` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2024-07-05 | replacement blocks | Wednesday 17:00 to Thursday 10:30 ETH, Thursday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2024-INDEPENDENCE` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2024-09-02 | closed | No separate holiday trade date | `CBOE-SU-2024-LABOR` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2024-09-03 | replacement blocks | Sunday 17:00 to Monday 10:30 ETH, Monday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2024-LABOR` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2024-11-28 | closed | No separate Thursday trade date | `CBOE-SU-2024-THANKSGIVING` | T1 | The dated notice assigns both intervals to Friday in its Trade Date row. |
| 2024-11-29 | replacement blocks | Wed 17:00–Thu 10:30 ETH; Thu 17:00–Fri 08:30 ETH; Fri 08:30–12:15 RTH (CT) | `CBOE-SU-2024-THANKSGIVING` | T1 | The dated notice assigns both intervals to Friday in its Trade Date row. Both queues begin conservatively at 16:45:06. |
| 2024-12-24 | early close | `MONDAY DECEMBER 23, 2024 ETH Start 5:00 PM, RTH Start 8:30 AM, RTH Close 12:15 PM` — `Trade Date Tuesday, December 24, 2024` | `CBOE-SU-2024-CHRISTMAS` | T1 | Cboe trade date named verbatim; the notice's table closes the Tuesday RTH at 12:15, the Christmas Eve half day, and prints no Tuesday-evening leg because trade date 2024-12-25 is closed |
| 2024-12-25 | closed | `TUESDAY DECEMBER 24, 2024 ETH Start, ETH Close empty; WEDNESDAY DECEMBER 25, 2024 … empty` — `Trade Date Thursday, December 26, 2024` | `CBOE-SU-2024-CHRISTMAS` | T1 | Cboe event date 2024-12-25; the notice's table prints no Tuesday-evening or Wednesday session |

### 2025

The 2025 block is the eleven CFE notices the operator's own `schedule-update/2025` listing names, plus the four notices governing 2025's first two holidays that the same listing files under 2024 (Cboe publishes a New Year and an MLK notice in the December before the holiday year) and the National Day of Mourning notice. Every row below was read from the notice's own PDF bytes with `pdftotext -layout` **and** `-bbox` word coordinates, because the 2025 corpus has no consolidated table: unlike 2026 there is no single CSV or page that states all of these dates, and one notice in the set has a layout the store's parser could not read at all.

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2025-01-01 | closed | `TUESDAY DECEMBER 31, 2024` `RTH Close 3:00 PM` / `ETH Close 4:00 PM`; `WEDNESDAY JANUARY 1, 2025` both cells empty; `THURSDAY JANUARY 2, 2025` `ETH Start 5:00 PM` — `Trade Date Tuesday, December 31, 2024 … Thursday, January 2, 2025` | `CBOE-SU-2025-NEW-YEAR` | T1 | Cboe event date 2025-01-01; no cell is printed under the holiday column and the Trade Date row skips it, so no session belongs to it |
| 2025-01-09 | replacement blocks | `5:00 p.m. (Wednesday, January 8, 2025) to 8:30 a.m. (Extended Trading Hours) for VX, VXM, VXT, and VXMT` / `No Regular Trading Hours for VX, VXM, VXT, and VXMT` | `CBOE-SU-2025-MOURNING` | T1 | Cboe trade date named verbatim — “for trade date Thursday, January 9, 2025”; the only session is one extended block opening 17:00 CT on 2025-01-08, so the row states `extended(-1, 17:00, 08:30)` and nothing else |
| 2025-01-20 | closed | No separate holiday trade date | `CBOE-SU-2025-MLK` | T1 | The notice assigns both extended intervals to the next business day. |
| 2025-01-21 | replacement blocks | Sunday 17:00 to Monday 10:30 ETH, Monday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2025-MLK` | T1 | The trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2025-02-17 | closed | No separate holiday trade date | `CBOE-SU-2025-PRESIDENTS` | T1 | The notice assigns both extended intervals to the next business day. |
| 2025-02-18 | replacement blocks | Sunday 17:00 to Monday 10:30 ETH, Monday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2025-PRESIDENTS` | T1 | The trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2025-04-18 | closed | `THURSDAY APRIL 17, 2025` `RTH Close 3:00 PM`, `ETH Close 4:00 PM`; `FRIDAY APRIL 18, 2025` **no cell at all**; `SUNDAY APRIL 20, 2025` **no cell at all**; `MONDAY APRIL 21, 2025` `ETH Start 5:00 PM`, `RTH Start 8:30 AM` — `Trade Date Thursday, April 17, 2025 … Monday, April 21, 2025` | `CBOE-SU-2025-GOOD-FRIDAY` | T1 | Cboe event date 2025-04-18; see the interpretive step below — the Friday and Sunday trade dates are both absent from the notice's Trade Date row |
| 2025-05-26 | closed | No separate Memorial Day trade date | `CBOE-SU-2025-MEMORIAL` | T1 | The notice assigns the holiday session to Tuesday. |
| 2025-05-27 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2025-MEMORIAL` | T1 | The notice gives one Tuesday Trade Date. The standing Sunday and weekday pre-open queues begin conservatively at 16:00:06 and 16:45:06. |
| 2025-06-19 | closed | No separate holiday trade date | `CBOE-SU-2025-JUNETEENTH` | T1 | The notice assigns both extended intervals to the next business day. |
| 2025-06-20 | replacement blocks | Wednesday 17:00 to Thursday 10:30 ETH, Thursday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2025-JUNETEENTH` | T1 | The trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2025-07-03 | early close | 12:15 CT regular close on the Thursday trade date | `CBOE-SU-2025-INDEPENDENCE` | T1 | The Wednesday evening belongs to this trade date. The Thursday evening belongs to July 7. |
| 2025-07-04 | closed | No separate holiday trade date | `CBOE-SU-2025-INDEPENDENCE` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2025-07-07 | replacement blocks | Thursday 17:00 to Friday 10:30 ETH, Sunday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2025-INDEPENDENCE` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2025-09-01 | closed | No separate holiday trade date | `CBOE-SU-2025-LABOR` | T1 | The notice assigns both extended intervals to the next business day. |
| 2025-09-02 | replacement blocks | Sunday 17:00 to Monday 10:30 ETH, Monday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2025-LABOR` | T1 | The trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2025-11-27 | closed | No separate Thursday trade date | `CBOE-SU-2025-THANKSGIVING` | T1 | The dated notice assigns both intervals to Friday in its Trade Date row. |
| 2025-11-28 | replacement blocks | Wed 17:00–Thu 10:30 ETH; Thu 17:00–Fri 08:30 ETH; Fri 08:30–12:15 RTH (CT) | `CBOE-SU-2025-THANKSGIVING` | T1 | The dated notice assigns both intervals to Friday in its Trade Date row. Both queues begin conservatively at 16:45:06. |
| 2025-12-24 | early close | `WEDNESDAY DECEMBER 24, 2025` `RTH Start 8:30 AM`, `RTH Close 12:15 PM`; `Trade Date Wednesday, December 24, 2025 … Friday, December 26, 2025` — 12:15 CT | `CBOE-SU-2025-CHRISTMAS` | T1 | Cboe trade date named verbatim; the Wednesday column carries no ETH close, because the Thursday-evening leg would belong to the closed trade date 2025-12-25 |
| 2025-12-25 | closed | `THURSDAY DECEMBER 25, 2025` `ETH Start`, `ETH Close`, `RTH Start`, `RTH Close` all empty; `FRIDAY DECEMBER 26, 2025` `ETH Start 5:00 PM` | `CBOE-SU-2025-CHRISTMAS` | T1 | Cboe event date 2025-12-25; every cell under the holiday column is empty and the Trade Date row skips it |

**Supersession, 2025-01-09.** Two mourning artifacts are on disk. The base notice `2025__Cboe-to-Observe-National-Day-of-Mourning-on-Thursday-January-9-2025.pdf` (sha256 `21b2158711940f8291ca1478a463edd02123bb5e4530d679d6c59a155525558e`) is **superseded** by the `Update-` file the row cites (`ecabcf3d…`), which is why the id resolves to the update: the update is the artifact whose CFE TRADING SCHEDULE table states the session. Both are listed in the table below so the supersession is auditable, and both were retrieved in the same pass on 2026-09-26, so the update is not a later correction of a value this file once recorded differently.

**Two 2025 differences from the 2026 shapes.**

1. **Good Friday 2025-04-18 has no matching.** The 2026 dated notice assigns its Thursday-to-Friday abbreviated interval to Monday 2026-04-06.
2. **2025-01-09 is a trading day with no regular session.** The mourning notice states the session in prose rather than in the two-column holiday table, so the scalar vocabulary cannot state it: `Closed` would delete a session the operator kept open, and an `EarlyClose` at 08:30 would leave the ordinary 08:30-15:00 CT regular session standing. `ReplacementBlocks` states the day exactly — one `extended(-1, 17:00, 08:30)` block and nothing else — so the 15:00-16:00 CT extended window is absent, the regular session is absent, and trading resumes with the ordinary 2025-01-10 trade date, which the notice states: `will resume a normal trading schedule for trade date Friday, January 10, 2025`.

**Settlement is not a session boundary here (LAW-SESSION-NOT-EXPIRY).** The mourning notice adds: `The Thursday, January 9, 2025, business day will end at 8:30 a.m. CT on January 9, 2025, and the daily settlement prices of VX, VXM, IBHY, IBIG, and IEMD futures will be determined at that time.` That instant coincides with the block's close and is **not** modelled as a boundary of its own; the close is sourced in session language by `to 8:30 a.m. (Extended Trading Hours)`, and the settlement sentence is quoted here only so a reader can check that the coincidence was noticed rather than overlooked. The notice's `TAS transaction prices in VXT and VXMT … will be based on the daily settlement prices of VX and VXM futures determined at 8:30 a.m.` is the same instant read for a different product and likewise adds nothing.

**Out-of-scope sibling rows on 2025-01-09.** The mourning notice's CFE TRADING SCHEDULE table also lists `UX Options on Futures`, `IBYO and IBGO Options on Futures` and `VA Futures`, each reading `None`. Those three are options and variance contracts on the same exchange, not VIX futures: the `cfe` venue row's documented scope is VIX futures (see **Scope** under Gaps and residual risks), and `cfe_vix` is the key the consumer routes VX to. They are recorded here so the table's shape is complete, and no row ships for them.

### Documents

The rules-page captures that key the 2017 rows and 2018-01-01 were retrieved as Wayback `id_` replays on 2026-09-29 and are saved under `holidays/raw/cfe-2010-2024/rulespage/` with their digests in that directory's `INDEX.md`. `CFE-IC17-022` is the 2017 Independence Day circular recovered on 2026-10-10 UTC through Common Crawl after the `cfecirculars.com` channel proved dead — the Wayback Machine has no capture of the PDF, and the operator's own circulars index (Wayback capture 2017-08-20) is the T1 witness that names it with its June 16, 2017 date and title; the store directory `holidays/raw/cfe-ic17-022/` holds the PDF, its provenance WARC record and both index artifacts. The 2018-2024 notices below are the operator's own CDN PDFs saved under `holidays/raw/cfe-2010-2025/live/` in the 2026-09-21 UTC pass, listed with their URLs and sha256s in that store's `live_index.json`; the pass was recorded at day granularity, so their retrieval cells state the day only. `C2021061701` and `C2021121601` are the two 2021 witnesses the year's prose cites — no row of this module keys them, and they are listed so the citation lands on bytes. Every 2025 artifact below was retrieved from the operator's own CDN in one pass on the date recorded, saved under `holidays/raw/cfe-2010-2025/live/` in the research store, and listed with its URL and sha256 in that store's `live_index.json`. Ids follow `CBOE-SU-<holiday year>-<HOLIDAY>`; `CBOE-SU-2025-MOURNING-BASE` is the superseded twin and is no row's document. The 2026 id is repeated here because one `### Documents` table resolves every id this module cites, and its own evidence is the 2026 section below.

The pre-2017 documents below were recovered 2026-10-06 UTC as Wayback `id_` replays and are saved under `holidays/raw/cfe-2010-2026/` in the research store, with every digest in that directory's `SHA256SUMS.txt` (re-verified 2026-10-06 UTC against the saved bytes): the `ir/` subdirectory holds the CBOE Holdings press releases replayed from the operator's own `ir.cboe.com` news directory, the `circ/` subdirectory the archived `CFEinfocirc` circular series, and the `INDEX.md` there records the sweep — the CDX listings (`cdx_infocirc_full.txt`, `cdx_framed.txt`, `cdx_aboutcfe_all.json`, `cdx_showdoc.json` and the rest), the negative witnesses (the options-exchange holiday page of 2010, the product and technical circulars that key no row, the 2017 `Cboe-Holiday-Reminder` PDFs that name no CFE schedule), and the circulars the sweep could not capture. IC15-053 was retrieved from the operator CDN on 2026-12-11 UTC and is retained under `holidays/raw/cfe-2015-thanksgiving-2026-12-11/`. The same day’s IC16-041 retrieval is retained under `holidays/raw/cfe-2016-thanksgiving-2026-12-11/`. The operator CDN subsequently supplied IC16-001 alongside eleven other circulars, listed below. Ids follow `CBOE-PR-<holiday year>-<HOLIDAY>` for a release and `CFE-IC<issue year>-<number>` for a circular. Where the holiday rows cite a circular and list a matching issuer release, the release corroborates the schedule. The year-end issuer releases serve as primary sources for the rows that cite them.

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `CFE-IC11-69` | 2011-11-23 .. 2011-11-25 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2011-069.pdf> | retrieved 2026-12-11 UTC | T1 | `49b4dd6b30580eecb2a49d2bb8e87c3d714940b83d1b76f16f35d754b4b45b7b` |
| `CFE-IC12-45` | 2012-07-03 .. 2012-07-04 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2012-045.pdf> | retrieved 2026-12-11 UTC | T1 | `5404ddba2b00ec298ef301023a8b5b9b6af71aa74ca1f7a3b4281173f858e56f` |
| `CFE-IC11-53` | 2011-09-26 standing VX matching hours | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2011-053.pdf> | retrieved 2026-12-27 UTC | T1 | `264656934ef30be1ee6e2c428e6d57051f09d788609219882aaf2a8441553089` |
| `CFE-IC12-59` | 2012-10-05 pre-open observation | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2012-059.pdf> | retrieved 2026-12-27 UTC | T1 | `1dec75cf0298761dbe8ba9367ef943b6cf818cfc19210694f9d67a273a67f332` |
| `CFE-IC12-062` | 2012-10-29 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2012-062.pdf> | retrieved 2026-12-27 UTC | T1 | `c7c3a54645fa453f7c608ecd0723ba47aa90ae82b14107ced6e6696d8e0e41c3` |
| `CFE-IC12-063` | 2012-10-30 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2012-063.pdf> | retrieved 2026-12-27 UTC | T1 | `43c152e52ddec8feda1c6810ba502b44b798fa66decf453cb504cd47230807a7` |
| `CFE-IC12-064` | 2012-10-31 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2012-064.pdf> | retrieved 2026-12-27 UTC | T1 | `cd92e51582f638ac0162fded83a0c0d4b31c317a8ce82f5f6173e7518d28c598` |
| `CFE-IC13-034` | 2013-09-12 pre-open observation | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2013-034.pdf> | retrieved 2026-12-27 UTC | T1 | `562f9dd8922d88072e74a9d7e65c9419f7351d274fa8363a9cf9535878a2e94b` |
| `CFE-IC12-067` | 2012-11-21 .. 2012-11-23 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2012-067.pdf> | retrieved 2026-12-11 UTC | T1 | `93cd71de7cdfe75c2efeae2fff215eda14c674c8d1911774b42cbb343a134e40` |
| `CFE-IC12-075` | 2012-12-24 .. 2013-01-01 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2012-075.pdf> | retrieved 2026-12-11 UTC | T1 | `b92ef7fe2a603514d8bb389fd57aa1c676186a62a9223697fe9c2d485812a150` |
| `CFE-IC13-023` | 2013-07-03 .. 2013-07-04 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2013-023.pdf> | retrieved 2026-12-11 UTC | T1 | `0616c55a6e87625450400a4bac66d1028c127448c49fad7295fb1cc38712bba3` |
| `CFE-IC13-041` | 2013-11-03 .. 2014-06-21 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2013-041.pdf> | retrieved 2026-12-11 UTC | T1 | `661e53996a4de3a62d8fc9bfd130e13ddca436232a3888d3a602d96ed90e053f` |
| `CFE-IC13-048` | 2013-11-27 .. 2013-11-29 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2013-048.pdf> | retrieved 2026-12-11 UTC | T1 | `56be7bc251499b15f71cb08863684ca58d905abc453d522379268bdc0977743b` |
| `CFE-IC13-053` | 2013-12-23 .. 2014-01-02 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2013-053.pdf> | retrieved 2026-12-11 UTC | T1 | `acc2110789051121068064f2c37d02e1afe7c6749e69f44480f80438d9df1bcc` |
| `CFE-IC14-003` | 2014-01-20 .. 2014-01-21 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2014-003.pdf> | retrieved 2026-12-11 UTC | T1 | `5c263be16b1636fac049778253fd08f1b6aec37de94e40a1b4fda05ee3e16252` |
| `CFE-IC14-010` | 2014-02-17 .. 2014-02-18 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2014-010.pdf> | retrieved 2026-12-11 UTC | T1 | `d41359d6f093358eb75183ad3a939ebef78a136c5e708b36b65b0f6b2cb6d8e8` |
| `CFE-IC14-025` | 2014-04-17 .. 2014-04-21 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2014-025.pdf> | retrieved 2026-12-11 UTC | T1 | `979e9f1d2c01b343590b739ae197b9bd177891e932750043ec95071a9f21e4ef` |
| `CFE-IC14-029` | 2014-05-26 .. 2014-05-27 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2014-029.pdf> | retrieved 2026-12-11 UTC | T1 | `ead74e81b69d095c907e11166247422ce9bc176072a4568aa41e3b464776465e` |
| `CFE-IC14-037` | 2014-07-03 .. 2014-07-04 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2014-037.pdf> | retrieved 2026-12-11 UTC | T1 | `47bddcff7a41cbdb92f319ef9ae59c98be9025377cccae48e27bf34a9bc456cf` |
| `CFE-IC14-046` | 2014-08-31 .. 2014-09-02 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2014-046.pdf> | retrieved 2026-12-11 UTC | T1 | `dc0ccf42a27606355ad9a4875789e5e1da8d9b111ad85deff898da8d52fe21b2` |
| `CFE-IC14-065` | 2014-11-26 .. 2014-11-28 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2014-065.pdf> | retrieved 2026-12-11 UTC | T1 | `fbc17bf13c04dabd6c20baab5235917b8694e077073d99f1daa4591d8dd86fcb` |
| `CFE-IC14-074` | 2014-12-23 .. 2014-12-26 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2014-074.pdf> | retrieved 2026-12-11 UTC | T1 | `6dbcf094a6d6375c4d815a5cb06bf362b71cc14d8fa2c0b00aeecfac239a8eb4` |
| `CFE-IC14-075` | 2014-12-30 .. 2015-01-02 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2014-075.pdf> | retrieved 2026-12-11 UTC | T1 | `a2e26673c7f7f228f5d5762e7e5396539b47733c290217c5b26c5913f69bf5d7` |
| `CFE-IC15-001` | 2015-01-18 .. 2015-01-20 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2015-001.pdf> | retrieved 2026-12-11 UTC | T1 | `7ef4d014292ad50115f678e8f1b9924a7f44b47e15d09972b6f087c9dced5880` |
| `CFE-IC15-004` | 2015-02-15 .. 2015-02-17 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2015-004.pdf> | retrieved 2026-12-11 UTC | T1 | `7825077d529dc8876424317f4d2d6a78be38b59a20934e5bcbeddc3b8f24e395` |
| `CFE-IC16-001` | 2016-01-17 .. 2016-01-19 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2016-001.pdf> | retrieved 2026-12-11 UTC | T1 | `4d3059b00f3740edcef2dab4c9c0ca2eab332afe3c18591a3638c81393fcdcbb` |
| `CFE-IC16-005` | 2016-02-14 .. 2016-02-16 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2016-005.pdf> | retrieved 2026-12-11 UTC | T1 | `bbb63ea66bc4b17c16dc46395d01826ba4f1577056024f3fe0784ddd4ec69108` |
| `CFE-IC16-008` | 2016-03-24 .. 2016-03-28 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2016-008.pdf> | retrieved 2026-12-11 UTC | T1 | `43f48238bafd7b648734aec2304dc39c2be40be182bfe699141f1b24e2ff6f29` |
| `CFE-IC16-018` | 2016-05-29 .. 2016-05-31 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2016-018.pdf> | retrieved 2026-12-11 UTC | T1 | `3521d8deefc76c89331f9a26a57cf4724a55998aef12a7e87ce16ac21833a146` |
| `CFE-IC16-022` | 2016-07-03 .. 2016-07-05 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2016-022.pdf> | retrieved 2026-12-11 UTC | T1 | `1261a5179440a59b9961018157dd94c34c8f9a2c29fe13ee236329c6b438f212` |
| `CFE-IC16-029` | 2016-09-04 .. 2016-09-06 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2016-029.pdf> | retrieved 2026-12-11 UTC | T1 | `3fd45cf58c142c7d6d06a3a54bcaa229365abfcae32ce79f159a01c4b24d9c92` |
| `CFE-IC16-043` | 2016-12-23 .. 2016-12-27 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2016-043.pdf> | retrieved 2026-12-11 UTC | T1 | `696117444c3b788777319e6a461285098120ac11d692dafea56d375e5a47ca39` |
| `CFE-IC16-045` | 2016-12-30 .. 2017-01-03 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2016-045.pdf> | retrieved 2026-12-11 UTC | T1 | `54b9b62f84e7d3d7983f29d2f10f6d95b149c363b213f47ee20945efeb2c1b7e` |
| `CFE-IC17-001` | 2017-01-15 .. 2017-01-17 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2017-001.pdf> | retrieved 2026-12-11 UTC | T1 | `82da88b5c4d08c4d9f80433d7df6996609a19982e93e1b2401061a05a447b331` |
| `CFE-IC17-004` | 2017-02-19 .. 2017-02-21 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2017-004.pdf> | retrieved 2026-12-11 UTC | T1 | `0a10b4297548195322ccf8297e8d9704631a0cf2e92da72543b088fca1d6cef6` |
| `CBOE-PR-2014-CHRISTMAS-NEW-YEAR` | 2014-12-24 .. 2015-01-02 | <https://web.archive.org/web/20150906051018id_/http://ir.cboe.com/~/media/Files/C/CBOE-IR-V2/press-release/2014/CBOE%20Holdings%20Holiday%20Schedule%20-%20Christmas%20and%20New%20Years.pdf> | Wayback `id_` replay of capture `20150906051018`, retrieved 2026-10-06 UTC | T1 | `728c6a78684177261b3e27f7a2567f5875de4a4287272467ce5872154e7baab1` |
| `CBOE-PR-2015-PRESIDENTS` | 2015-02-15 .. 2016-01-20 | <https://web.archive.org/web/20150406221225id_/http://ir.cboe.com/~/media/Files/C/CBOE-IR-V2/press-release/2015/holiday-schedule-presidents-day.pdf> | Wayback `id_` replay of capture `20150406221225`, retrieved 2026-10-06 UTC | T1 | `a82761f3fa0967c7a895ed99e9d2934bb6a462482e267f2b48bb152877597e8f` |
| `CBOE-PR-2015-GOOD-FRIDAY` | 2015-02-15 .. 2016-01-20 | <https://web.archive.org/web/20150905235922id_/http://ir.cboe.com/~/media/Files/C/CBOE-IR-V2/press-release/2015/holiday-schedule-good-friday4-3-15.pdf> | Wayback `id_` replay of capture `20150905235922`, retrieved 2026-10-06 UTC | T1 | `8a40010892d70ccae26afc58e4f8f6a04881e319a156ab9aa170a21b8dde277b` |
| `CBOE-PR-2015-MEMORIAL` | 2015-02-15 .. 2016-01-20 | <https://web.archive.org/web/20150906083145id_/http://ir.cboe.com/~/media/Files/C/CBOE-IR-V2/press-release/2015/Holiday-Schedule-Memorial-Day-5-25-15.pdf> | Wayback `id_` replay of capture `20150906083145`, retrieved 2026-10-06 UTC | T1 | `1f26f69b189cb04df93e879f8d3d9aedadd1dd57400718f00dd89092ac5939cc` |
| `CBOE-PR-2015-INDEPENDENCE` | 2015-02-15 .. 2016-01-20 | <https://web.archive.org/web/20150905190749id_/http://ir.cboe.com/~/media/Files/C/CBOE-IR-V2/press-release/2015/holiday-schedule-independence-day-7-4-15.pdf> | Wayback `id_` replay of capture `20150905190749`, retrieved 2026-10-06 UTC | T1 | `0c3e4747caf797e264ce7fdc6d43677143c6999840e25ea1b2cbdff869db7ffe` |
| `CBOE-PR-2015-LABOR` | 2015-02-15 .. 2016-01-20 | <https://web.archive.org/web/20150905081723id_/http://ir.cboe.com/~/media/Files/C/CBOE-IR-V2/press-release/2015/holiday-schedule-labor-day-8-31-15.pdf> | Wayback `id_` replay of capture `20150905081723`, retrieved 2026-10-06 UTC | T1 | `ce78d6a772489f01a29a43668c8993322f495b0914eb63a29d216faf57235c62` |
| `CBOE-PR-2015-THANKSGIVING` | 2015-02-15 .. 2016-01-20 | <https://web.archive.org/web/20151129061924id_/http://ir.cboe.com/~/media/Files/C/CBOE-IR-V2/press-release/2015/holiday-schedule-thanksgiving-11-17-15.pdf> | Wayback `id_` replay of capture `20151129061924`, retrieved 2026-10-06 UTC | T1 | `4556fb93adf842b816aa3651e4e28271d5c66a261ea8603b29fedebd77fc9059` |
| `CBOE-PR-2015-CHRISTMAS-NEW-YEAR` | 2015-02-15 .. 2016-01-20 | <https://web.archive.org/web/20160422065335id_/http://ir.cboe.com/~/media/Files/C/CBOE-IR-V2/press-release/2015/holiday-schedule-christmas-and-new-years-12-17-15.pdf> | Wayback `id_` replay of capture `20160422065335`, retrieved 2026-10-06 UTC | T1 | `19a61bb0ee547abf0cde10c2bd4e691172c1ec87bebf1e3c498ce07e9d663e9b` |
| `CBOE-PR-2016-MLK` | 2015-02-15 .. 2016-01-20 | <https://web.archive.org/web/20160422005008id_/http://ir.cboe.com/~/media/Files/C/CBOE-IR-V2/press-release/2016/holiday-schedule-martin-luther-king-jr-day-1-11-16.pdf> | Wayback `id_` replay of capture `20160422005008`, retrieved 2026-10-06 UTC | T1 | `d59b42f397ab42fef6d8c6604cbfb5b60637c1360f010f0d527fc5da93246a94` |
| `CBOE-PR-2017-MEMORIAL` | 2017-04-10 .. 2026-12-31 | <https://web.archive.org/web/20170629055727id_/http://ir.cboe.com/~/media/Files/C/CBOE-IR-V2/press-release/2017/holiday-schedule-memorial-day-5-23-17.pdf> | Wayback `id_` replay of capture `20170629055727`, retrieved 2026-10-06 UTC | T1 | `89ed11f9de5b3ca6a9398d36cc082184413b104527cb4455698d6dd7def43e53` |
| `CBOE-CFEIC15-053` | 2015-11-25 .. 2015-11-27 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2015-053.pdf> | retrieved 2026-12-11 01:13 UTC | T1 | `139169971ab17ecddc907e0bee817e2bf08eaf62260a2e2b253497c2f9165536` |
| `CBOE-CFEIC16-041` | 2016-11-24 .. 2016-11-25 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2016-041.pdf> | retrieved 2026-12-11 01:15 UTC | T1 | `b757315bf21fe00c2884798cc6b2039c8bac99e0ffea0d669e087146854cfcd4` |
| `CBOE-CFEIC17-020` | 2017-05-29 .. 2017-05-30 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2017-020.pdf> | retrieved 2026-12-11 01:04 UTC | T1 | `950f9e28ca2f2c3909421cd0606ec0f1b5195381d09ade822793ac6cbd7742aa` |
| `CBOE-CFEIC17-030` | 2017-09-04 .. 2017-09-05 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2017-030.pdf> | retrieved 2026-12-11 UTC, store `holidays/raw/cfe-2017-labor-2026-12-11/` | T1 | `fbec9f021f82696a05ff658b8e2cf29f8b3ef60aea36d2cd5cf35a97bf4dd395` |
| `CBOE-CFEIC17-045` | 2017-11-22 .. 2017-11-24 | <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2017-045.pdf> | retrieved 2026-12-11 01:09 UTC | T1 | `6f15e1ae60fe0eba8eca55db1a803c9b9fd75eeb0869f4ebb9caad1fb3448e8c` |
| `CFE-IC15-011` | 2015-02-15 .. 2016-01-20 | <https://web.archive.org/web/20151030034155id_/http://cfe.cboe.com/publish/CFEinfocirc/CFEIC15-011.pdf> | Wayback `id_` replay of capture `20151030034155`, retrieved 2026-10-06 UTC | T1 | `1039e81359092b3dd43d0db65cd31a42b31850d8119743be0e3910e6e76e24c9` |
| `CFE-IC15-023` | 2015-02-15 .. 2016-01-20 | <https://web.archive.org/web/20151031234959id_/http://cfe.cboe.com/publish/CFEinfocirc/CFEIC15-023.pdf> | Wayback `id_` replay of capture `20151031234959`, retrieved 2026-10-06 UTC | T1 | `df9b903e3a649cbf9cdc72ef5998a117bf84861cc63b3de02c25c5ab90b36d29` |
| `CFE-IC15-028` | 2015-02-15 .. 2016-01-20 | <https://web.archive.org/web/20150905155207id_/http://cfe.cboe.com/publish/CFEinfocirc/CFEIC15-028.pdf> | Wayback `id_` replay of capture `20150905155207`, retrieved 2026-10-06 UTC | T1 | `b66e3fcb24c71e7b4a93c20a03629eb7b20005147a9923e6db04af92fa639e6c` |
| `CFE-IC15-039` | 2015-02-15 .. 2016-01-20 | <https://web.archive.org/web/20150905115424id_/http://cfe.cboe.com/publish/CFEinfocirc/CFEIC15-039.pdf> | Wayback `id_` replay of capture `20150905115424`, retrieved 2026-10-06 UTC | T1 | `c1597245abcc35a3a7c3ed8f9c057088acd261c8230ecf48a806f06f853ec346` |
| `CFE-IC17-022` | trade dates 2017-07-03 .. 2017-07-05 | <https://data.commoncrawl.org/crawl-data/CC-MAIN-2017-34/segments/1502886104704.64/warc/CC-MAIN-20170818160227-20170818180227-00487.warc.gz> — the Common Crawl record of <http://cfe.cboe.com/publish/CFEinfocirc/CFEIC17-022.pdf>, range-fetched at offset 75537381 | crawl 2017-08-18T16:16:38Z (origin `Last-Modified` 2017-06-16T18:29:48Z), replayed 2026-10-10 UTC | T1 | `5f85272f911637d2b5bd175854cb4caa40d0e9cc48ba903202a25b3172e3d618` |
| `cfe-holiday-calendar @2017-04-10T21:04:29Z` | 2017-04-10 .. 2026-12-31 | <https://web.archive.org/web/20170410210429id_/http://cfe.cboe.com/about-cfe/holiday-calendar> | Wayback `id_` replay of capture `20170410210429`, retrieved 2026-09-29 UTC | T1 | `e21e574eb0a960337a855c323d314304cf58dc45b5afc135dbb813e32e2212d1` |
| `cfe-holiday-calendar @2017-06-26T00:36:49Z` | 2017-04-10 .. 2026-12-31 | <https://web.archive.org/web/20170626003649id_/http://cfe.cboe.com/about-cfe/holiday-calendar> | Wayback `id_` replay of capture `20170626003649`, retrieved 2026-09-29 UTC | T1 | `041bfa10177880270b2057d50c4bf7674937268638437e5d25929cb64c62d327` |
| `cfe-holiday-calendar @2017-11-13T01:40:35Z` | 2017-04-10 .. 2026-12-31 | <https://web.archive.org/web/20171113014035id_/http://cfe.cboe.com/about-cfe/holiday-calendar> | Wayback `id_` replay of capture `20171113014035`, retrieved 2026-09-29 UTC | T1 | `c3a6a1a715002766918063a0fe1870a41e6799a0d6e43d8e5e1ff2a25c093f05` |
| `cfe-holiday-calendar @2017-12-29T07:06:24Z` | 2017-04-10 .. 2026-12-31 | <https://web.archive.org/web/20171229070624id_/http://cfe.cboe.com/about-cfe/holiday-calendar> | Wayback `id_` replay of capture `20171229070624`, retrieved 2026-09-29 UTC | T1 | `4e803f6358871afc1f71d5c0f481e812255761612600b958ecaa8bbf29f3d5f8` |
| `cfe-holiday-calendar @2019-12-15T13:30:22Z` | 2017-04-10 .. 2026-12-31 | <https://web.archive.org/web/20191215133022id_/https://cfe.cboe.com/about-cfe/holiday-calendar> | Wayback `id_` replay of capture `20191215133022`, retrieved 2026-09-29 UTC | T1 | `938c104860a164f051aa3b0429c39273ddea1525bea205dfdd7fd16a9ce8f6cf` |
| `CBOE-SU-2018-MLK` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2018/CFE-Modified-Trading-Hours-for-MLK-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `055f9e5022f6e414e043566242a5414b366e82f4fa20a43465d7eedd88c0db66` |
| `CBOE-SU-2018-PRESIDENTS` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2018/CFE-Modified-Trading-Hours-for-Presidents-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `1540b8b58aa5e0b797d9d8454ec24b41257a33a02778554be3d744967295f38f` |
| `CBOE-SU-2018-GOOD-FRIDAY` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2018/CFE-Modified-Trading-Hours-for-Good-Friday-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `1dea4732b0eed6066048196042f8b069006dc59a472212ce1c2c7d99df3f0314` |
| `CBOE-SU-2018-MEMORIAL` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2018/CFE-Modified-Trading-Hours-for-Memorial-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `a50b52e068ccb6e872d330bd2b8cd7a9f537bd0dd2c80f933dc9453d4d34c162` |
| `CBOE-SU-2018-INDEPENDENCE` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2018/Modified-Trading-Hours-for-Independence-Day-Notice.pdf> | retrieved 2026-09-21 UTC | T1 | `604386f89c66896f15d1ddca86d5fe96606b17068aef4962c1a9cc76a0114c53` |
| `CBOE-SU-2018-LABOR` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2018/Modified-Trading-Hours-for-Labor-Day-Notice-2018.pdf> | retrieved 2026-09-21 UTC | T1 | `94f7be3fd5edf08866cd20fe7c421cf0b9e0092b12abfc8489b467b269565b1f` |
| `CBOE-SU-2018-THANKSGIVING` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2018/Modified-Trading-Hours-for-Thanksgiving-Notice-2018.pdf> | retrieved 2026-09-21 UTC | T1 | `7714eb290cef2ce233e693af3e28b9966ec7915f4515c868e20a712c39d127cf` |
| `CBOE-SU-2018-CHRISTMAS` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2018/Modified-Trading-Hours-for-Christmas-Holiday-Notice-2018.pdf> | retrieved 2026-09-21 UTC | T1 | `48fa42c6ad39efe973d848ff3a9857d6cc6e1d3692c00bd03ae080472fb4bb77` |
| `CBOE-SU-2019-NEW-YEAR` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2019/Modified-Trading-Hours-for-New-Year-s-Day-2019.pdf> | retrieved 2026-09-21 UTC | T1 | `3dbbd9cf9fddd87a0c519e322b97d630edb709d1c675c5a618192c3243138023` |
| `CBOE-SU-2019-MLK` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2019/CFE-Modified-Trading-Hours-for-MLK-Day-2019.pdf> | retrieved 2026-09-21 UTC | T1 | `3d9505a904d635fd9636bc348317186448ca3827a4013fb95b11351397731a67` |
| `CBOE-SU-2019-PRESIDENTS` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2019/CFE-Modified-Trading-Hours-for-Presidents-Day-2019.pdf> | retrieved 2026-09-21 UTC | T1 | `f6ca8d61087f6e0efe328eb31120b3f8a83ffda9258ab11c15d1531994e48afc` |
| `CBOE-SU-2019-GOOD-FRIDAY` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2019/CFE-Modified-Trading-Hours-for-Good-Friday-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `7d2ec39d8767b016e8f37dc806e9c8e6aa2d030c6fe84546259e96db8b604055` |
| `CBOE-SU-2019-MEMORIAL` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2019/CFE-Modified-Trading-Hours-for-Memorial-Day-Holiday-2019.pdf> | retrieved 2026-09-21 UTC | T1 | `4a97f7d51b11717c1f7a0fd34d995ca12232fffe282a01ceae714eb2aaacd5f2` |
| `CBOE-SU-2019-INDEPENDENCE` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2019/CFE-Modified-Trading-Hours-for-Independence-Day-Notice.pdf> | retrieved 2026-09-21 UTC | T1 | `200e99c1ad23364bebac71d03fba5e574760757809231761eedab39019db8c62` |
| `CBOE-SU-2019-LABOR` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2019/CFE-Modified-Trading-Hours-for-Labor-Day-Notice-2019.pdf> | retrieved 2026-09-21 UTC | T1 | `4186d6c566674f3c957ae779219ae92d50a4a7a9d1f72cc17e6969138579e303` |
| `CBOE-SU-2019-THANKSGIVING` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2019/CFE-Modified-Trading-Hours-for-Thanksgiving-Holiday-2019.pdf> | retrieved 2026-09-21 UTC | T1 | `0312f6089de24dbee46fd0b7f4c4106358a3bf5cdcc772e8a2dc371391093baf` |
| `CBOE-SU-2019-CHRISTMAS` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2019/Modified-Trading-Hours-for-Christmas-Holiday-2019.pdf> | retrieved 2026-09-21 UTC | T1 | `79d98922725d6e53654a4fa4525f6313707e98c8b3921c5db140b6c0c39cb935` |
| `CBOE-SU-2020-NEW-YEAR` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2020/CFE-Modified-Trading-Hours-for-the-New-Year-s-Day-Holiday-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `9503ca3ce80f1b9b034f0ce275a9ba1d00925569fa33fc0e52dff9b9debb9025` |
| `CBOE-SU-2020-MLK` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2020/CFE-Modified-Trading-Hours-for-MLK-Day-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `a28d513c8c6a09a20cd284314cf6efc15b7c204d467d146c83877e8856e17c15` |
| `CBOE-SU-2020-PRESIDENTS` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2020/CFE-Modified-Trading-Hours-for-Presidents-Day-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `99c0c8e0b7397d066f6f4cdd611bd4758bf59570c6a520d83cc8a641d7565c79` |
| `CBOE-SU-2020-GOOD-FRIDAY` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2020/CFE-Modified-Trading-Hours-for-the-Good-Friday-Holiday-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `c17f02cf8148422932392683af9f8235fb9a3fdec88e0f701c9aa6f96aefa6b3` |
| `CBOE-SU-2020-MEMORIAL` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2020/CFE-Modified-Trading-Hours-for-Memorial-Day-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `bcf9076064f1730d9ff4fff73bb450f1c36f0c5a9ddc43c77a121c697f42d43a` |
| `CBOE-SU-2020-INDEPENDENCE` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2020/CFE-Modified-Trading-Hours-for-Independence-Day-Holiday-2020-Notice.pdf> | retrieved 2026-09-21 UTC | T1 | `af109b7d78d93d91f850e20448ec56fa9b378276cfd4a5f1afc6c79d8f346ce4` |
| `CBOE-SU-2020-LABOR` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2020/CFE-Modified-Trading-Hours-for-Labor-Day-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `d98e94ca9683d91ca475bc7dd8c4605bfb616ba339ea84ec42d68578ba00990a` |
| `CBOE-SU-2020-THANKSGIVING` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2020/CFE-Modified-Trading-Hours-for-Thanksgiving-Holiday-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `5a41b7dae6c7a0ed4f25a471895de76b6c6b2a92abddc67a36c53218d772e3a0` |
| `CBOE-SU-2020-CHRISTMAS` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2020/Modified-Trading-Hours-for-Christmas-Holiday-Notice-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `4ea972879139c57054952415308f34d3f073df340cc5db73462f97fa9b256c9d` |
| `CBOE-SU-2021-NEW-YEAR` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2020/Modified-Trading-Hours-for-New-Years-Holiday-Notice-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `66a1278c03476f026a9842848e3d6dc05c30052c771bacaf99f08e0f981a3d9d` |
| `CBOE-SU-2021-MLK` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2021/CFE-Modified-Trading-Hours-for-MLK-Day-2021.pdf> | retrieved 2026-09-21 UTC | T1 | `7eb12e247901ca07aa1f9f5f921077e2e75bc8c3c5b97fb544b8d0d4fbe1b5ee` |
| `CBOE-SU-2021-PRESIDENTS` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2021/CFE-Modified-Trading-Hours-for-Presidents-Day-2021.pdf> | retrieved 2026-09-21 UTC | T1 | `f7aea2d465033acfb0444277c7a94c6e169f304592fc2a83cd822c7aadb67085` |
| `CBOE-SU-2021-GOOD-FRIDAY` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2021/CFE-Modified-Trading-Hours-for-Good-Friday-2021-Notice.pdf> | retrieved 2026-09-21 UTC | T1 | `861a2b1738553bf162f2c21d610773f49b02f3cd5ccfda31deb0789ae5c35d0c` |
| `CBOE-SU-2021-GOOD-FRIDAY-REMINDER` | 2021-04-02 .. 2021-04-05, later operational notice C2021031901 | <https://cdn.cboe.com/resources/schedule_update/2021/Reminder-CFE-Modified-Trading-Hours-for-Good-Friday-2021-Notice.pdf> | captured operator PDF retained and reviewed 2026-12-11 UTC | T1 | `7ca3520fd46fc1c2682c70004d5df2da07802818f36e8eabc10f21c933186ffd` |
| `CBOE-SU-2021-MEMORIAL` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2021/CFE-Modified-Trading-Hours-for-Memorial-Day-2021.pdf> | retrieved 2026-09-21 UTC | T1 | `e2fdeabd93a35bcf30eb0cb06f4dc349d0336b778ef288dbcb8daa2552c10f8f` |
| `CBOE-SU-2021-INDEPENDENCE` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2021/CFE-Modified-Trading-Hours-for-the-Observed-Independence-Day-Holiday-2021.pdf> | retrieved 2026-09-21 UTC | T1 | `1896e5ba1c36797d5a90fa255395abade56918e34f58b0af70de84b9eb9d1f47` |
| `CBOE-SU-2021-LABOR` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2021/CFE-Modified-Trading-Hours-for-Labor-Day-2021.pdf> | retrieved 2026-09-21 UTC | T1 | `ff62a5b0c514750b57b4be83e2f58cb20d0be3387b2c50b74d32c372a8b6b551` |
| `CBOE-SU-2021-THANKSGIVING` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2021/CFE-Modified-Trading-Hours-for-Thanksgiving-Holiday-2021.pdf> | retrieved 2026-09-21 UTC | T1 | `201946236d219ceebb3f05e57d4ce313afe1802b5f704c7d2100953da5f9a284` |
| `CBOE-SU-2021-CHRISTMAS` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2021/CFE-Modified-Trading-Hours-for-Christmas-Holiday-Notice-2021.pdf> | retrieved 2026-09-21 UTC | T1 | `a7b9f1d0d6d4c3e55122d58a86b35a4f31adee4dd2882b1c175e292c566ac200` |
| `C2021061701` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2021/Cboe-Juneteenth-Trading-Schedule-Update.pdf> | retrieved 2026-09-21 UTC | T1 | `1c9b3748c17af90ccb3ce22663ab0b73f342373d864110cfbb2cb04e449f06eb` |
| `C2021121601` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2021/Cboe-Schedule-for-New-Year-s-Holiday-2021-Notice.pdf> | retrieved 2026-09-21 UTC | T1 | `1cd5dd167a8f380aeddf2eb82244da5ed38538775b3ab9802604c952d5943b3f` |
| `CBOE-SU-2022-MLK` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2022/CFE-Modified-Trading-Hours-for-MLK-Day-2022.pdf> | retrieved 2026-09-21 UTC | T1 | `c4288a49f50df619d8ef3ade2862da7dd16cd47128034daaec1d28762110ef1a` |
| `CBOE-SU-2022-PRESIDENTS` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2022/CFE-Modified-Trading-Hours-for-Presidents-Day-2022.pdf> | retrieved 2026-09-21 UTC | T1 | `1eff49b2dba66ea1643aef269ed5a6691648861e43cd55a74f5d1bc7ff5545ef` |
| `CBOE-SU-2022-GOOD-FRIDAY` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2022/CFE-Modified-Trading-Hours-for-the-Good-Friday-Holiday-2022.pdf> | retrieved 2026-09-21 UTC | T1 | `56624e06580eb1468701d97d04c1ee16ea2857931d5468f4cb1143a1af26587d` |
| `CBOE-SU-2022-MEMORIAL` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2022/CFE-Modified-Trading-Hours-for-Memorial-Day-2022.pdf> | retrieved 2026-09-21 UTC | T1 | `49106ac852d79655666a3d826dea791298dfc05554a70eb2677ff2ead39707d2` |
| `CBOE-SU-2022-JUNETEENTH` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2022/CFE-Modified-Trading-Hours-for-Juneteenth-National-Independence-Day-Holiday-2022.pdf> | retrieved 2026-09-21 UTC | T1 | `05b98dc4453b814601b6cfd0ee798333052044d13d13d98591ed8183906ed1a6` |
| `CBOE-SU-2022-INDEPENDENCE` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2022/CFE-Modified-Trading-Hours-for-the-Independence-Day-Holiday-2022.pdf> | retrieved 2026-09-21 UTC | T1 | `33b7a640c3f3b4e6bf147279fc45c75097608bea798e64c916fcc3697714390a` |
| `CBOE-SU-2022-LABOR` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2022/CFE-Modified-Trading-Hours-for-the-Labor-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `721c1acfdeef8a648118c290acbbfc9f346cd72f1c66f00fff12547ee97c0622` |
| `CBOE-SU-2022-THANKSGIVING` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2022/CFE-Modified-Trading-Hours-for-the-Thanksgiving-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `3813966981c563c6adcbf32b1443a0f27bc6860043d939b9244fff0b2b976635` |
| `CBOE-SU-2022-CHRISTMAS` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2022/CFE-Modified-Trading-Hours-for-the-Christmas-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `a70c5a5a0ea0409f8688ccea5ee57ab01d52aacc1c0c6097390caff04afca36f` |
| `CBOE-SU-2023-NEW-YEAR` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2022/CFE-Modified-Trading-Hours-for-the-New-Year-s-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `18dd40807c985db9e0c36086500dcada58eeea61dd15b1063e281bf88d752b74` |
| `CBOE-SU-2023-MLK` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2022/CFE-Modified-Trading-Hours-for-the-Martin-Luther-King-Jr-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `2beeabcdfc5f3754f972f67f075833fa2bbfba42596a449d693ee3d3eac84c2f` |
| `CBOE-SU-2023-PRESIDENTS` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2023/CFE-Modified-Trading-Hours-for-the-Presidents-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `28ff62b136b04344421b82828c44de864c37c8790c6de0c308db1162a58204c1` |
| `CBOE-SU-2023-GOOD-FRIDAY` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2023/CFE-Modified-Trading-Hours-for-the-Good-Friday-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `693ade16f6f48c8fecc9095f68ad2fc33c849701bb610c061fde6640ef771de1` |
| `CBOE-SU-2023-MEMORIAL` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2023/CFE-Modified-Trading-Hours-for-the-Memorial-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `00bade7b37d4a2a5c382f51ac3342eef3f84e516cbfb3acc29241abbd32ffeca` |
| `CBOE-SU-2023-JUNETEENTH` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2023/CFE-Modified-Trading-Hours-for-the-Juneteenth-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `b132258718106d8a3407ca0a25a34fd7c7cce285eda63ba17a855e99d1f2a892` |
| `CBOE-SU-2023-INDEPENDENCE` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2023/CFE-Modified-Trading-Hours-for-the-Independence-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `acb880c5cc795b1f1daa452e1f4d7ebe97daaf643918108a78c306e4b20ebd01` |
| `CBOE-SU-2023-LABOR` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2023/CFE-Modified-Trading-Hours-for-the-Labor-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `5c857aa34ff8fd5ab539d0161473a91c25c5465732d8b27619beb49cd13f83b7` |
| `CBOE-SU-2023-THANKSGIVING` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2023/CFE-Modified-Trading-Hours-for-the-Thanksgiving-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `2356df4ab7b7e710ebe2a956ee0205c20ddc7138b4cd21a6fe1729f8d380c941` |
| `CBOE-SU-2023-CHRISTMAS` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2023/CFE-Modified-Trading-Hours-for-the-Christmas-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `79f9c15cdb292c32843d463f4611cecdd071438a5a7eae8b798b21025f24d2f4` |
| `CBOE-SU-2024-NEW-YEAR` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2023/CFE-Modified-Trading-Hours-for-the-New-Year-s-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `65a86697e6f66b30e9fa8341a1690dbb84edfb7bfd5bc4a9030c0081d563eea6` |
| `CBOE-SU-2024-MLK` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2023/CFE-Modified-Trading-Hours-for-the-Martin-Luther-King-Jr-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `7b84f59ad00c7e5d11144892a45d0e835d436f47f544bc7e89ded7de477c9436` |
| `CBOE-SU-2024-PRESIDENTS` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2024/CFE-Modified-Trading-Hours-for-the-Presidents-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `fa4844497e12de050494756af49151b5eace8d85f48fa63a8acf8a8d9308f07c` |
| `CBOE-SU-2024-GOOD-FRIDAY` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2024/CFE-Modified-Trading-Hours-for-the-Good-Friday-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `1f7eafe6e47764d96736c17c02b8551e9a4328d030bbc632f0b6681d09e47429` |
| `CBOE-SU-2024-MEMORIAL` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2024/CFE-Modified-Trading-Hours-for-the-Memorial-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `cece86eafc260113d0c916ac154cb316a4b4686c7f89ab4114a2381a5d55b3c4` |
| `CBOE-SU-2024-JUNETEENTH` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2024/CFE-Modified-Trading-Hours-for-the-Juneteenth-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `29342c8d1fc2da05a99594c560e62eb334ad21098b214259d5088861c89b5d13` |
| `CBOE-SU-2024-INDEPENDENCE` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2024/CFE-Modified-Trading-Hours-for-the-Independence-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `bd8cd57d22242d2478c025990230e390c3869c4f8625bdba542e0fbb41c05a3e` |
| `CBOE-SU-2024-LABOR` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2024/CFE-Modified-Trading-Hours-for-the-Labor-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `05be90a5d64a400b4c601c30ed7dabe89dac4e81c3e6d6e2ccba1566bb1b14ea` |
| `CBOE-SU-2024-THANKSGIVING` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2024/CFE-Modified-Trading-Hours-for-the-Thanksgiving-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `ed9ea4f219e06577b718fad8abdde4f05ff92094d189d45d7c35949554493e1e` |
| `CBOE-SU-2024-CHRISTMAS` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2024/CFE-Modified-Trading-Hours-for-the-Christmas-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `77da9491c1c9ae80c4558d7b21805c81bb12a4239228fc17be2186e6d53e6f4b` |
| `CBOE-SU-2025-NEW-YEAR` | 2025-01-01 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2024/CFE-Modified-Trading-Hours-for-the-New-Year-s-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `9bbaa3bb3f8484356a756bd3bd04677450d6215ff5e96c0e514a63a4aac3e7d7` |
| `CBOE-SU-2025-MLK` | 2025-01-01 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2024/CFE-Modified-Trading-Hours-for-the-Martin-Luther-King-Jr-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `6f2a45b2948628dc2e0867c94790d23cae9bce1728b5953ce81d6e0c5ed1732c` |
| `CBOE-SU-2025-MOURNING` | 2025-01-01 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2025/Update-Cboe-to-Observe-National-Day-of-Mourning-on-Thursday-January-9-2025.pdf> | retrieved 2026-09-26 UTC | T1 | `ecabcf3de38b3eaa3a9c7b8a384082a66405401299fba8bc733e44061bbfc6ba` |
| `CBOE-SU-2025-MOURNING-BASE` | 2025-01-01 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2025/Cboe-to-Observe-National-Day-of-Mourning-on-Thursday-January-9-2025.pdf> | retrieved 2026-09-26 UTC | T1 | `21b2158711940f8291ca1478a463edd02123bb5e4530d679d6c59a155525558e` |
| `CBOE-SU-2025-PRESIDENTS` | 2025-01-01 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2025/CFE-Modified-Trading-Hours-for-the-Presidents-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `258c88e938471039fdd0f66f92efa11b4c22e65ce46fb848da6e16f068766ad2` |
| `CBOE-SU-2025-GOOD-FRIDAY` | 2025-01-01 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2025/CFE-Modified-Trading-Hours-for-the-Good-Friday-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `cf1cb9146747b3db9af7add58b0706a19da49ffe32a7352bba3cd811a780f7d1` |
| `CBOE-SU-2025-MEMORIAL` | 2025-01-01 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2025/CFE-Modified-Trading-Hours-for-the-Memorial-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `bef7ff2f0dc5c9da962ffd6a38e6026e2229df4b513f65cc9c743f285ede7970` |
| `CBOE-SU-2025-JUNETEENTH` | 2025-01-01 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2025/CFE-Modified-Trading-Hours-for-the-Juneteenth-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `dd85b8b307ccfc441d857f121ebaa860b3779a77511feb77ef72ef2e5a9a3ad9` |
| `CBOE-SU-2025-INDEPENDENCE` | 2025-01-01 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2025/CFE-Modified-Trading-Hours-for-the-Independence-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `6ffd33e4ca688d57a0eab247689fff3a34464a8374d5a2ae08f1d56221586c7a` |
| `CBOE-SU-2025-LABOR` | 2025-01-01 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2025/CFE-Modified-Trading-Hours-for-the-Labor-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `d5ca2ecc6f7ee6ac5d68503b667192d51ff28aedac91770153e1a6b47c56f2c7` |
| `CBOE-SU-2025-THANKSGIVING` | 2025-01-01 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2025/CFE-Modified-Trading-Hours-for-the-Thanksgiving-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `585ae94eb540d1ca810a8684ecd63d29e9e7969ea0ff37a74c9cc82e88acea55` |
| `CBOE-SU-2025-CHRISTMAS` | 2025-01-01 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2025/CFE-Modified-Trading-Hours-for-the-Christmas-Day-Holiday.pdf> | retrieved 2026-09-21 UTC | T1 | `f2fef1107ab5e774aec3c8c3fb0cda5354b16d3608a9e3b1752ff3dd34fbc3f5` |
| `CBOE-SU-2026-THANKSGIVING` | 2026-11-25 .. 2026-11-27 | <https://cdn.cboe.com/resources/schedule_update/2026/CFE-Modified-Trading-Hours-for-the-Thanksgiving-Day-Holiday.pdf> | retrieved 2026-11-27 06:28:17 UTC | T1 | `f4205f5a398a70a127d7bc857924cf932cf2ce421c9e2ede0a0008405440c5f1` |
| `CBOE-CFE-RULEBOOK-2026-11-27` | Rule 1202, VX holiday trading | <https://cdn.cboe.com/resources/regulation/rule_book/cfe-rule-book.pdf> | retrieved 2026-11-27 06:28:17 UTC | T1 | `99713b3059f26bd40e98a9e3e2f4075a365b5ef98de24266252c1a771fb97e9d` |
| `CBOE-SU-2026-MLK` | 2026-01-19 .. 2026-01-20 | <https://cdn.cboe.com/resources/schedule_update/2025/CFE-Modified-Trading-Hours-for-the-Martin-Luther-King-Jr-Day-Holiday.pdf> | retained operator PDF reviewed 2026-12-11 UTC | T1 | `031cb02fce44a042ffc21b1d9d150551468a04e1caefc7d69bf8d9f3565605a0` |
| `CBOE-SU-2026-PRESIDENTS` | 2026-02-16 .. 2026-02-17 | <https://cdn.cboe.com/resources/schedule_update/2026/CFE-Modified-Trading-Hours-for-the-Presidents-Day-Holiday.pdf> | retained operator PDF reviewed 2026-12-11 UTC | T1 | `e67e3d64d12a0038247150bf8e605b54be804d34de8967c976dbce10c73584b4` |
| `CBOE-SU-2026-GOOD-FRIDAY` | 2026-04-03 .. 2026-04-06 | <https://cdn.cboe.com/resources/schedule_update/2026/CFE-Modified-Trading-Hours-for-the-Good-Friday-Holiday.pdf> | retained operator PDF reviewed 2026-12-11 UTC | T1 | `68947cd4558deb8abc28411f66835f1fa0053a5c6c0c11554eaf94df275a972a` |
| `CBOE-SU-2026-JUNETEENTH` | 2026-06-19 .. 2026-06-22 | <https://cdn.cboe.com/resources/schedule_update/2026/CFE-Modified-Trading-Hours-for-the-Juneteenth-Holiday.pdf> | retained operator PDF reviewed 2026-12-11 UTC | T1 | `74a2f996340eb14f2db99367f0f45d52275c3cb83fedb27464311057182378de` |
| `CBOE-SU-2026-INDEPENDENCE` | 2026-07-03 .. 2026-07-06 | <https://cdn.cboe.com/resources/schedule_update/2026/CFE-Modified-Trading-Hours-for-the-Independence-Day-Holiday.pdf> | retained operator PDF reviewed 2026-12-11 UTC | T1 | `5a8b222ba5ef4d33f4ae2fbc13dafb57305299bee165f7fe7a7b9bd14c15eb39` |
| `CBOE-SU-2026-LABOR` | 2026-09-07 .. 2026-09-08 | <https://cdn.cboe.com/resources/schedule_update/2026/CFE-Modified-Trading-Hours-for-the-Labor-Day-Holiday.pdf> | retained operator PDF reviewed 2026-12-11 UTC | T1 | `f797944a4b3aa8505a5f54e893cf896fa25d795402c6437779d2209ce50086a6` |
| `CBOE-HOURS-USFUT-2026` | 2025-01-01 .. 2026-12-31 | <https://www.cboe.com/about/hours/us-futures> | retrieved 2026-09-12 04:55 UTC | T1 | `b1b38ba66a870c06b9169eed58329407cc0ea23903a44d96e5284f7bf97e7759` |
| `CBOE-SU-2026-MEMORIAL` | 2026-05-25 .. 2026-05-26 | <https://cdn.cboe.com/resources/schedule_update/2026/CFE-Modified-Trading-Hours-for-the-Memorial-Day-Holiday.pdf> | retrieved 2026-12-11 01:04 UTC | T1 | `090a95bab72659a942a28e976cffa9ac8ce20823f34f5dbe5af47c8625054245` |
| `CBOE-HOURS-USFUT-2027` | 2027-01-01 .. 2027-12-31 | <https://www.cboe.com/about/hours/us-futures> | retrieved 2026-11-03 01:57 UTC | T1 | `abd00372eea9aec0b442713fd4bcd4a300c3ca414f165ceceaacfba84494c9c4` |

**Retrieval times are date-level for the twelve 2025 id rows.** The store records the 2025 pass at day granularity only: `live_index.json` carries no capture timestamp per artifact, and the filesystem timestamps that remain are the retrieval host's local clock, not UTC. The date each was fetched is on record; the wall-clock time is not, so none is written here rather than a time being inferred from a file mtime (LAW-UTC-DATES, LAW-NO-FABRICATED-DATES). `CBOE-HOURS-USFUT-2026`'s time is the one the store already recorded.

**Why the 2025 window needs no `Unsourced` row.** The notices cover the sixteen listed trade-date rows, and every other 2025 trade date is a date no Cboe artifact modifies — the operator's own publication pattern is one notice per holiday it observes, so a date with no notice is audited normal rather than unworked. The store's `derived_rows.json` is **not** the source of this table: it carries only nine 2025 rows, missing 2025-11-28, 2025-12-24 and 2025-12-25, because `parsed.json` marks the Christmas notice `"unparsed": true` and its stacked sub-headers break the store's extractor. Those three rows were re-derived by hand from that notice's bytes, and the same pass re-checked the other nine.

### 2026

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2026-01-01 | closed | `New Year's Day,2026-01-01,None,5:00 PM (Thu) to 8:30 AM (Fri)` | `CBOE-HOURS-USFUT-2026` | T1 | Cboe event date 2026-01-01; the only block printed is the Thursday-evening leg, which belongs to trade date 2026-01-02 |
| 2026-01-19 | closed | No separate holiday trade date | `CBOE-SU-2026-MLK` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2026-01-20 | replacement blocks | Sunday 17:00 to Monday 10:30 ETH, Monday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2026-MLK` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2026-02-16 | closed | No separate holiday trade date | `CBOE-SU-2026-PRESIDENTS` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2026-02-17 | replacement blocks | Sunday 17:00 to Monday 10:30 ETH, Monday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2026-PRESIDENTS` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2026-04-03 | closed | No separate holiday trade date | `CBOE-SU-2026-GOOD-FRIDAY` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2026-04-06 | replacement blocks | Thursday 17:00 to Friday 08:30 ETH, Sunday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2026-GOOD-FRIDAY` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2026-05-25 | closed | No separate Memorial Day trade date | `CBOE-SU-2026-MEMORIAL` | T1 | The notice assigns the holiday session to Tuesday. |
| 2026-05-26 | replacement blocks | Sun 17:00–Mon 10:30 ETH; Mon 17:00–Tue 08:30 ETH; Tue 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2026-MEMORIAL` | T1 | The dated notice assigns both legs to Tuesday. The Sunday and Monday queues begin conservatively at 16:00:06 and 16:45:06 CT. |
| 2026-06-19 | closed | No separate holiday trade date | `CBOE-SU-2026-JUNETEENTH` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2026-06-22 | replacement blocks | Thursday 17:00 to Friday 10:30 ETH, Sunday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2026-JUNETEENTH` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2026-07-03 | closed | No separate holiday trade date | `CBOE-SU-2026-INDEPENDENCE` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2026-07-06 | replacement blocks | Thursday 17:00 to Friday 10:30 ETH, Sunday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2026-INDEPENDENCE` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2026-09-07 | closed | No separate holiday trade date | `CBOE-SU-2026-LABOR` | T1 | The VX/VXM timetable assigns both extended intervals to the next business day. |
| 2026-09-08 | replacement blocks | Sunday 17:00 to Monday 10:30 ETH, Monday 17:00 to 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-SU-2026-LABOR` | T1 | The dated notice's trade-date row spans both overnight legs. The standing 2021 schedule supplies the queues. |
| 2026-11-26 | closed | `Trade Date: Friday, November 27, 2026` | `CBOE-SU-2026-THANKSGIVING` | T1 | No Thursday trade date; the trading that occurs on Thursday belongs to Friday. |
| 2026-11-27 | replacement blocks | `5:00 PM` Wed → `10:30 AM` Thu; `5:00 PM` Thu → `8:30 AM` Fri; `8:30 AM` Fri → `12:15 PM` Fri (all CT) | `CBOE-SU-2026-THANKSGIVING` | T1 | The sole Trade Date cell spans all three calendar columns. The existing CFE weekday pre-open begins conservatively at 16:45:06 CT on both evenings, ahead of each published 17:00 CT matching start. |
| 2026-12-24 | early close | `Christmas Early Close,2026-12-24,08:30:00 - 12:15:00,5:00 PM (Wed) to 8:30 AM (Thu)` — 12:15 CT | `CBOE-HOURS-USFUT-2026` | T1 | Cboe event date 2026-12-24; no Thursday-evening leg is printed because trade date 2026-12-25 is closed |
| 2026-12-25 | closed | `Christmas Day,2026-12-25,None,None` | `CBOE-HOURS-USFUT-2026` | T1 | Cboe event date 2026-12-25; both columns empty |

### 2027

Retrieved 2026-11-03 01:57 UTC: the hours page now carries the 2027 schedule and its CSV twin (`https://www.cboe.com/us/futures/holidays/csv/`, `# Generated: 2026:11:02 16:08:24`, sha256 `4b510832269ef6329be6b0105ee5faf0a11d26528a1b54d6f4001034526de1cc`) prints the same eleven rows.

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2027-01-01 | closed | `New Year's Day,2027-01-01,None,None` | `CBOE-HOURS-USFUT-2027` | T1 | both columns empty |
| 2027-01-18 | closed | annual schedule gives the holiday ETH interval | `CBOE-HOURS-USFUT-2027` | T1 | Rule 1202 assigns holiday trading to the next business day, 2027-01-19. |
| 2027-01-19 | replacement blocks | Sunday 17:00 through Monday 10:30 ETH, Monday 17:00 through 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-HOURS-USFUT-2027` | T1 | Rule 1202 combines the holiday ETH interval and the regular business day. |
| 2027-02-15 | closed | annual schedule gives the holiday ETH interval | `CBOE-HOURS-USFUT-2027` | T1 | Rule 1202 assigns holiday trading to the next business day, 2027-02-16. |
| 2027-02-16 | replacement blocks | Sunday 17:00 through Monday 10:30 ETH, Monday 17:00 through 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-HOURS-USFUT-2027` | T1 | Rule 1202 combines the holiday ETH interval and the regular business day. |
| 2027-03-26 | closed | `Good Friday,2027-03-26,None,None` | `CBOE-HOURS-USFUT-2027` | T1 | both columns empty; no Friday matching interval to assign to the following Monday |
| 2027-05-31 | closed | annual schedule gives the holiday ETH interval | `CBOE-HOURS-USFUT-2027` | T1 | Rule 1202 assigns holiday trading to the next business day, 2027-06-01. |
| 2027-06-01 | replacement blocks | Sunday 17:00 through Monday 10:30 ETH, Monday 17:00 through 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-HOURS-USFUT-2027` | T1 | Rule 1202 combines the holiday ETH interval and the regular business day. |
| 2027-06-18 | closed | annual schedule gives the holiday ETH interval | `CBOE-HOURS-USFUT-2027` | T1 | Rule 1202 assigns holiday trading to the next business day, 2027-06-21. |
| 2027-06-21 | replacement blocks | Thursday 17:00 through Friday 10:30 ETH, Sunday 17:00 through 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-HOURS-USFUT-2027` | T1 | Rule 1202 combines the holiday ETH interval and the regular business day. |
| 2027-07-05 | closed | annual schedule gives the holiday ETH interval | `CBOE-HOURS-USFUT-2027` | T1 | Rule 1202 assigns holiday trading to the next business day, 2027-07-06. |
| 2027-07-06 | replacement blocks | Sunday 17:00 through Monday 10:30 ETH, Monday 17:00 through 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-HOURS-USFUT-2027` | T1 | Rule 1202 combines the holiday ETH interval and the regular business day. |
| 2027-09-06 | closed | annual schedule gives the holiday ETH interval | `CBOE-HOURS-USFUT-2027` | T1 | Rule 1202 assigns holiday trading to the next business day, 2027-09-07. |
| 2027-09-07 | replacement blocks | Sunday 17:00 through Monday 10:30 ETH, Monday 17:00 through 08:30 ETH, 08:30–15:00 RTH and 15:00–16:00 ETH (CT) | `CBOE-HOURS-USFUT-2027` | T1 | Rule 1202 combines the holiday ETH interval and the regular business day. |
| 2027-11-25 | closed | annual schedule lists the two ETH legs on the holiday line | `CBOE-HOURS-USFUT-2027` | T1 | Rule 1202 assigns holiday trading to the next business day, Friday 2027-11-26. |
| 2027-11-26 | replacement blocks | Wednesday 17:00 through Thursday 10:30 ETH, Thursday 17:00 through Friday 08:30 ETH, Friday 08:30–12:15 RTH (CT) | `CBOE-HOURS-USFUT-2027` | T1 | The two ETH legs and the Friday regular session use Rule 1202’s Friday trade-date assignment. |
| 2027-12-24 | closed | `Christmas Day Observed,2027-12-24,None,None` | `CBOE-HOURS-USFUT-2027` | T1 | both columns empty |

**Historical Thanksgiving trade dates.** The 2015–2021 notices assign the holiday session to the next business day. The 2015–2017 circulars explicitly start Wednesday’s ETH at 15:30 CT and permit order entry during Thursday’s halt. The 2022–2025 notices print a single Friday trade date spanning both extended intervals. The 2018–2020 notices print a randomized Wednesday queue and a fixed Thursday queue; the 2021 notice marks both queues as randomized, and the later notices give matching hours without changing the standing queue schedule. The Memorial Day notices establish a single Tuesday trade date in 2015 and from 2017 through 2026. The 2018 notice gives the holiday’s modified hours and queues. The 2018 migration circular supplies Tuesday’s standing afternoon order-entry and trading phases. The earlier holiday order-entry phases and other holiday assignments are tracked in [#420](https://github.com/SharurTrading/exchange-hours-rs/issues/420).

**Interpretive steps, 2025.** The Independence Day notice's earlier trade date closes at 12:15 CT on July 3. The separate Thursday-evening session continues to 10:30 Friday and, together with Sunday's reopening, belongs to Monday July 7. The ordinary schedule supplies the order-entry boundaries.

**Gaps, 2026:** none inside the window. The 2027 schedule was published by 2026-11-03 UTC (`CBOE-HOURS-USFUT-2027`, CSV `# Generated: 2026:11:02 16:08:24`) with eleven holiday dispositions and six additional next-business-day rows; the window now ends 2027-12-31. **Closing condition for 2028:** the Cboe 2028 futures holiday schedule. Re-checked monthly per LAW-WATCH.

**Interpretive steps, 2027.** Rule 1202 assigns the 2027 abbreviated holiday ETH intervals to the next business day. For a Monday holiday that date is Tuesday, and for Juneteenth observed on Friday 2027-06-18 it is Monday 2027-06-21. The next business day's ordinary regular and post-regular sessions remain in the replacement. Sunday and weekday pre-open queues retain 16:00:06 and 16:45:06 CT respectively. The annual operator table prints both Thanksgiving ETH intervals on its November 25 line and Friday's regular interval on the November 26 line. The Thanksgiving footnote in Rule 1202 (`CBOE-CFE-RULEBOOK-2026-11-27`) assigns holiday trading to the next business day. The 2026 standalone notice illustrates the same assignment, and the 2027 table prints the same phase bounds.

**Interpretive steps, 2026.** The annual table labels the holiday by civil date and shows the extended and regular matching hours. The November 5 Thanksgiving notice names one trade date for the whole VX/VXM schedule, Friday 2026-11-27. For that holiday, the dated notice governs the assignment and agrees with the annual table on matching hours. Rule 1202 distinguishes the holiday session from a separate business day, and the prior CFE 2021-12-06 schedule identifies both weekday pre-open queues. The November notice lists matching phases and gives no change to those queues. No TAS close enters the VX/VXM outright replacement. The raw notice and rulebook are saved in the evidence store under `holidays/raw/cfe-thanksgiving-2026-11-27/`.

**2028 publication check, 2026-11-27 UTC.** The futures hours page still provides annual schedules only through 2027. The VX rulebook leaves the choice between the two Good Friday schedules to the exchange for each year and announces shortened holiday-eve hours by circular.

## Sources

Row review: 2026-08-22 (UTC) is the date the ledger row was last reviewed as a
whole. Per-source retrieval dates were not recorded before the 2026-09-12
migration; where a later targeted review, capture or document date is recorded
beside a source below, that date governs for that source, and dates are added
as each source is re-verified.

The documents below stand behind the row and behind the narrative moved below. All times are Chicago time.

- <https://cdn.cboe.com/resources/regulation/rule_filings/approved/2010/SR-CFE-2010-013.pdf> — Cboe SR-CFE-2010-013, the 2010-12-10 extended-session filing — T1.
- <https://cdn.cboe.com/resources/regulation/rule_filings/approved/2011/SR-CFE-2011-019.pdf> — Cboe SR-CFE-2011-019, the 2011-09-26 07:00 start — T1.
- <https://ir.cboe.com/news/news-details/2013/CBOE-Futures-Exchange-Announces-Launch-Dates-For-VIX-Futures-Extended-Trading-Hours-09-30-2013/default.aspx> — the 2013 phased-hours announcement, describing the predecessor 07:00–15:15 trading day and the exact phase shapes — T1.
- <https://ir.cboe.com/news/news-details/2014/2013-Trading-Volume-Reaches-New-All-Time-High-At-CBOE-Futures-Exchange-01-02-2014/default.aspx> — Cboe's year-end retrospective, recording the actual 2013-10-28 and 2013-11-04 launches — T1.
- <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2013-041.pdf> — Cboe IC13-041, pinning both 2013 phases and publishing the 15:29–15:30 weekday pre-open queue — T1.
- <https://cdn.cboe.com/resources/regulation/rule_filings/approved/2013/SR-CFE-2013-032.pdf> — Cboe SR-CFE-2013-032, the 2013 extended-hours filing — T1.
- <https://cdn.cboe.com/resources/regulation/rule_filings/approved/2013/SR-CFE-2013-034.pdf> — Cboe SR-CFE-2013-034, the 2013 extended-hours filing — T1.
- <https://cdn.cboe.com/resources/regulation/rule_filings/approved/2014/SR-CFE-2014-010.pdf> — Cboe SR-CFE-2014-010, introducing nearly-24-hour VX trading — T1.
- <https://ir.cboe.com/news/news-details/2014/CBOE-Futures-Exchange-Set-For-June-22-Launch-Of-24-Hour-VIX-Futures-Trading-06-09-2014/default.aspx> — the 2014 round-the-clock launch announcement — T1.
- <https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2014-036.pdf> — Cboe IC14-036, publishing the Sunday 16:15–17:00 pre-open and the retained 15:29–15:30 weekday pre-open — T1.
- <https://cdn.cboe.com/resources/regulation/circulars/regulatory/RG-CFE-2014-020.pdf> — Cboe RG-CFE-2014-020, pinning the launch to Sunday 2014-06-22 — T1.
- <https://cdn.cboe.com/resources/regulation/rule_filings/approved/2017/SR-CFE-2017-017.pdf> — Cboe SR-CFE-2017-017, the migration-era phase enumeration — T1.
- <https://cdn.cboe.com/resources/regulation/circulars/regulatory/RG-CFE-2018-005.pdf> — Cboe RG-CFE-2018-005, confirming the migration completed Sunday 2018-02-25 for business date Monday 2018-02-26 — T1.
- <https://cdn.cboe.com/resources/release_notes/2018/Change-to-CFE-Pre-Open-Time-for-TAS-Contracts-and-Order-Submission-Commencement-Times.pdf> — Cboe C2018071603, the 2018-08-12 TAS queue-commencement change — T1.
- <https://cdn.cboe.com/resources/regulation/rule_filings/pending/2021/21-028-VX-VXM-and-AMERIBOR-Trading-Hours.pdf> — rule certification CFE-2021-028 behind Cboe notice C2021102603, the current queues and trading phases — T1.
- <https://www.cboe.com/about/hours/us-futures> — CFE trading hours, the current-schedule monitoring entry point — T1.
- <https://www.cboe.com/tradable-products/vix/vix-futures/specifications> — VIX futures specifications — T1.
- <https://www.cboe.com/markets/us/futures/regulation/circulars/cfe/regulatory/> — CFE regulatory circulars, the watch channel — T1.

## Gaps and residual risks

- **Historical order entry (#420).** IC12-59 of 2012-10-05 says orders
  may first be submitted at `6:15 a.m. (CT)` each trading day. IC13-034
  of 2013-09-12 repeats that boundary and warns that full pre-open can
  follow the nominal start. Neither dates the introduction of the queue.
  The standing profile omits that queue, including before the 2012-10-31
  reopening. IC13-041 also specifies morning pre-opens of 06:15–07:00
  and 01:15–02:00 CT in the two 2013 expansion phases. The normal-week
  table currently models only the afternoon queue for those phases.
  A dated onset and the corresponding historical order-entry rules,
  including the admission of orders during overnight halts, would
  complete this record. The matching hours are unaffected.
- **Randomized queue starts are modelled conservatively, not exactly.** From
  2018-02-25 CFE begins each opening queue at a randomized instant within three
  seconds of the nominal boundary, and from 2018-08-12 within six seconds for
  TAS contracts. The profile publishes the latest acceptance edge
  (16:00:03 / 16:45:03, then 16:00:06 / 16:45:06 CT) because each queue follows a
  closed or suspended period, so a caller never sees an open queue that CFE had
  not yet started. No source states a per-contract instant, and none is claimed.
- **Scope.** The `cfe` venue default is specifically VIX futures. Any other CFE
  contract family needs its own review and its own profile; a listing venue is
  not a venue-wide clock.

## Module narrative (moved from src/calendar/schedules/futures/us/cfe.rs on 2026-09-12 UTC)

CFE (VIX) — current schedule, effective 2021-12-06.

RTH is 08:30–15:00 CT. ETH runs 15:00–16:00 and, from Sunday plus
Monday–Thursday, 17:00–08:30. Order-entry queues run Sunday 16:00–17:00 and
Monday–Thursday 16:45–17:00, with starts randomized through six seconds after
the nominal boundary. Because each queue follows a closed/suspended period,
the profile uses the conservative latest 16:00:06 and 16:45:06 edges. The
change removed the former 15:15–15:30 queue and 15:00–15:15 RTH segment.

Sources: Cboe notice C2021102603, effective 2021-12-06; rule certification
CFE-2021-028 (all times in Chicago time).
<https://cdn.cboe.com/resources/regulation/rule_filings/pending/2021/21-028-VX-VXM-and-AMERIBOR-Trading-Hours.pdf>

ORDER-ENTRY CLASSIFICATION. The notice quoted above calls the Sunday
16:00-17:00 and Monday-Thursday 16:45-17:00 windows "order-entry queues":
CFE accepts non-market orders that cannot execute until trading resumes at
17:00, so no trade can print inside them. They are `order_entry`. The
15:00-16:00 and 17:00-08:30 ETH windows match and stay in `extended`.

At the January-2010 audit floor, VX traded 08:30-15:15 CT. CFE then
introduced a 07:20-08:30 extended session effective 2010-12-10 and moved
that start to 07:00 effective 2011-09-26. The filings state both day-level
effective dates and preserve the 08:30-15:15 regular session.
<https://cdn.cboe.com/resources/regulation/rule_filings/approved/2010/SR-CFE-2010-013.pdf>
<https://cdn.cboe.com/resources/regulation/rule_filings/approved/2011/SR-CFE-2011-019.pdf>

CFE expanded VX hours in two phases during 2013. Its announcement describes
the predecessor 07:00–15:15 trading day and the exact phase shapes; Cboe's
year-end retrospective records the actual launches as 2013-10-28 for the
Monday–Thursday 15:30–16:15 session and 2013-11-04 for the move from a 07:00
to a 02:00 morning open. IC13-041 pins those phases to 2013-10-28 and
2013-11-04 and publishes the 15:29–15:30 Monday–Thursday pre-open queue in
both. RTH remained 08:30–15:15 throughout.
<https://ir.cboe.com/news/news-details/2013/CBOE-Futures-Exchange-Announces-Launch-Dates-For-VIX-Futures-Extended-Trading-Hours-09-30-2013/default.aspx>
<https://ir.cboe.com/news/news-details/2014/2013-Trading-Volume-Reaches-New-All-Time-High-At-CBOE-Futures-Exchange-01-02-2014/default.aspx>
<https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2013-041.pdf>
<https://cdn.cboe.com/resources/regulation/rule_filings/approved/2013/SR-CFE-2013-032.pdf>
<https://cdn.cboe.com/resources/regulation/rule_filings/approved/2013/SR-CFE-2013-034.pdf>

IC13-041 publishes 15:29-15:30 as a Monday-Thursday "pre-open queue" ahead of
the 15:30 session, so it accepts orders without matching and is `order_entry`.

CFE-2014-010 introduced nearly-24-hour VX trading on Sunday 2014-06-22.
IC14-036 publishes the resulting 16:15–17:00 Sunday pre-open and retained
15:29–15:30 weekday pre-open; RG-CFE-2014-020 pins the launch to that Sunday.
<https://cdn.cboe.com/resources/regulation/rule_filings/approved/2014/SR-CFE-2014-010.pdf>
<https://ir.cboe.com/news/news-details/2014/CBOE-Futures-Exchange-Set-For-June-22-Launch-Of-24-Hour-VIX-Futures-Trading-06-09-2014/default.aspx>
<https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2014-036.pdf>
<https://cdn.cboe.com/resources/regulation/circulars/regulatory/RG-CFE-2014-020.pdf>

IC14-036 names both the Sunday 16:15-17:00 phase and the retained 15:29-15:30
weekday phase as pre-opens: orders queue, nothing matches.

SR-CFE-2017-017 tied a revised VX schedule to CFE's system migration:
08:30–15:15 RTH, a 15:15–15:30 order-entry-only queue, 15:30–16:00 ETH, a
16:00–16:45 weekday suspension, a 16:45–17:00 queue, then 17:00–08:30 ETH.
Sunday has a 16:00–17:00 opening queue. The queues accept non-market orders
that cannot execute until trading resumes, so the crate classifies them as
`order_entry` under the order-entry-phase convention — `cfe.rs` puts all three
(the 15:15–15:30 weekday queue and the Sunday 16:00 and weekday 16:45 opening
queues) in `CFE_ORDER_ENTRY_2018_02_25`, never in `extended`. The new-system opening
queues begin at randomized instants through three seconds after the nominal
boundary, so their conservative edges are 16:00:03 and 16:45:03. RG18-005
confirms that the migration completed Sunday 2018-02-25, for business date
Monday 2018-02-26.
<https://cdn.cboe.com/resources/regulation/rule_filings/approved/2017/SR-CFE-2017-017.pdf>
<https://cdn.cboe.com/resources/regulation/circulars/regulatory/RG-CFE-2018-005.pdf>
The filing above enumerates the migration-era phases separately: RTH ends at
15:15, 15:15-15:30 is an "order-entry-only queue", 15:30-16:00 is ETH, and
the 16:00/16:45 opening queues run to the 17:00 ETH open. Only the two ETH
windows match, so the 15:15-15:30 queue is split out of the former merged
15:15-16:00 rule and joins the evening queues in `order_entry`.

C2018071603 changed TAS queue commencement to a randomized instant three to
six seconds after the nominal Sunday 16:00 and weekday 16:45 boundaries,
effective with the Sunday 2018-08-12 opening. Non-TAS queues remained within
zero to three seconds. The all-contract profile therefore advances its
conservative latest edge from three to six seconds on that opening day.
<https://cdn.cboe.com/resources/release_notes/2018/Change-to-CFE-Pre-Open-Time-for-TAS-Contracts-and-Order-Submission-Commencement-Times.pdf>
Only the queue-commencement seconds change here, so the matching grid is the
one `CFE_EXT_2018_02_25` already carries.

Row evidence — each revision's day-level effective date and the primary
source that states it (full quotations sit in the blocks above):

```text
  2010-12-10 "Cboe SR-CFE-2010-013"
    https://cdn.cboe.com/resources/regulation/rule_filings/approved/2010/SR-CFE-2010-013.pdf
  2011-09-26 "Cboe SR-CFE-2011-019"
    https://cdn.cboe.com/resources/regulation/rule_filings/approved/2011/SR-CFE-2011-019.pdf
  2013-10-28 "Cboe IC13-041" and 2013-11-04 "Cboe IC13-041"
    https://cdn.cboe.com/resources/regulation/circulars/general/CFE-IC-2013-041.pdf
  2014-06-22 "Cboe RG-CFE-2014-020"
    https://cdn.cboe.com/resources/regulation/circulars/regulatory/RG-CFE-2014-020.pdf
  2018-02-25 "Cboe RG-CFE-2018-005"
    https://cdn.cboe.com/resources/regulation/circulars/regulatory/RG-CFE-2018-005.pdf
  2018-08-12 "Cboe C2018071603"
    https://cdn.cboe.com/resources/release_notes/2018/Change-to-CFE-Pre-Open-Time-for-TAS-Contracts-and-Order-Submission-Commencement-Times.pdf
  2021-12-06 "Cboe C2021102603"
    https://cdn.cboe.com/resources/regulation/rule_filings/pending/2021/21-028-VX-VXM-and-AMERIBOR-Trading-Hours.pdf
```

The 2018-02-25 tuple is keyed to the Sunday implementation; the revised
weekday hours first occur on CFE's Monday 2018-02-26 business date.
