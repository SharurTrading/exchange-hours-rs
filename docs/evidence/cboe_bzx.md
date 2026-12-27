<!-- SPDX-License-Identifier: MIT-0 -->

# `cboe_bzx` — evidence

- **Kind:** `Exchange`
- **Owner module:** [`cboe.rs`](../../src/calendar/schedules/equities/us/cboe.rs)
- **Source sets:** [`US-CBOE-EQUITIES`](../schedules/sources.md#us-cboe-equities)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-09-12 UTC)

Current venue envelope is 02:30–20:00. January-2010 trading, the exact 2014-12-02 06:00 queue onset, the 2016-05-25 matching start (the 06:00–08:00 queue narrowed to 06:00–07:00 as the 07:00 hour became tradeable), 2018 close extension, and 2025-05-01 02:30 queue change are date-aware. **Systems in scope (2026-09-02):** BZX Rule 11.1(a) makes the single order-capable envelope 02:30–20:00, matching the modeled grid; BZX Options is `cboe_bzx_options`. The BZX auctions and Cboe Market Close (Rule 11.28, 15:35 cut-off) are interior, and the pre-07:00 order-type restrictions limit eligibility without closing the venue. No discrepancy.

## Revision rows

- 2014-12-02 — T1 — BATS-QUEUE-2014 — the 06:00 order-acceptance queue opens ahead of 08:00 matching.
- 2016-05-25 — T1 — Bats release note 2016 7am matching — matching and routing start at 07:00, so the queue narrows to 06:00–07:00.
- 2018-07-30 — T1 — Bats release note 2018 8pm post-market — the post-market close extends to 20:00.
- 2025-05-01 — T1 — CBOE-BZX-2025 — the queue moves to 02:30 and the active session to 04:00.

### Historical trading hours

**Reviewed 2026-12-27 UTC.** The final BATS postponement notice
`BATS-QUEUE-2014` names 2014-12-02 for BZX and 2014-12-01 for BYX.
Page 1 specifies 06:00 ET order acceptance and 08:00 trading, pending
SEC approval. The subsequent operator notice `BATS-MATCH-2016` confirms
both were in production before the 2016-05-25 BZX change to 07:00
matching. This discharges the earlier condition under LAW-PRIMARY-SOURCES.

SEC 34-73745 describes the proposal for 06:00 acceptance. Its December 4
publication date does not identify the launch. Page 2 mentions accepting
orders until 20:00, but the operator’s 2016 timetable gives BZX and BYX
a 17:00 post-market close and assigns 20:00 to EDGA and EDGX. Notice
`C2018060700` independently confirms the previous 17:00 close and dates
the BZX extension to 20:00 on 2018-07-30. Those operating schedules govern.
Cboe’s 2025-04-25 newsletter (`CBOE-BZX-2025`, page 1) expressly dates
the 02:30 queue and 04:00 early trading to 2025-05-01.

The following files were captured 2026-12-27 UTC under
`reviews/2026-12-27-sweep/bzx/`.

| File | Operator notice | Tier | sha256 |
|---|---|---|---|
| `BATS-QUEUE-2014.pdf` | <https://cdn.cboe.com/resources/release_notes/2014/BATS-BYX-Exchange-and-BZX-Exchange-Feature-Release-Postponed-Until-December-2014.pdf> | T1 | `02128ea5cb1b598cfebb3ea982cdfaea3a8907a789ababac81e5171b306f9314` |
| `BATS-MATCH-2016.pdf` | <https://cdn.cboe.com/resources/release_notes/2016/Update-Bats-to-Begin-Equity-Order-Matching-and-Routing-at-7-am-ET.pdf> | T1 | `97fc953ee5aa4242c03fda9a854578c7535b586e21ccf2003a904c9343050159` |
| `C2018060700.pdf` | <https://cdn.cboe.com/resources/release_notes/2018/BZX-Exchange-and-BYX-Exchange-to-Extend-Post-Market-Session-Hours-to-8PM-ET.pdf> | T1 | `f1ca8c08cc91e84f9f9f900a98ebd6b8c40a67b6952aa0bfad08a5d3571f4005` |
| `CBOE-BZX-2025.pdf` | <https://cdn.cboe.com/resources/trader_news/2025/Trader-E-News-4-25-2025.pdf> | T1 | `ad1a4e3d7070dc9fdd50140f74350d21fb059e9fdc27d323f14dfd9ae0717d5d` |

## Sources

Per-source retrieval dates were not recorded before the 2026-09-12
migration; where a later targeted review, capture or document date is recorded
beside a source below, that date governs for that source, and dates are added
as each source is re-verified.

- <https://www.cboe.com/about/hours/> — Cboe's hours and holidays table, the current 02:30–20:00 envelope and its "Early Order Acceptance" phase.
- <https://www.cboe.com/markets/us/equities/membership> — the US equities rule-book hub behind BZX Rule 11.1(a).
- <https://www.sec.gov/rules/sro/bats/2009/34-59963.pdf> — BZX's January-2010 baseline filing, 08:00–17:00 ET.
- <https://cdn.cboe.com/resources/release_notes/2014/BATS-BYX-Exchange-and-BZX-Exchange-Feature-Release-Postponed-Until-December-2014.pdf> — the operator's final 2014 queue rollout notice.
- <https://www.sec.gov/files/rules/sro/bats/2014/34-73745.pdf> — SEC 34-73745, the proposed 06:00 order acceptance rule. The BATS release supplies the production date.
- <https://cdn.cboe.com/resources/release_notes/2016/Update-Bats-to-Begin-Equity-Order-Matching-and-Routing-at-7-am-ET.pdf> — the 2016 release note moving matching and routing to 07:00 on staggered days.
- <https://cdn.cboe.com/resources/release_notes/2018/BZX-Exchange-and-BYX-Exchange-to-Extend-Post-Market-Session-Hours-to-8PM-ET.pdf> — the 2018 notice dating each 20:00 close extension.
- <https://res.cboe.com/insights/posts/u-s-cash-equities-may-highlights/> — Cboe's May 2025 insights post, which dates the 02:30 queue and 04:00 active session to 2025-05-01.
- <https://www.cboe.com/insights/posts/early-birds-and-night-owls-how-extended-trading-hours-are-reshaping-u-s-equities-markets-> — the companion Cboe insights post on extended hours.

## Holidays

**Coverage:** 2010-01-01..2027-12-31 (inclusive equity trade dates, ET).
The 2026-12-27 UTC review identified 170 full closures, 36 shortened
sessions and one early close with hours still withheld.

The [U.S. equities schedule updates](https://www.cboe.com/markets/us/equities/notices/schedule-update/2010)
provide the BATS and Cboe notices by publication year. The document ids
`BZX-SU-YYYY-NN` identify those publications in the source table below.
The store holds the new captures in `reviews/2026-12-27-sweep/cboe_bzx/`.
Original notices also covering other markets were reused from
`holidays/raw/cfe-2010-2025/{notices,live}/`. The BZX **equities** line
controls throughout, including notices shared with BYX, EDGA, EDGX or options.

- The August 2010 BATS U.S. Equities User Manual, §9, states “BATS will
  be closed in observance of the following holidays” and names all nine.
  Four have no separate notice in the recovered 2010 series. New Year,
  the third Mondays of January and February, and Good Friday give January 1,
  January 18, February 15 and April 2. The operator’s own daily file
  `CBOE-DAILY-2010` corroborates the full census. The 252 weekdays with
  positive BATS BZX (Z) volume leave precisely those four and the five
  other named holidays. The transitional rulebook’s general Saturday
  observance wording in Rule 11.1(b) cannot establish a 2010-12-31 closure.
  BZX actually traded 284,556,321 shares that Friday. The published
  2027 calendar likewise lists no closure on 2027-12-31.
- The annual 2012 BATS grid names three early closes. The two subsequent
  Sandy notices supersede the preliminary weather advisory and close
  October 29 and 30. National mourning closed 2018-12-05 and 2025-01-09.
  The 2022 Juneteenth notice identifies the first observance. The corrected
  2024 Labor Day schedule and the updated Carter schedule control.
  `C2021061701` keeps June 18 and 21, 2021 on ordinary hours.
  `C2021121601` confirms normal trading on 2021-12-31 despite New Year
  falling on a Saturday.
- On shortened dates the notices modify closing times. The opening,
  accepted-order queue and pre-market follow the applicable revision above.
  Regular trading ends at 13:00 ET. Through July 2018 post-market ends at
  14:00, with a specific exception in `BZX-SU-2012-03`. The text for
  Friday 2012-11-23 says the extended session “will end at 4PM ET”.
  The November 2017 notice gives 12:00 and 13:00 Central, equivalent to
  13:00 and 14:00 Eastern. The November and December 2018 notices give
  12:00 and 16:00 Central, equivalent to 13:00 and 17:00 Eastern.
  Later notices retain the 17:00 ET close.
- `CBOE-EQUITIES-2026-27` supplies the current and forward dates.
  `CBOE-62500` and `CBOE-62780` each specify the 13:00 regular and 17:00
  extended closes for the relevant 2026 date. The 2027 grid only says
  “Thanksgiving Early Close”. No earlier year determines its hours.

Review the calendar and schedule updates monthly. Confirm each forward date
by the preceding trading day, starting by 2026-12-31 for 2027-01-01.
Check the Thanksgiving notice by 2027-11-24 for the missing hours (#455).

### 2010

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2010-01-01 | closed | Closed | `BATS-2010-MANUAL` | T1 | New Year’s Day. |
| 2010-01-18 | closed | Closed | `BATS-2010-MANUAL` | T1 | Martin Luther King Jr. Day. |
| 2010-02-15 | closed | Closed | `BATS-2010-MANUAL` | T1 | Presidents Day. |
| 2010-04-02 | closed | Closed | `BATS-2010-MANUAL` | T1 | Good Friday. |
| 2010-05-31 | closed | Closed | `BZX-SU-2010-05` | T1 | Memorial Day. |
| 2010-07-05 | closed | Closed | `BZX-SU-2010-04` | T1 | Independence Day. |
| 2010-09-06 | closed | Closed | `BZX-SU-2010-03` | T1 | Labor Day. |
| 2010-11-25 | closed | Closed | `BZX-SU-2010-02` | T1 | Thanksgiving. |
| 2010-11-26 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `BZX-SU-2010-02` | T1 | After Thanksgiving. |
| 2010-12-24 | closed | Closed | `BZX-SU-2010-01` | T1 | Christmas. |

### 2011

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2011-01-17 | closed | Closed | `BZX-SU-2011-12` | T1 | Martin Luther King Jr. Day. |
| 2011-02-21 | closed | Closed | `BZX-SU-2011-09` | T1 | Presidents Day. |
| 2011-04-22 | closed | Closed | `BZX-SU-2011-08` | T1 | Good Friday. |
| 2011-05-30 | closed | Closed | `BZX-SU-2011-07` | T1 | Memorial Day. |
| 2011-07-04 | closed | Closed | `BZX-SU-2011-06` | T1 | Independence Day. |
| 2011-09-05 | closed | Closed | `BZX-SU-2011-05` | T1 | Labor Day. |
| 2011-11-24 | closed | Closed | `BZX-SU-2011-04` | T1 | Thanksgiving. |
| 2011-11-25 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `BZX-SU-2011-04` | T1 | After Thanksgiving. |
| 2011-12-26 | closed | Closed | `BZX-SU-2011-02` | T1 | Christmas. |

### 2012

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2012-01-02 | closed | Closed | `BZX-SU-2011-03` | T1 | New Year’s Day. |
| 2012-01-16 | closed | Closed | `BZX-SU-2011-03` | T1 | Martin Luther King Jr. Day. |
| 2012-02-20 | closed | Closed | `BZX-SU-2011-03` | T1 | Presidents Day. |
| 2012-04-06 | closed | Closed | `BZX-SU-2011-03` | T1 | Good Friday. |
| 2012-05-28 | closed | Closed | `BZX-SU-2011-03` | T1 | Memorial Day. |
| 2012-07-03 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `BZX-SU-2012-08` | T1 | Before Independence Day. |
| 2012-07-04 | closed | Closed | `BZX-SU-2011-03` | T1 | Independence Day. |
| 2012-09-03 | closed | Closed | `BZX-SU-2011-03` | T1 | Labor Day. |
| 2012-10-29 | closed | Closed | `BZX-SU-2012-05` | T1 | Hurricane Sandy. |
| 2012-10-30 | closed | Closed | `BZX-SU-2012-04` | T1 | Hurricane Sandy. |
| 2012-11-22 | closed | Closed | `BZX-SU-2011-03` | T1 | Thanksgiving. |
| 2012-11-23 | replacement blocks | 08:00, 09:30, 13:00, 16:00 | `BZX-SU-2012-03` | T1 | After Thanksgiving. |
| 2012-12-24 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `BZX-SU-2012-02` | T1 | Christmas Eve. |
| 2012-12-25 | closed | Closed | `BZX-SU-2011-03` | T1 | Christmas. |

### 2013

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2013-01-01 | closed | Closed | `BZX-SU-2012-01` | T1 | New Year’s Day. |
| 2013-01-21 | closed | Closed | `BZX-SU-2013-09` | T1 | Martin Luther King Jr. Day. |
| 2013-02-18 | closed | Closed | `BZX-SU-2013-08` | T1 | Presidents Day. |
| 2013-03-29 | closed | Closed | `BZX-SU-2013-07` | T1 | Good Friday. |
| 2013-05-27 | closed | Closed | `BZX-SU-2013-06` | T1 | Memorial Day. |
| 2013-07-03 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `BZX-SU-2013-05` | T1 | Before Independence Day. |
| 2013-07-04 | closed | Closed | `BZX-SU-2013-05` | T1 | Independence Day. |
| 2013-09-02 | closed | Closed | `BZX-SU-2013-04` | T1 | Labor Day. |
| 2013-11-28 | closed | Closed | `BZX-SU-2013-03` | T1 | Thanksgiving. |
| 2013-11-29 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `BZX-SU-2013-03` | T1 | After Thanksgiving. |
| 2013-12-24 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `BZX-SU-2013-02` | T1 | Christmas Eve. |
| 2013-12-25 | closed | Closed | `BZX-SU-2013-02` | T1 | Christmas. |

### 2014

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2014-01-01 | closed | Closed | `BZX-SU-2013-01` | T1 | New Year’s Day. |
| 2014-01-20 | closed | Closed | `BZX-SU-2014-09` | T1 | Martin Luther King Jr. Day. |
| 2014-02-17 | closed | Closed | `BZX-SU-2014-08` | T1 | Presidents Day. |
| 2014-04-18 | closed | Closed | `BZX-SU-2014-07` | T1 | Good Friday. |
| 2014-05-26 | closed | Closed | `BZX-SU-2014-06` | T1 | Memorial Day. |
| 2014-07-03 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `BZX-SU-2014-05` | T1 | Before Independence Day. |
| 2014-07-04 | closed | Closed | `BZX-SU-2014-05` | T1 | Independence Day. |
| 2014-09-01 | closed | Closed | `BZX-SU-2014-04` | T1 | Labor Day. |
| 2014-11-27 | closed | Closed | `BZX-SU-2014-03` | T1 | Thanksgiving. |
| 2014-11-28 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `BZX-SU-2014-03` | T1 | After Thanksgiving. |
| 2014-12-24 | replacement blocks | 06:00, 08:00, 09:30, 13:00, 14:00 | `BZX-SU-2014-02` | T1 | Christmas Eve. |
| 2014-12-25 | closed | Closed | `BZX-SU-2014-02` | T1 | Christmas. |

### 2015

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2015-01-01 | closed | Closed | `BZX-SU-2014-01` | T1 | New Year’s Day. |
| 2015-01-19 | closed | Closed | `BZX-SU-2015-09` | T1 | Martin Luther King Jr. Day. |
| 2015-02-16 | closed | Closed | `BZX-SU-2015-08` | T1 | Presidents Day. |
| 2015-04-03 | closed | Closed | `BZX-SU-2015-07` | T1 | Good Friday. |
| 2015-05-25 | closed | Closed | `BZX-SU-2015-06` | T1 | Memorial Day. |
| 2015-07-03 | closed | Closed | `BZX-SU-2015-05` | T1 | Independence Day. |
| 2015-09-07 | closed | Closed | `BZX-SU-2015-04` | T1 | Labor Day. |
| 2015-11-26 | closed | Closed | `BZX-SU-2015-03` | T1 | Thanksgiving. |
| 2015-11-27 | replacement blocks | 06:00, 08:00, 09:30, 13:00, 14:00 | `BZX-SU-2015-03` | T1 | After Thanksgiving. |
| 2015-12-24 | replacement blocks | 06:00, 08:00, 09:30, 13:00, 14:00 | `BZX-SU-2015-02` | T1 | Christmas Eve. |
| 2015-12-25 | closed | Closed | `BZX-SU-2015-02` | T1 | Christmas. |

### 2016

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2016-01-01 | closed | Closed | `BZX-SU-2015-01` | T1 | New Year’s Day. |
| 2016-01-18 | closed | Closed | `BZX-SU-2016-09` | T1 | Martin Luther King Jr. Day. |
| 2016-02-15 | closed | Closed | `BZX-SU-2016-08` | T1 | Presidents Day. |
| 2016-03-25 | closed | Closed | `BZX-SU-2016-07` | T1 | Good Friday. |
| 2016-05-30 | closed | Closed | `BZX-SU-2016-06` | T1 | Memorial Day. |
| 2016-07-04 | closed | Closed | `BZX-SU-2016-05` | T1 | Independence Day. |
| 2016-09-05 | closed | Closed | `BZX-SU-2016-04` | T1 | Labor Day. |
| 2016-11-24 | closed | Closed | `BZX-SU-2016-03` | T1 | Thanksgiving. |
| 2016-11-25 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 14:00 | `BZX-SU-2016-03` | T1 | After Thanksgiving. |
| 2016-12-26 | closed | Closed | `BZX-SU-2016-02` | T1 | Christmas. |

### 2017

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2017-01-02 | closed | Closed | `BZX-SU-2016-01` | T1 | New Year’s Day. |
| 2017-01-16 | closed | Closed | `BZX-SU-2017-08` | T1 | Martin Luther King Jr. Day. |
| 2017-02-20 | closed | Closed | `BZX-SU-2017-07` | T1 | Presidents Day. |
| 2017-04-14 | closed | Closed | `BZX-SU-2017-06` | T1 | Good Friday. |
| 2017-05-29 | closed | Closed | `BZX-SU-2017-05` | T1 | Memorial Day. |
| 2017-07-03 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 14:00 | `BZX-SU-2017-04` | T1 | Before Independence Day. |
| 2017-07-04 | closed | Closed | `BZX-SU-2017-04` | T1 | Independence Day. |
| 2017-09-04 | closed | Closed | `BZX-SU-2017-03` | T1 | Labor Day. |
| 2017-11-23 | closed | Closed | `BZX-SU-2017-02` | T1 | Thanksgiving. |
| 2017-11-24 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 14:00 | `BZX-SU-2017-02` | T1 | After Thanksgiving. |
| 2017-12-25 | closed | Closed | `BZX-SU-2017-01` | T1 | Christmas. |

### 2018

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2018-01-01 | closed | Closed | `BZX-SU-2017-01` | T1 | New Year’s Day. |
| 2018-01-15 | closed | Closed | `BZX-SU-2018-09` | T1 | Martin Luther King Jr. Day. |
| 2018-02-19 | closed | Closed | `BZX-SU-2018-08` | T1 | Presidents Day. |
| 2018-03-30 | closed | Closed | `BZX-SU-2018-07` | T1 | Good Friday. |
| 2018-05-28 | closed | Closed | `BZX-SU-2018-06` | T1 | Memorial Day. |
| 2018-07-03 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 14:00 | `BZX-SU-2018-05` | T1 | Before Independence Day. |
| 2018-07-04 | closed | Closed | `BZX-SU-2018-05` | T1 | Independence Day. |
| 2018-09-03 | closed | Closed | `BZX-SU-2018-04` | T1 | Labor Day. |
| 2018-11-22 | closed | Closed | `BZX-SU-2018-03` | T1 | Thanksgiving. |
| 2018-11-23 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 17:00 | `BZX-SU-2018-03` | T1 | After Thanksgiving. |
| 2018-12-05 | closed | Closed | `BZX-SU-2018-02` | T1 | National Day of Mourning. |
| 2018-12-24 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 17:00 | `BZX-SU-2018-01` | T1 | Christmas Eve. |
| 2018-12-25 | closed | Closed | `BZX-SU-2018-01` | T1 | Christmas. |

### 2019

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2019-01-01 | closed | Closed | `BZX-SU-2018-01` | T1 | New Year’s Day. |
| 2019-01-21 | closed | Closed | `BZX-SU-2019-08` | T1 | Martin Luther King Jr. Day. |
| 2019-02-18 | closed | Closed | `BZX-SU-2019-07` | T1 | Presidents Day. |
| 2019-04-19 | closed | Closed | `BZX-SU-2019-06` | T1 | Good Friday. |
| 2019-05-27 | closed | Closed | `BZX-SU-2019-05` | T1 | Memorial Day. |
| 2019-07-03 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 17:00 | `BZX-SU-2019-04` | T1 | Before Independence Day. |
| 2019-07-04 | closed | Closed | `BZX-SU-2019-04` | T1 | Independence Day. |
| 2019-09-02 | closed | Closed | `BZX-SU-2019-03` | T1 | Labor Day. |
| 2019-11-28 | closed | Closed | `BZX-SU-2019-02` | T1 | Thanksgiving. |
| 2019-11-29 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 17:00 | `BZX-SU-2019-02` | T1 | After Thanksgiving. |
| 2019-12-24 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 17:00 | `BZX-SU-2019-01` | T1 | Christmas Eve. |
| 2019-12-25 | closed | Closed | `BZX-SU-2019-01` | T1 | Christmas. |

### 2020

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2020-01-01 | closed | Closed | `BZX-SU-2019-01` | T1 | New Year’s Day. |
| 2020-01-20 | closed | Closed | `BZX-SU-2020-08` | T1 | Martin Luther King Jr. Day. |
| 2020-02-17 | closed | Closed | `BZX-SU-2020-07` | T1 | Presidents Day. |
| 2020-04-10 | closed | Closed | `BZX-SU-2020-06` | T1 | Good Friday. |
| 2020-05-25 | closed | Closed | `BZX-SU-2020-05` | T1 | Memorial Day. |
| 2020-07-03 | closed | Closed | `BZX-SU-2020-04` | T1 | Independence Day. |
| 2020-09-07 | closed | Closed | `BZX-SU-2020-03` | T1 | Labor Day. |
| 2020-11-26 | closed | Closed | `BZX-SU-2020-02` | T1 | Thanksgiving. |
| 2020-11-27 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 17:00 | `BZX-SU-2020-02` | T1 | After Thanksgiving. |
| 2020-12-24 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 17:00 | `BZX-SU-2020-01` | T1 | Christmas Eve. |
| 2020-12-25 | closed | Closed | `BZX-SU-2020-01` | T1 | Christmas. |

### 2021

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2021-01-01 | closed | Closed | `BZX-SU-2020-01` | T1 | New Year’s Day. |
| 2021-01-18 | closed | Closed | `BZX-SU-2021-10` | T1 | Martin Luther King Jr. Day. |
| 2021-02-15 | closed | Closed | `BZX-SU-2021-09` | T1 | Presidents Day. |
| 2021-04-02 | closed | Closed | `BZX-SU-2021-08` | T1 | Good Friday. |
| 2021-05-31 | closed | Closed | `BZX-SU-2021-07` | T1 | Memorial Day. |
| 2021-07-05 | closed | Closed | `BZX-SU-2021-05` | T1 | Independence Day. |
| 2021-09-06 | closed | Closed | `BZX-SU-2021-04` | T1 | Labor Day. |
| 2021-11-25 | closed | Closed | `BZX-SU-2021-02` | T1 | Thanksgiving. |
| 2021-11-26 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 17:00 | `BZX-SU-2021-02` | T1 | After Thanksgiving. |
| 2021-12-24 | closed | Closed | `BZX-SU-2021-01` | T1 | Christmas. |

### 2022

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2022-01-17 | closed | Closed | `BZX-SU-2022-10` | T1 | Martin Luther King Jr. Day. |
| 2022-02-21 | closed | Closed | `BZX-SU-2022-09` | T1 | Presidents Day. |
| 2022-04-15 | closed | Closed | `BZX-SU-2022-08` | T1 | Good Friday. |
| 2022-05-30 | closed | Closed | `BZX-SU-2022-07` | T1 | Memorial Day. |
| 2022-06-20 | closed | Closed | `BZX-SU-2022-06` | T1 | Juneteenth. |
| 2022-07-04 | closed | Closed | `BZX-SU-2022-05` | T1 | Independence Day. |
| 2022-09-05 | closed | Closed | `BZX-SU-2022-04` | T1 | Labor Day. |
| 2022-11-24 | closed | Closed | `BZX-SU-2022-03` | T1 | Thanksgiving. |
| 2022-11-25 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 17:00 | `BZX-SU-2022-03` | T1 | After Thanksgiving. |
| 2022-12-26 | closed | Closed | `BZX-SU-2022-02` | T1 | Christmas. |

### 2023

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2023-01-02 | closed | Closed | `BZX-SU-2022-01` | T1 | New Year’s Day. |
| 2023-01-16 | closed | Closed | `BZX-SU-2023-10` | T1 | Martin Luther King Jr. Day. |
| 2023-02-20 | closed | Closed | `BZX-SU-2023-09` | T1 | Presidents Day. |
| 2023-04-07 | closed | Closed | `BZX-SU-2023-08` | T1 | Good Friday. |
| 2023-05-29 | closed | Closed | `BZX-SU-2023-07` | T1 | Memorial Day. |
| 2023-06-19 | closed | Closed | `BZX-SU-2023-06` | T1 | Juneteenth. |
| 2023-07-03 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 17:00 | `BZX-SU-2023-05` | T1 | Before Independence Day. |
| 2023-07-04 | closed | Closed | `BZX-SU-2023-05` | T1 | Independence Day. |
| 2023-09-04 | closed | Closed | `BZX-SU-2023-04` | T1 | Labor Day. |
| 2023-11-23 | closed | Closed | `BZX-SU-2023-03` | T1 | Thanksgiving. |
| 2023-11-24 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 17:00 | `BZX-SU-2023-03` | T1 | After Thanksgiving. |
| 2023-12-25 | closed | Closed | `BZX-SU-2023-02` | T1 | Christmas. |

### 2024

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2024-01-01 | closed | Closed | `BZX-SU-2023-02` | T1 | New Year’s Day. |
| 2024-01-15 | closed | Closed | `BZX-SU-2023-01` | T1 | Martin Luther King Jr. Day. |
| 2024-02-19 | closed | Closed | `BZX-SU-2024-11` | T1 | Presidents Day. |
| 2024-03-29 | closed | Closed | `BZX-SU-2024-10` | T1 | Good Friday. |
| 2024-05-27 | closed | Closed | `BZX-SU-2024-09` | T1 | Memorial Day. |
| 2024-06-19 | closed | Closed | `BZX-SU-2024-08` | T1 | Juneteenth. |
| 2024-07-03 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 17:00 | `BZX-SU-2024-07` | T1 | Before Independence Day. |
| 2024-07-04 | closed | Closed | `BZX-SU-2024-07` | T1 | Independence Day. |
| 2024-09-02 | closed | Closed | `BZX-SU-2024-05` | T1 | Labor Day. |
| 2024-11-28 | closed | Closed | `BZX-SU-2024-04` | T1 | Thanksgiving. |
| 2024-11-29 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 17:00 | `BZX-SU-2024-04` | T1 | After Thanksgiving. |
| 2024-12-24 | replacement blocks | 06:00, 07:00, 09:30, 13:00, 17:00 | `BZX-SU-2024-03` | T1 | Christmas Eve. |
| 2024-12-25 | closed | Closed | `BZX-SU-2024-03` | T1 | Christmas. |

### 2025

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2025-01-01 | closed | Closed | `BZX-SU-2024-03` | T1 | New Year’s Day. |
| 2025-01-09 | closed | Closed | `CBOE-SU-2025-MOURNING` | T1 | National Day of Mourning. |
| 2025-01-20 | closed | Closed | `BZX-SU-2024-02` | T1 | Martin Luther King Jr. Day. |
| 2025-02-17 | closed | Closed | `BZX-SU-2025-09` | T1 | Presidents Day. |
| 2025-04-18 | closed | Closed | `BZX-SU-2025-08` | T1 | Good Friday. |
| 2025-05-26 | closed | Closed | `BZX-SU-2025-07` | T1 | Memorial Day. |
| 2025-06-19 | closed | Closed | `BZX-SU-2025-06` | T1 | Juneteenth. |
| 2025-07-03 | replacement blocks | 02:30, 04:00, 09:30, 13:00, 17:00 | `BZX-SU-2025-05` | T1 | Before Independence Day. |
| 2025-07-04 | closed | Closed | `BZX-SU-2025-05` | T1 | Independence Day. |
| 2025-09-01 | closed | Closed | `BZX-SU-2025-04` | T1 | Labor Day. |
| 2025-11-27 | closed | Closed | `BZX-SU-2025-03` | T1 | Thanksgiving. |
| 2025-11-28 | replacement blocks | 02:30, 04:00, 09:30, 13:00, 17:00 | `BZX-SU-2025-03` | T1 | After Thanksgiving. |
| 2025-12-24 | replacement blocks | 02:30, 04:00, 09:30, 13:00, 17:00 | `BZX-SU-2025-02` | T1 | Christmas Eve. |
| 2025-12-25 | closed | Closed | `BZX-SU-2025-02` | T1 | Christmas. |

### 2026

| Trade date | Kind | Operator statement or boundaries (ET) | Document | Tier | Reading |
|---|---|---|---|---|---|
| 2026-01-01 | closed | New Year’s Day | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2026-01-19 | closed | Martin Luther King Jr. Day | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2026-02-16 | closed | Presidents Day | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2026-04-03 | closed | Good Friday | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2026-05-25 | closed | Memorial Day | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2026-06-19 | closed | Juneteenth | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2026-07-03 | closed | Independence Day observed | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2026-09-07 | closed | Labor Day | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2026-11-26 | closed | Thanksgiving | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2026-11-27 | replacement blocks | 02:30, 04:00, 09:30, 13:00, 17:00 | `CBOE-62500` | T1 | Day after Thanksgiving. |
| 2026-12-24 | replacement blocks | 02:30, 04:00, 09:30, 13:00, 17:00 | `CBOE-62780` | T1 | Christmas Eve. |
| 2026-12-25 | closed | Christmas | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |

### 2027

| Trade date | Kind | Operator statement or boundaries (ET) | Document | Tier | Reading |
|---|---|---|---|---|---|
| 2027-01-01 | closed | New Year’s Day | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2027-01-18 | closed | Martin Luther King Jr. Day | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2027-02-15 | closed | Presidents Day | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2027-03-26 | closed | Good Friday | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2027-05-31 | closed | Memorial Day | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2027-06-18 | closed | Juneteenth observed | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2027-07-05 | closed | Independence Day observed | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2027-09-06 | closed | Labor Day | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2027-11-25 | closed | Thanksgiving | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |
| 2027-11-26 | unsourced | Thanksgiving Early Close | `CBOE-EQUITIES-2026-27` | T1 | Hours still required (#455). |
| 2027-12-24 | closed | Christmas observed | `CBOE-EQUITIES-2026-27` | T1 | All equity phases closed. |

### Documents

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `CBOE-EQUITIES-2026-27` | 2026-01-01 .. 2027-12-31 | <https://www.cboe.com/about/hours> | retrieved 2026-12-27 10:01 UTC | T1 | `bb2c9070b7b5f7cb099541ae8abf3024b4d3b0766744ae5d6f7fdb5bf2cb8452` |
| `CBOE-62500` | 2026-11-25 .. 2026-11-27 | <https://www.cboe.com/notices/content?id=62500> | retrieved 2026-12-27 10:01 UTC | T1 | `2afa8cfdee9ed72a95f30312604183aefed5230c46c00b888dcd81d4c3a52d11` |
| `CBOE-62780` | 2026-12-24 .. 2027-01-04 | <https://www.cboe.com/notices/content/?id=62780> | retrieved 2026-12-27 10:01 UTC | T1 | `376c796603f3f61b11a0c204bdd5b44bf1f1ca7503d3b4541c8316acf0b73dc3` |
| `BATS-2010-MANUAL` | 2010-01-01 .. 2010-04-02 | <https://cdn.cboe.com/resources/membership/BATS_US_Equities_User_Manual.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `c88eaa3eb1a79b419c212808a78e0c41104d1a97557d648e2caeb2291ce2c24e` |
| `BZX-SU-2010-05` | 2010-05-31 | <https://cdn.cboe.com/resources/schedule_update/2010/BATS-Holiday-Reminder-Memorial-Day.pdf> | retrieved 2026-12-27 10:12 UTC | T1 | `fc77b6716075d2b49b7e748271655969413fb71c160f9ceaa5d9d63cd317165f` |
| `BZX-SU-2010-04` | 2010-07-05 | <https://cdn.cboe.com/resources/schedule_update/2010/BATS-Exchange-BZX-Holiday-Reminder-Independence-Day-Observed-.pdf> | retrieved 2026-12-27 10:12 UTC | T1 | `ca1c77eecd219f42d3f89c3a3cf4f7b8a42cbf0ce5b3a11c997fffcc77ef3957` |
| `BZX-SU-2010-03` | 2010-09-06 | <https://cdn.cboe.com/resources/schedule_update/2010/BATS-Exchange-BZX-Holiday-Reminder-Labor-Day.pdf> | retrieved 2026-12-27 10:12 UTC | T1 | `08ba37538389134e2f195e83faca363163dd7a2b6bdf8e56f60d27cfe410fc3e` |
| `BZX-SU-2010-02` | 2010-11-25 .. 2010-11-26 | <https://cdn.cboe.com/resources/schedule_update/2010/BATS-Holiday-Reminder-Closed-on-Thursday-November-25-2010-and-Closing-Early-on-Friday-November-26-2010.pdf> | retrieved 2026-12-27 10:12 UTC | T1 | `1418d10c444f825436d5ee87e2a7af0ce49c235a1821ae9dbb96a7bf26b1997d` |
| `BZX-SU-2010-01` | 2010-12-24 | <https://cdn.cboe.com/resources/schedule_update/2010/BATS-Holiday-Reminder-Closed-on-Friday-December-24-2010-in-Observance-of-Christmas.pdf> | retrieved 2026-12-27 10:12 UTC | T1 | `b257c4c1dfeb18271e49329d624e6c7a26e0e10734fa1bb93e9cad85dec88149` |
| `BZX-SU-2011-12` | 2011-01-17 | <https://cdn.cboe.com/resources/schedule_update/2011/BATS-Holiday-Reminder-Martin-Luther-King-Jr-Day.pdf> | retrieved 2026-12-27 10:12 UTC | T1 | `53bd936f8474171aa3a5164b9ee179cc5c61b624c890f90b0c083d09812e7b1e` |
| `BZX-SU-2011-09` | 2011-02-21 | <https://cdn.cboe.com/resources/schedule_update/2011/BATS-Holiday-Reminder-Presidents-Day.pdf> | retrieved 2026-12-27 10:12 UTC | T1 | `617e4e04f94b67e543072239d5de055b97a64c52d68814b3783ce75f56471676` |
| `BZX-SU-2011-08` | 2011-04-22 | <https://cdn.cboe.com/resources/schedule_update/2011/BATS-Holiday-Reminder-Good-Friday.pdf> | retrieved 2026-12-27 10:12 UTC | T1 | `22091fd77f0e030c57b382109a1bf335fe3fd3f0cd042ce447acf05872a3a638` |
| `BZX-SU-2011-07` | 2011-05-30 | <https://cdn.cboe.com/resources/schedule_update/2011/BATS-Holiday-Reminder-Memorial-Day.pdf> | retrieved 2026-12-27 10:12 UTC | T1 | `5af64caa7da68c23efb9007e479b8fa8646761914d9b4b508e130186bcfba36e` |
| `BZX-SU-2011-06` | 2011-07-04 | <https://cdn.cboe.com/resources/schedule_update/2011/BATS-Holiday-Reminder-Independence-Day.pdf> | retrieved 2026-12-27 10:12 UTC | T1 | `8aa179691deaf4d15dafbb866f9397a33e5498659a6face60861c3bed90a0781` |
| `BZX-SU-2011-05` | 2011-09-05 | <https://cdn.cboe.com/resources/schedule_update/2011/BATS-Holiday-Reminder-Labor-Day.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `ed55db4b6389e2dbc803e7d6a69a3f39584aee04545d60f8c5cc76151ab9b1d1` |
| `BZX-SU-2011-04` | 2011-11-24 .. 2011-11-25 | <https://cdn.cboe.com/resources/schedule_update/2011/BATS-Holiday-Reminder-Closed-on-Thursday-November-24-2011-and-Closing-Early-on-Friday-November-25.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `b2ee38be50ee219cb0c1ff3c89a2db66423e836acd5f8375fc9a911cb71cf08b` |
| `BZX-SU-2011-02` | 2011-12-26 | <https://cdn.cboe.com/resources/schedule_update/2011/BATS-Holiday-Reminder-Closed-on-Monday-December-26-2011-in-Observance-of-Christmas.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `980caeeea340cbde9966e1669c677f8a5ba753e49a669bad66a31e00ffb3df67` |
| `BZX-SU-2011-03` | 2012-01-02 .. 2012-12-25 | <https://cdn.cboe.com/resources/schedule_update/2012/BATS-2012-Holiday-Schedule.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `7fd61a00ff4504be8831a6a25705be9a491b1cee351fe0b96730366b40c3265b` |
| `BZX-SU-2012-08` | 2012-07-03 | <https://cdn.cboe.com/resources/schedule_update/2012/BATS-Holiday-Reminder-Independence-Day-with-Early-Close-Tuesday-July-3-2012.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `feb0328d24621f78f87bbebec57eec9c5311419ea9995912da07a4d45013f8ca` |
| `BZX-SU-2012-05` | 2012-10-29 | <https://cdn.cboe.com/resources/schedule_update/2012/BATS-BYX-Exchange-BZX-Exchange-and-BATS-Options-Closed-on-Monday-October-29-2012-Due-to-Hurricane-Sandy.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `9b3fcb544885f6abd5da7e4de7dbba52b7d2508274fb93bf540f65e9d581e47a` |
| `BZX-SU-2012-04` | 2012-10-30 | <https://cdn.cboe.com/resources/schedule_update/2012/BATS-BYX-Exchange-BZX-Exchange-and-BATS-Options-Closed-on-Tuesday-October-30-2012-Due-to-Hurricane-Sandy.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `2c5e8199d75b85fb65f3626867e5fe74dda83dc0592cda431f61fc9e69c20192` |
| `BZX-SU-2012-03` | 2012-11-23 | <https://cdn.cboe.com/resources/schedule_update/2012/BATS-Holiday-Reminder-Closed-on-Thursday-November-22-2012-and-Closing-Early-on-Friday-November-23.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `a3fd8b8cada69cc89b6427725ffe025b3b09524a6d76731d65d3a256207be9d6` |
| `BZX-SU-2012-02` | 2012-12-24 | <https://cdn.cboe.com/resources/schedule_update/2012/BATS-Holiday-Reminder-Closing-Early-on-Monday-December-24-2012-and-Closed-on-Tuesday-December-25-.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `809067241ee1bc017898646f3d9ef3220672938107cd25b640fbf8450027527b` |
| `BZX-SU-2012-01` | 2013-01-01 | <https://cdn.cboe.com/resources/schedule_update/2012/BATS-Holiday-Reminder-Closed-on-Tuesday-January-1-2013.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `fc63c1d444b63b6eb22e1018190444d885932dd38b70160e6e7c38c43177e5b4` |
| `BZX-SU-2013-09` | 2013-01-21 | <https://cdn.cboe.com/resources/schedule_update/2013/BATS-Holiday-Reminder-MLK-Day.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `6ad4ed0686fbb0c979857af44a59b5c70703bb333c68287da4e17170e5775c34` |
| `BZX-SU-2013-08` | 2013-02-18 | <https://cdn.cboe.com/resources/schedule_update/2013/BATS-Holiday-Reminder-Presidents-Day.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `7be12c8f716d1031a0563e18ad6cab640bbb14c52f764d8ea633e6603137de70` |
| `BZX-SU-2013-07` | 2013-03-29 | <https://cdn.cboe.com/resources/schedule_update/2013/BATS-Holiday-Reminder-Good-Friday.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `2df2541b79180952b3218cf43845dbc85b49362deab429908b94217bb01a26a7` |
| `BZX-SU-2013-06` | 2013-05-27 | <https://cdn.cboe.com/resources/schedule_update/2013/BATS-Holiday-Reminder-Memorial-Day.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `4adb25e7348870f466a5c3f6162ef8951dddd63ae96f516dd054fc41ea104152` |
| `BZX-SU-2013-05` | 2013-07-03 .. 2013-07-04 | <https://cdn.cboe.com/resources/schedule_update/2013/BATS-Holiday-Reminder-Independence-Day-with-Early-Close-Wednesday-July-3-2013.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `e9fa87d013e618f436c873f3d4a23ccc74cdbcf804d370b892907b56057d7f94` |
| `BZX-SU-2013-04` | 2013-09-02 | <https://cdn.cboe.com/resources/schedule_update/2013/BATS-Holiday-Reminder-Labor-Day.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `18e94a9ef1db925d4c4980e51b68a80601c902d8a7e7efe26b0c3cbbf3ee72e0` |
| `BZX-SU-2013-03` | 2013-11-28 .. 2013-11-29 | <https://cdn.cboe.com/resources/schedule_update/2013/BATS-Holiday-Reminder-Closed-on-Thursday-November-28-2013-and-Closing-Early-on-Friday-November-29.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `7f2cfd42c9cead8e16bea4e49913fa001fa733f0b458d41719880f4a6d54b761` |
| `BZX-SU-2013-02` | 2013-12-24 .. 2013-12-25 | <https://cdn.cboe.com/resources/schedule_update/2013/BATS-Holiday-Reminder-Closing-Early-on-Tuesday-December-24-2013-and-Closed-on-Wednesday-December-25-.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `f9096b49d6d83dea201f81f0f86bfa832e66741cef99c6eafc10e5c5a2c44c85` |
| `BZX-SU-2013-01` | 2014-01-01 | <https://cdn.cboe.com/resources/schedule_update/2014/BATS-Holiday-Reminder-Closed-on-Wednesday-January-1-2014.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `f304b2892efc4ee899e10ee73e2d37f80f10a85ef90bdac62c2a284dad918470` |
| `BZX-SU-2014-09` | 2014-01-20 | <https://cdn.cboe.com/resources/schedule_update/2014/BATS-Holiday-Reminder-MLK-Day.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `57c0f792dd22db1944d8bf98a9d923bfd01e74dbf93c942705a35b3099708697` |
| `BZX-SU-2014-08` | 2014-02-17 | <https://cdn.cboe.com/resources/schedule_update/2014/BATS-Holiday-Reminder-Presidents-Day.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `8df098ce17a7b914967d47cf270893fd3c110d7ad6d17db3bef52bff8c966b74` |
| `BZX-SU-2014-07` | 2014-04-18 | <https://cdn.cboe.com/resources/schedule_update/2014/BATS-Holiday-Reminder-Good-Friday.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `79319859f623919497f6f2b37761c2e71fa29e8c10a9b117d115fd4d35317b34` |
| `BZX-SU-2014-06` | 2014-05-26 | <https://cdn.cboe.com/resources/schedule_update/2014/BATS-Holiday-Reminder-Memorial-Day.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `13c02c0d8baee6cf1423ef5fca3774bc90e80d2ec7ecc03bbe5b890ba2794392` |
| `BZX-SU-2014-05` | 2014-07-03 .. 2014-07-04 | <https://cdn.cboe.com/resources/schedule_update/2014/BATS-Holiday-Reminder-Independence-Day-with-Early-Close-Thursday-July-3-2014.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `6aa1ad15bbf37629b835027a2133b7b93ef232245885d3975c81dc47e3ede4f3` |
| `BZX-SU-2014-04` | 2014-09-01 | <https://cdn.cboe.com/resources/schedule_update/2014/BATS-Holiday-Reminder-Labor-Day.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `8c67fc341884f9a0589944167582f938c9ef1b3e11721b1d506a08aeffedc04e` |
| `BZX-SU-2014-03` | 2014-11-27 .. 2014-11-28 | <https://cdn.cboe.com/resources/schedule_update/2014/BATS-Holiday-Reminder-Closed-on-Thursday-November-27-2014-and-Closing-Early-on-Friday-November-28.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `78f69813127c68c980cfcf0677e6d87cabfb3e052b801037df1e3af548d088df` |
| `BZX-SU-2014-02` | 2014-12-24 .. 2014-12-25 | <https://cdn.cboe.com/resources/schedule_update/2014/BATS-Holiday-Reminder-Closing-Early-on-Wednesday-December-24-2014-and-Closed-on-Thursday-December-25.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `03604d126d917ed0e26a3ed3c2fe9e13a028a9d79c2c0e236f63cd1a32be46cb` |
| `BZX-SU-2014-01` | 2015-01-01 | <https://cdn.cboe.com/resources/schedule_update/2014/BATS-Holiday-Reminder-BATS-Holiday-Reminder-New-Year-s-Day.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `c800ddadc40159590fd983aaca939d39b45283fe6622f4e4ac2cb645a3fbc07b` |
| `BZX-SU-2015-09` | 2015-01-19 | <https://cdn.cboe.com/resources/schedule_update/2015/BATS-Holiday-Reminder-MLK-Day.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `ddae2288d8520e72bcf6f43d38040b2068cb2baa2c2e1b7a183909c21666ab7b` |
| `BZX-SU-2015-08` | 2015-02-16 | <https://cdn.cboe.com/resources/schedule_update/2015/BATS-Holiday-Reminder-Presidents-Day.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `9c9d81b03632c884611e6c26befd443f384868ea0497d33e9da2fc193a860af4` |
| `BZX-SU-2015-07` | 2015-04-03 | <https://cdn.cboe.com/resources/schedule_update/2015/BATS-Holiday-Reminder-Good-Friday-2015.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `25de1a495690e38ef6b019055eb5aa65ae8e4f53a6474467dcdad77e413f1ccc` |
| `BZX-SU-2015-06` | 2015-05-25 | <https://cdn.cboe.com/resources/schedule_update/2015/BATS-Holiday-Reminder-Memorial-Day-2015.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `effd1ef233b5a530894942a326fe8cca42fe5632cd437c6f313470a011101584` |
| `BZX-SU-2015-05` | 2015-07-03 | <https://cdn.cboe.com/resources/schedule_update/2015/BATS-Holiday-Reminder-Independence-Day-2015.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `6979077dcdf47e56eb4c3a985f1b036a6aa89097ba339bcc4be76562119188d5` |
| `BZX-SU-2015-04` | 2015-09-07 | <https://cdn.cboe.com/resources/schedule_update/2015/BATS-Holiday-Reminder-Labor-Day-2015.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `b813e77f04d94fb17d402c1a14cdbe54c33c4f3ba8e341c56ff504e766c92976` |
| `BZX-SU-2015-03` | 2015-11-26 .. 2015-11-27 | <https://cdn.cboe.com/resources/schedule_update/2015/BATS-Holiday-Reminder-Closed-on-Thursday-November-26-2015-and-Closing-Early-on-Friday-November-27.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `fc4d029d692d0178fb30ab97f3e616c34089ab66f051e2ed5641500608f715ce` |
| `BZX-SU-2015-02` | 2015-12-24 .. 2015-12-25 | <https://cdn.cboe.com/resources/schedule_update/2015/BATS-Holiday-Reminder-Closed-on-Friday-December-25-and-Closing-Early-on-Thursday-December-24.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `462e5a787ad3dc08c83178f88f6f5b24ecdbfda9a49fc4f35fe0376913a9a941` |
| `BZX-SU-2015-01` | 2016-01-01 | <https://cdn.cboe.com/resources/schedule_update/2016/BATS-Holiday-Reminder-New-Year-s-Day-2016.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `2dca76d67a51387a8dbb0ef6ac0776e263e64140980f3db795518594db0054cc` |
| `BZX-SU-2016-09` | 2016-01-18 | <https://cdn.cboe.com/resources/schedule_update/2016/BATS-Holiday-Reminder-MLK-Day-2016.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `d18fb0efc614f3d6790a3e551bb61ff31491eb89aa8ec8404ce6300f52663b16` |
| `BZX-SU-2016-08` | 2016-02-15 | <https://cdn.cboe.com/resources/schedule_update/2016/BATS-Holiday-Reminder-Presidents-Day-2016.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `be233567a8bd88f1f253c4d5881fae141750b451ed8686cfa20f94f6ce1b97e2` |
| `BZX-SU-2016-07` | 2016-03-25 | <https://cdn.cboe.com/resources/schedule_update/2016/Bats-Holiday-Reminder-Good-Friday-2016.pdf> | retrieved 2026-12-27 10:11 UTC | T1 | `6dfe0c79500357dc8106b074eb4bbc799a4eb56a3b5dbcdd694144530813ac39` |
| `BZX-SU-2016-06` | 2016-05-30 | <https://cdn.cboe.com/resources/schedule_update/2016/Bats-Holiday-Reminder-Memorial-Day-2016.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `04e9e6c1c3c175e0ca398f3cb13560e16e85b8ae2d2a744ed5292a37f4dfc9d1` |
| `BZX-SU-2016-05` | 2016-07-04 | <https://cdn.cboe.com/resources/schedule_update/2016/Bats-Holiday-Reminder-Independence-Day-2016.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `c22f9cff58a3a752d5cd066b07e9dae290971696e40764db6432aa9bc3f3f66a` |
| `BZX-SU-2016-04` | 2016-09-05 | <https://cdn.cboe.com/resources/schedule_update/2016/Bats-Holiday-Reminder-Labor-Day-2016.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `adb6bcae7692d48acd81d3895ef2211ae41de6086a80886b323a1def0048c47c` |
| `BZX-SU-2016-03` | 2016-11-24 .. 2016-11-25 | <https://cdn.cboe.com/resources/schedule_update/2016/Bats-Holiday-Reminder-Thanksgiving-2016.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `c9455f1e6a6a91147fecf4b42ab23469273e3887e8c7cc605d53eb2cfcf4837c` |
| `BZX-SU-2016-02` | 2016-12-26 | <https://cdn.cboe.com/resources/schedule_update/2016/Bats-Holiday-Reminder-Christmas-2016.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `cee734d156bc787cb2ee7a917945cd4525c5ced3b08646dbf3848e54c81e1220` |
| `BZX-SU-2016-01` | 2017-01-02 | <https://cdn.cboe.com/resources/schedule_update/2017/Bats-Holiday-Reminder-New-Years-Day-2017.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `a24799cdedcf7b281cb84e891b4cef71afb585df64e63689cf423a4cd684af20` |
| `BZX-SU-2017-08` | 2017-01-16 | <https://cdn.cboe.com/resources/schedule_update/2017/Bats-Holiday-Reminder-MLK-Day-2017.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `7f03d0697519413440dd177c675f4596abc7761c9ce1bf18389a86c12e3765d7` |
| `BZX-SU-2017-07` | 2017-02-20 | <https://cdn.cboe.com/resources/schedule_update/2017/Bats-Holiday-Reminder-Presidents-Day-2017.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `f29599fcba1ce179ae9df1495c798f728501864c10af8efc906c88b5469753f8` |
| `BZX-SU-2017-06` | 2017-04-14 | <https://cdn.cboe.com/resources/schedule_update/2017/Bats-Holiday-Reminder-Good-Friday-2017.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `b26346b864e5082493861f60ef9e8d5597b1ad65860551d661618a7f3c379347` |
| `BZX-SU-2017-05` | 2017-05-29 | <https://cdn.cboe.com/resources/schedule_update/2017/Bats-Holiday-Reminder-Memorial-Day-2017.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `4ac589be07016d0934e77821eb5d36cac65bfcd6d94a33a48d3258048414a81d` |
| `BZX-SU-2017-04` | 2017-07-03 .. 2017-07-04 | <https://cdn.cboe.com/resources/schedule_update/2017/Bats-Holiday-Reminder-Independence-Day-2017.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `2f7a3f22aea6df5f44ee5498f21b0077b5328ce0bef6a6e2379eac3eddfd8a4c` |
| `BZX-SU-2017-03` | 2017-09-04 | <https://cdn.cboe.com/resources/schedule_update/2017/Bats-Holiday-Reminder-Labor-Day-2017.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `8fa7c599e7dd5c068587db32ca1a79f2fdcba57d7ec32100b07d0d541b8eb216` |
| `BZX-SU-2017-02` | 2017-11-23 .. 2017-11-24 | <https://cdn.cboe.com/resources/schedule_update/2017/Cboe-Holiday-Reminder-Thanksgiving-Day-2017.pdf> | retrieved 2026-09-21 UTC | T1 | `d2bed518ebaabafffe47e02d23fc788e6fcd15a52b51b3f2d22c05ed35cbbb32` |
| `BZX-SU-2017-01` | 2017-12-25 .. 2018-01-01 | <https://cdn.cboe.com/resources/schedule_update/2017/Cboe-Holiday-Reminder-Christmas-and-New-Years-Day-2017.pdf> | retrieved 2026-09-21 UTC | T1 | `cd6d53e142cd6367e1e5bb995e34010f60a277a4954d704baa161245ad8f5035` |
| `BZX-SU-2018-09` | 2018-01-15 | <https://cdn.cboe.com/resources/schedule_update/2018/Cboe-Holiday-Reminder-MLK-Day-2018.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `83248b539a1a47963bcb61e3f592d20264ca51d9a174444d5e68fc9fb0515881` |
| `BZX-SU-2018-08` | 2018-02-19 | <https://cdn.cboe.com/resources/schedule_update/2018/Cboe-Holiday-Reminder-Presidents-Day-2018.pdf> | retrieved 2026-09-21 UTC | T1 | `f1ed7d2f852c6bce2e5a91a05db9e596598585ad31ebb97aadaecc31ba9ada1d` |
| `BZX-SU-2018-07` | 2018-03-30 | <https://cdn.cboe.com/resources/schedule_update/2018/Cboe-Holiday-Reminder-Good-Friday-2018.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `a9472ea21b3791ec403d0b0ffc323414ddfdeb059c7867605f6f5f18ed6aab50` |
| `BZX-SU-2018-06` | 2018-05-28 | <https://cdn.cboe.com/resources/schedule_update/2018/Cboe-Holiday-Reminder-Memorial-Day-2018.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `969e36e316c991ab7335a3c2aff77b2fe0aa70ebeada9624d2bb8befde340a9f` |
| `BZX-SU-2018-05` | 2018-07-03 .. 2018-07-04 | <https://cdn.cboe.com/resources/schedule_update/2018/Cboe-Holiday-Reminder-Independence-Day-2018.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `c9cfeb8b2722bbd11aa1171a164a528a2d61facd9fc4ec6e97eac587d58b2fe0` |
| `BZX-SU-2018-04` | 2018-09-03 | <https://cdn.cboe.com/resources/schedule_update/2018/Cboe-Holiday-Reminder-Labor-Day-2018.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `4f4805de781ca3695313565d305585c52bdb8198299bbbbda9d01469e2b516f0` |
| `BZX-SU-2018-03` | 2018-11-22 .. 2018-11-23 | <https://cdn.cboe.com/resources/schedule_update/2018/Cboe-Thanksgiving-2018-Holiday-Reminder.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `f3087f81da00ca3e342b6ee165c6d3695f4fb7b0d5d5d46e556089c965f0330d` |
| `BZX-SU-2018-02` | 2018-12-05 | <https://cdn.cboe.com/resources/schedule_update/2018/Cboe-to-Observe-National-Day-of-Mourning-on-Wednesday-December-5-2018.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `4f46ca495c43b1a6ae54709e13389e0bedbb2d6ff789f12c7bd2c74909096c1d` |
| `BZX-SU-2018-01` | 2018-12-24 .. 2019-01-01 | <https://cdn.cboe.com/resources/schedule_update/2018/Cboe-Holiday-Reminder-Christmas-2018-and-New-Years-Day-2019.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `1e49541a386335a2feb3d375fdc4132fd25a0ac39a92a70556789a25bbeb785f` |
| `BZX-SU-2019-08` | 2019-01-21 | <https://cdn.cboe.com/resources/schedule_update/2019/Cboe-Holiday-Reminder-MLK-2019.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `bada7e119215b01e1c9721496498752616df7816645443b2a5fdcae857848fd4` |
| `BZX-SU-2019-07` | 2019-02-18 | <https://cdn.cboe.com/resources/schedule_update/2019/Cboe-Holiday-Reminder-Closed-on-Presidents-Day-2019.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `f440c406ee0baca0f585918fb1c88b5ce1a7fdcdc2eb7088e8b9d7a9a9f094a0` |
| `BZX-SU-2019-06` | 2019-04-19 | <https://cdn.cboe.com/resources/schedule_update/2019/Cboe-Holiday-Reminder-Good-Friday-2019.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `241e96409a8d587269eb6ce11be1aa0dbf6644da6c2c4b28d78d7111fd838772` |
| `BZX-SU-2019-05` | 2019-05-27 | <https://cdn.cboe.com/resources/schedule_update/2019/Cboe-Holiday-Reminder-Memorial-Day-2019.pdf> | retrieved 2026-12-27 10:10 UTC | T1 | `23c9fcf456d6879a08c85c19ce91e84551591c15d4de1ab94638efa64fbd9749` |
| `BZX-SU-2019-04` | 2019-07-03 .. 2019-07-04 | <https://cdn.cboe.com/resources/schedule_update/2019/Cboe-Holiday-Reminder-Independence-Day-2019.pdf> | retrieved 2026-09-21 UTC | T1 | `1f7cc36bac15a1741169004ab8fe508abc32ba579d564cee0b6726459606c287` |
| `BZX-SU-2019-03` | 2019-09-02 | <https://cdn.cboe.com/resources/schedule_update/2019/Cboe-Holiday-Reminder-Labor-Day-2019.pdf> | retrieved 2026-09-21 UTC | T1 | `f21f0026db6fc0508fb4b8b450b353dfe81b673e45ee20d78c8752802e815a0b` |
| `BZX-SU-2019-02` | 2019-11-28 .. 2019-11-29 | <https://cdn.cboe.com/resources/schedule_update/2019/Cboe-Holiday-Reminder-Closed-on-Thursday-November-28-2019-and-Closing-Early-on-Friday-November-29-2019.pdf> | retrieved 2026-12-27 10:09 UTC | T1 | `fb01a64f642dc497cb9ae8adfa9b35718414da2f0afdb4cfedcbcbb7e10ab364` |
| `BZX-SU-2019-01` | 2019-12-24 .. 2020-01-01 | <https://cdn.cboe.com/resources/schedule_update/2019/Cboe-Holiday-Reminder-Christmas-and-New-Year-s-Day.pdf> | retrieved 2026-12-27 10:09 UTC | T1 | `f782a187a884b79f8fc48fae15b30d9c8d0def582f97db9a01a72d5d0d9b14b7` |
| `BZX-SU-2020-08` | 2020-01-20 | <https://cdn.cboe.com/resources/schedule_update/2020/Cboe-Holiday-Reminder-MLK-Day-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `a6c69988f372224bada5b9db054d8db693d0f8bd0cb1fd89ec95c40123551d44` |
| `BZX-SU-2020-07` | 2020-02-17 | <https://cdn.cboe.com/resources/schedule_update/2020/Cboe-Presidents-Day-Reminder-Closed-February-17-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `00c352dcec04e0a90b39b3ddbafd2db7ded6d76da3e69310a9f33af566082e29` |
| `BZX-SU-2020-06` | 2020-04-10 | <https://cdn.cboe.com/resources/schedule_update/2020/Cboe-Holiday-Reminder-Closed-on-Friday-April-10-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `eac76e5b6b66fb7164a5c5c92489b88a4aa0e5bac5e577dfa59f96376f011955` |
| `BZX-SU-2020-05` | 2020-05-25 | <https://cdn.cboe.com/resources/schedule_update/2020/Cboe-Holiday-Reminder-Memorial-Day-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `442fdfff0b240c7917123dcbdd0bd25b24194c4fe672f4b331de7eebe6dae09a` |
| `BZX-SU-2020-04` | 2020-07-03 | <https://cdn.cboe.com/resources/schedule_update/2020/Cboe-Holiday-Reminder-Independence-Day-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `4071e4e32026cb3eebfafbbfacff73325d943dc6f3739c307c991652f31a24f9` |
| `BZX-SU-2020-03` | 2020-09-07 | <https://cdn.cboe.com/resources/schedule_update/2020/Cboe-Holiday-Reminder-Labor-Day-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `ed2ebc760996f5685d72b349a4f55d0b13cc3377c71e029eb8231cd2255ad9fd` |
| `BZX-SU-2020-02` | 2020-11-26 .. 2020-11-27 | <https://cdn.cboe.com/resources/schedule_update/2020/2020-Thanksgiving-Notice.pdf> | retrieved 2026-09-21 UTC | T1 | `5439dae64f3ec3f3aa23312070b951615ec6ad9d1ded1e0fb7785440e7b14145` |
| `BZX-SU-2020-01` | 2020-12-24 .. 2021-01-01 | <https://cdn.cboe.com/resources/schedule_update/2020/Cboe-Holiday-Reminder-2020.pdf> | retrieved 2026-09-21 UTC | T1 | `7f33e5bc9c02c08d32cef75c194ad79c7da293e38a3a8ab00090db7fc40a269c` |
| `BZX-SU-2021-10` | 2021-01-18 | <https://cdn.cboe.com/resources/schedule_update/2021/Cboe-Holiday-Reminder-MLK-JR-Holiday-2021.pdf> | retrieved 2026-09-21 UTC | T1 | `f070317504d4984f21cd8d68810bb1db68f8c258fa55c0526d6c23d02e608cd2` |
| `BZX-SU-2021-09` | 2021-02-15 | <https://cdn.cboe.com/resources/schedule_update/2021/Cboe-Presidents-Day-Reminder-Closed-February-15-2021.pdf> | retrieved 2026-09-21 UTC | T1 | `e0d3e2b128b22842102cac9ab37af9668593626465952b61256ac639b33b7bd9` |
| `BZX-SU-2021-08` | 2021-04-02 | <https://cdn.cboe.com/resources/schedule_update/2021/Cboe-Holiday-Reminder-Closed-Friday-April-2-2021.pdf> | retrieved 2026-09-21 UTC | T1 | `a198bf03ff386e6ef4c6659cfebbacc8e1903089e941a5dd8149459b93e8dbe3` |
| `BZX-SU-2021-07` | 2021-05-31 | <https://cdn.cboe.com/resources/schedule_update/2021/Cboe-Holiday-Reminder-Memorial-Day-2021.pdf> | retrieved 2026-09-21 UTC | T1 | `806b90a6648075d9fb171538c1348fa40d3ff1f54ddefdef9baf9db37147b315` |
| `BZX-SU-2021-05` | 2021-07-05 | <https://cdn.cboe.com/resources/schedule_update/2021/Cboe-Holiday-Reminder-Closed-on-Monday-July-5-2021.pdf> | retrieved 2026-09-21 UTC | T1 | `da986a1b1990f327a9f610a87e3b3c040f5c1aa57f700efabd9fdebd3bc475b5` |
| `BZX-SU-2021-04` | 2021-09-06 | <https://cdn.cboe.com/resources/schedule_update/2021/Cboe-Holiday-Reminder-Closed-on-Monday-September-6-2021-for-Labor-Day-Holiday.pdf> | retrieved 2026-12-27 10:09 UTC | T1 | `e385b7be8f04b7ff62387d13f973cf24e7b335ecd4f31fd4780e0289b1da2546` |
| `BZX-SU-2021-02` | 2021-11-25 .. 2021-11-26 | <https://cdn.cboe.com/resources/schedule_update/2021/Holiday-Reminder-Modified-Trading-Hours-on-Thursday-November-25-2021-and-Friday-November-26-2021.pdf> | retrieved 2026-12-27 10:09 UTC | T1 | `8baddf12ec55956074fbd7eede7eb4e26a771ee0d9d134a58d2b0534d52c259c` |
| `BZX-SU-2021-01` | 2021-12-24 | <https://cdn.cboe.com/resources/schedule_update/2021/Cboe-Holiday-Reminder-2021-Christmas-Notice.pdf> | retrieved 2026-12-27 10:09 UTC | T1 | `366547ce82ea2d7bda885e8c1e9579724897af057358737cdbfd4c6a26b3a6b5` |
| `BZX-SU-2022-10` | 2022-01-17 | <https://cdn.cboe.com/resources/schedule_update/2022/Cboe-Holiday-Reminder-2022-MLK-Holiday-Notice.pdf> | retrieved 2026-09-21 UTC | T1 | `73fb7ea58fa237957600f7ad57aef4a924df81ce2591ed4feede254a7d815aef` |
| `BZX-SU-2022-09` | 2022-02-21 | <https://cdn.cboe.com/resources/schedule_update/2022/Cboe-Holiday-Reminder-Closed-on-Monday-February-21-2022.pdf> | retrieved 2026-09-21 UTC | T1 | `d21416d5ada19418314a11bc20cf788afba911e25952e545af6576bc2fae43d3` |
| `BZX-SU-2022-08` | 2022-04-15 | <https://cdn.cboe.com/resources/schedule_update/2022/Cboe-Good-Friday-Reminder-Closed-April-15-2022.pdf> | retrieved 2026-09-21 UTC | T1 | `648ee2eb3c1d9b5fd3c1ce32ef2965df1ea7d8cfb6dc5e2b6829db51692f8d98` |
| `BZX-SU-2022-07` | 2022-05-30 | <https://cdn.cboe.com/resources/schedule_update/2022/Cboe-Holiday-Reminder-Closed-on-Monday-May-30-2022.pdf> | retrieved 2026-09-21 UTC | T1 | `0fae517b3d8ceda1db4d99e3c99d9b2824c3982e37fbdeb26cb6a926c2808104` |
| `BZX-SU-2022-06` | 2022-06-20 | <https://cdn.cboe.com/resources/schedule_update/2022/Cboe-to-Observe-Juneteenth-National-Independence-Day-in-2022.pdf> | retrieved 2026-12-27 10:09 UTC | T1 | `2cc3c6d4cf01198002476476ffd63f988d67b161643f980c1054288c93f301ca` |
| `BZX-SU-2022-05` | 2022-07-04 | <https://cdn.cboe.com/resources/schedule_update/2022/Cboe-Holiday-Reminder-Closed-on-Monday-July-4-2022.pdf> | retrieved 2026-12-27 10:09 UTC | T1 | `d03f1024bc3fbc1e30fc1a5ca974f290f926b6f3679ec4614f8a9b0d944ecd53` |
| `BZX-SU-2022-04` | 2022-09-05 | <https://cdn.cboe.com/resources/schedule_update/2022/Cboe-Holiday-Reminder-Closed-on-Monday-September-5-2022.pdf> | retrieved 2026-12-27 10:09 UTC | T1 | `ccba80d65a2410ba1e352b55ba834ac8f9cd0c489029ced0264718a0c8b2a86b` |
| `BZX-SU-2022-03` | 2022-11-24 .. 2022-11-25 | <https://cdn.cboe.com/resources/schedule_update/2022/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Thursday-November-24-2022-and-Friday-November-25-2022.pdf> | retrieved 2026-09-21 UTC | T1 | `6782b270dd20e6b7a961297a73ae0eed7936b04fb9fa4ebc98167cc73eef571e` |
| `BZX-SU-2022-02` | 2022-12-26 | <https://cdn.cboe.com/resources/schedule_update/2022/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Monday-December-26-2022.pdf> | retrieved 2026-09-21 UTC | T1 | `94458273d2508c896cd0116b43cdc9c1dce756d1026b8e24f6afb137ee898e21` |
| `BZX-SU-2022-01` | 2023-01-02 | <https://cdn.cboe.com/resources/schedule_update/2023/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Monday-January-2-2023.pdf> | retrieved 2026-09-21 UTC | T1 | `226123f3ff3f976fa195cacabb4036e91e9880a689efd7b316e4fa7eac7a07f0` |
| `BZX-SU-2023-10` | 2023-01-16 | <https://cdn.cboe.com/resources/schedule_update/2023/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Monday-January-16-2023.pdf> | retrieved 2026-09-21 UTC | T1 | `c6de055b270e3210c6c87aa472711cfb46d5c21c9dea7c09a3ca56e7ad1aeb65` |
| `BZX-SU-2023-09` | 2023-02-20 | <https://cdn.cboe.com/resources/schedule_update/2023/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Monday-February-20-2023.pdf> | retrieved 2026-09-21 UTC | T1 | `131549105f27851b6d898d1d7ea7e7fcbe7b2cefc464002ab7e93ac4c8e41605` |
| `BZX-SU-2023-08` | 2023-04-07 | <https://cdn.cboe.com/resources/schedule_update/2023/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Thursday-April-6-2023-and-Friday-April-7-2023.pdf> | retrieved 2026-09-21 UTC | T1 | `7cef7a86065d01d77f0f8a63037f55784120407a0c135b66d9148fa5c6878bb6` |
| `BZX-SU-2023-07` | 2023-05-29 | <https://cdn.cboe.com/resources/schedule_update/2023/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Monday-May-29-2023.pdf> | retrieved 2026-09-21 UTC | T1 | `cc90d68c404fc5cec64a6eae4c110b3257151f6f2b6f30dcfa05d8435648a0fe` |
| `BZX-SU-2023-06` | 2023-06-19 | <https://cdn.cboe.com/resources/schedule_update/2023/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Monday-June-19-2023.pdf> | retrieved 2026-09-21 UTC | T1 | `d0953a8769bb490f4af46f33b7a3dbd874d98909f0a14310cdf4294f5418b544` |
| `BZX-SU-2023-05` | 2023-07-03 .. 2023-07-04 | <https://cdn.cboe.com/resources/schedule_update/2023/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Monday-July-3-and-Tuesday-July-4-2023.pdf> | retrieved 2026-09-21 UTC | T1 | `d15e866de3112a87cdafe6a488862d68194317ac01093efcd30d9c26d7eee8ef` |
| `BZX-SU-2023-04` | 2023-09-04 | <https://cdn.cboe.com/resources/schedule_update/2023/Cboe-Holiday-Reminder-Closed-on-Monday-September-4-2023.pdf> | retrieved 2026-12-27 10:09 UTC | T1 | `9f95d03bed0b2eeeb4a0ef507e59778566845a42699671c69657fb7c985ef39c` |
| `BZX-SU-2023-03` | 2023-11-23 .. 2023-11-24 | <https://cdn.cboe.com/resources/schedule_update/2023/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Thursday-November-23-and-Friday-November-24.pdf> | retrieved 2026-09-21 UTC | T1 | `0265b4ec291d143eb5d0562b46c0d69d543493e2007806b3a5fdfa7cb71a5e25` |
| `BZX-SU-2023-02` | 2023-12-25 .. 2024-01-01 | <https://cdn.cboe.com/resources/schedule_update/2023/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Christmas-and-New-Year-s-Day.pdf> | retrieved 2026-09-21 UTC | T1 | `b53332611bff95802fe45dcffa92a2051fa6daa86e5450da1d0ca7317cb855f9` |
| `BZX-SU-2023-01` | 2024-01-15 | <https://cdn.cboe.com/resources/schedule_update/2023/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Martin-Luther-King-Jr-Day.pdf> | retrieved 2026-09-21 UTC | T1 | `e6a4712ab4f8e4dcd32cd5da5d426bd545096a1bc96dd3c989da04ad56d89585` |
| `BZX-SU-2024-11` | 2024-02-19 | <https://cdn.cboe.com/resources/schedule_update/2024/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Presidents-Day_2024.pdf> | retrieved 2026-09-21 UTC | T1 | `8bb073faf2dd6ed73efaa0f215c259429947e2ffd2e306e29a8ebd910e2fffab` |
| `BZX-SU-2024-10` | 2024-03-29 | <https://cdn.cboe.com/resources/schedule_update/2024/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Thursday-March-28-and-Friday-March-29-2024.pdf> | retrieved 2026-09-21 UTC | T1 | `effbaba0cd9a0e4ed66ae18a5dbf6af28608d061e6785b769e523769d36d9a05` |
| `BZX-SU-2024-09` | 2024-05-27 | <https://cdn.cboe.com/resources/schedule_update/2024/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Memorial-Day.pdf> | retrieved 2026-09-21 UTC | T1 | `06edbc16f512ad3e140069af233e171f2a5f5b34cc4523d82eb20e370cdfd710` |
| `BZX-SU-2024-08` | 2024-06-19 | <https://cdn.cboe.com/resources/schedule_update/2024/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Wednesday-June-19-2024.pdf> | retrieved 2026-12-27 10:09 UTC | T1 | `d019487b36b329b372252fc795f535d02168149eff1b0874cd4378f04e01faee` |
| `BZX-SU-2024-07` | 2024-07-03 .. 2024-07-04 | <https://cdn.cboe.com/resources/schedule_update/2024/Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Wednesday-July-3-and-Thursday-July-4-2024.pdf> | retrieved 2026-09-21 UTC | T1 | `b3c2ce75b4254a28378c3c1c3251fc2fe300794fca458dced3c86c188047a466` |
| `BZX-SU-2024-05` | 2024-09-02 | <https://cdn.cboe.com/resources/schedule_update/2024/Correction-Cboe-Holiday-Reminder-Modified-Trading-Hours-on-Monday-September-2-2024.pdf> | retrieved 2026-12-27 10:09 UTC | T1 | `b0108b60fabe49611ae1e3e08e987a401296068c959112a0fe7516db8d10d32f` |
| `BZX-SU-2024-04` | 2024-11-28 .. 2024-11-29 | <https://www.cboe.com/notices/content/?id=51345> | retrieved 2026-12-27 10:09 UTC | T1 | `c4b9f3f1d59c2baa745800434b73f4892210176853415bc41f4e6b462d56f9ac` |
| `BZX-SU-2024-03` | 2024-12-24 .. 2025-01-01 | <https://www.cboe.com/notices/content/?id=51634> | retrieved 2026-12-27 10:09 UTC | T1 | `966330347c5af951a8759e6f4f0693492bfa8d25913f5c1193c2e63af0b853d7` |
| `C2021061701` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2021/Cboe-Juneteenth-Trading-Schedule-Update.pdf> | retrieved 2026-09-21 UTC | T1 | `1c9b3748c17af90ccb3ce22663ab0b73f342373d864110cfbb2cb04e449f06eb` |
| `C2021121601` | 2017-04-10 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2021/Cboe-Schedule-for-New-Year-s-Holiday-2021-Notice.pdf> | retrieved 2026-09-21 UTC | T1 | `1cd5dd167a8f380aeddf2eb82244da5ed38538775b3ab9802604c952d5943b3f` |
| `CBOE-SU-2025-MOURNING` | 2025-01-01 .. 2026-12-31 | <https://cdn.cboe.com/resources/schedule_update/2025/Update-Cboe-to-Observe-National-Day-of-Mourning-on-Thursday-January-9-2025.pdf> | retrieved 2026-09-26 UTC | T1 | `ecabcf3de38b3eaa3a9c7b8a384082a66405401299fba8bc733e44061bbfc6ba` |
| `BZX-SU-2024-02` | 2025-01-20 | <https://www.cboe.com/notices/content/?id=51819> | retrieved 2026-12-27 10:09 UTC | T1 | `08b63f7c5f6c88127940b27aa86b96229430912d3401888c1a9e64324f85ebfa` |
| `BZX-SU-2025-09` | 2025-02-17 | <https://www.cboe.com/notices/content/?id=52230> | retrieved 2026-12-27 10:09 UTC | T1 | `7b791287eedc282eb0aed1054fa840818953f395402f1abc2dd8029041b497e6` |
| `BZX-SU-2025-08` | 2025-04-18 | <https://www.cboe.com/notices/content/?id=53895> | retrieved 2026-12-27 10:09 UTC | T1 | `01305dad1a9a905432ef1e032603358ca6e76a7c02b4a2fa1aadadce78298bac` |
| `BZX-SU-2025-07` | 2025-05-26 | <https://www.cboe.com/notices/content/?id=54385> | retrieved 2026-12-27 10:09 UTC | T1 | `b23ae86f3de5f58d807bd7bca4507b38281f741a31029266890fe15074e462ba` |
| `BZX-SU-2025-06` | 2025-06-19 | <https://www.cboe.com/notices/content/?id=54774> | retrieved 2026-12-27 10:09 UTC | T1 | `e07103d3f6dbc6bc0f7b913a3091c87dcdd37032207126420283ce2827d7cdb0` |
| `BZX-SU-2025-05` | 2025-07-03 .. 2025-07-04 | <https://www.cboe.com/notices/content/?id=54950> | retrieved 2026-12-27 10:09 UTC | T1 | `be10c66c292a3dd4ffa2030e9e0df1a71b3d9b490f465dfdf2021fb36417ad12` |
| `BZX-SU-2025-04` | 2025-09-01 | <https://www.cboe.com/notices/content/?id=55725> | retrieved 2026-12-27 10:09 UTC | T1 | `0c3e6e2451a93f2f4f9bb9c2fb4baedee2ce93303b78e017dd8af46679a1773e` |
| `BZX-SU-2025-03` | 2025-11-27 .. 2025-11-28 | <https://www.cboe.com/notices/content/?id=57114> | retrieved 2026-12-27 10:09 UTC | T1 | `a5e12b2251e0b582966de5c9134ee5031736934d537f6821f02e72d721a5541f` |
| `BZX-SU-2025-02` | 2025-12-24 .. 2025-12-25 | <https://www.cboe.com/notices/content/?id=57451> | retrieved 2026-12-27 10:09 UTC | T1 | `6d1a1daf3fb7c8e9e9bafdc01de60a72708842e0cc693fb58bdcf5ecc990313a` |
| `CBOE-DAILY-2010` | 2010-01-01 .. 2010-12-31 | <https://cdn.cboe.com/resources/us/equities/market-statistics/historical-market-volume/market_history_2010.csv> | retrieved 2026-12-27 10:13 UTC | T1 | `c190bf41845a4a98355ceb2d348afb118e1ecc4f312ee86f4eab1f8cde61ebe2` |
| `BATS-RULE-11-1` | 2010-12-31 | <https://cdn.cboe.com/resources/regulation/rule_book/transitional/BATS_Exchange_Rulebook.pdf> | retrieved 2026-12-27 10:12 UTC | T1 | `6132d5f0298b566eeb552dcd3c98ae7843bb0b1ca599e1a580a75b825dc22a1a` |

## Gaps and residual risks

- **2027-11-26 (#455).** The published calendar announces an early close
  without the regular and extended trading endpoints. The Cboe U.S.
  Equities Thanksgiving schedule specifying both boundaries would resolve it.

- **Normal week.** The January-2010 baseline is sourced at the floor by the 2009
  BATS Exchange filing and every later move is dated, so nothing above the floor
  is carried; the horizon is the floor itself.
- **Envelope is a rulebook fact.** BZX Rule 11.1(a) puts order entry into the
  System from 02:30 until 20:00, so the envelope is a rule boundary that a dated
  SEC filing established, not a mutable operator setting.
- **Interior phases, not gaps.** The BZX auctions and Cboe Market Close
  (Rule 11.28, 15:35 cut-off) sit inside phases the profile already serves, and
  the pre-07:00 order-type restrictions limit eligibility without closing the
  venue.
- **System coverage (2026-09-02).** No discrepancy. BZX Options is
  `cboe_bzx_options`.

## Module narrative (moved from src/calendar/schedules/equities/us/cboe.rs on 2026-09-12 UTC)

EDGA/EDGX order-entry queue — the establishing filing is located, and the
operator's own technical specifications supply the pre-2014 queue.

Direct Edge published an "Hours of Operation" table in every edition of its
FIX and High Performance API specifications, each carrying its own version
date on the cover. The table states the acceptance window directly:

  FIX Specifications v1.0    2009-09-22   Begin Order Acceptance 7:00 AM
  HP API Specifications v1.1 2009-10-08   Begin Order Acceptance 7:00 AM
  HP API Specifications v1.9 2010-10-01   Begin Order Acceptance 7:00 AM
  FIX Specifications v1.13   2011-02-03   Begin Order Acceptance 6:00 AM
  HP API Specifications v1.13 2011-02-03  Begin Order Acceptance 6:00 AM
  FIX Specifications v1.23   2012-01-30   Begin Order Acceptance 6:00 AM
  FIX Specifications v1.28   2012-06-26   Begin Order Acceptance 6:00 AM
  FIX Specifications v1.29   2012-09-04   Begin Order Acceptance 6:00 AM
  FIX Specifications v1.30   2012-12-06   Begin Order Acceptance 6:00 AM

Each edition places matching at 08:00 ("Pre-Market orders will be accepted
but will not begin trading until 8:00 AM") over the same 08:00–09:30,
09:30–16:00, 16:00–20:00 sessions the rule book defines, so the accepted-only
leg is `order_entry` throughout. The 07:00 start is sourced on both sides of
the 2010-07-02 launch and is therefore carried from launch day. The 06:00
start is sourced no later than the 2011-02-03 v1.13 editions, but no source
states the day it moved: the change falls somewhere after 2010-10-01 and no
later than 2011-02-03, and a document's own version date is a publication
date, never a cutover (LAW-NO-FABRICATED-DATES). Following the
sourced-intersection convention the crate serves the 07:00–08:00 window,
which holds under every sourced state, and withholds the disputed
06:00–07:00 hour until a source dates it.

Rule 11.1(a)(1), "orders may be entered into the System from 6:00 a.m. until
8:00 p.m. Eastern Time, but orders entered between 6:00 a.m. and 8:00 a.m.
Eastern Time are not eligible for execution until the start of the session
selected by the User", was adopted by SR-EDGX-2014-18, approved on an
accelerated basis by Release 34-73468 of 2014-10-29 (79 FR 65450), and by its
EDGA twin SR-EDGA-2014-20, approved by Release 34-73592 of 2014-11-13 (79 FR
68937). Neither order defers the change to a later operative day, so each
exchange's revision row is keyed to its own approval day. SR-EDGX-2015-03
(80 FR 2163) and SR-EDGA-2015-03 (80 FR 2125) then quote the same provision
while carrying it onto the BATS platform.

Every archived Direct Edge rule book from the earliest reachable edition
(both exchanges, "Updated: February 3, 2011") through the last pre-amendment
one ("Updated: July 29, 2014") instead carries Rule 11.1(a) unchanged:
"Orders may be entered on the Exchange, executed on the Exchange or routed
away from the Exchange during Regular Trading Hours, the Pre-Opening Session
and the Post-Closing Session", over Rule 1.5 definitions of Pre-Opening
Session 08:00–09:30, Regular Trading Hours 09:30–16:00 and Post-Closing
Session 16:00–20:00. "6:00 a.m." appears nowhere in any of those editions on
either exchange. The rule book states the sessions, not the acceptance clock
— the exchange itself called the 2014 amendment a clarification of "what is
currently provided in or implied by the rules" — so the specification table
above, not the rule book, is what supplies the pre-2014 queue.

The 2014 approval days therefore bound the 06:00 leg conservatively, not
exactly. Both filings are order-type-transparency codifications — "Unless
otherwise stated, the Exchange does not propose to substantively modify the
operation of any of the current defined order types or terms or the operation
of the System" — and the footnote carrying that exception enumerates only
four items of new System functionality (proposed Rules 11.7(c), 11.7(e),
11.6(j)(1) and 11.6(n)(4)). Rule 11.1 is not among them, which agrees with
the specifications: 06:00 acceptance was live by 2011-02-03 and the rule text
caught up in 2014. The dated surface consequently under-reports the
06:00–07:00 hour between the undated 2010/2011 move and each 2014 approval
rather than over-reporting it, and nothing matches in the queue either way.
https://www.sec.gov/rules/sro/edgx/2014/34-72676.pdf
https://www.sec.gov/rules/sro/edgx/2014/34-73468.pdf
https://www.sec.gov/files/rules/sro/edga/2014/34-72812.pdf
https://www.sec.gov/files/rules/sro/edga/2014/34-73592.pdf
https://www.federalregister.gov/d/2014-17989
https://www.federalregister.gov/d/2014-26127
https://www.federalregister.gov/d/2014-19415
https://www.federalregister.gov/d/2014-27312
https://www.federalregister.gov/documents/2015/01/15/2015-00525/
https://www.federalregister.gov/documents/2015/01/15/2015-00531/
https://web.archive.org/web/20140924155619id_/http://www.directedge.com/Portals/0/docs/Rules_EDGX.pdf
https://web.archive.org/web/20140923171131id_/http://www.directedge.com/Portals/0/docs/Rules_EDGA.pdf
https://web.archive.org/web/20140924164838id_/http://www.directedge.com/Portals/0/05Regulation/Exchange%20Rules/EDGX%20Rules.pdf
https://web.archive.org/web/20140924162806id_/http://www.directedge.com/Portals/0/05Regulation/Exchange%20Rules/EDGA%20Rules.pdf
https://web.archive.org/web/20091117080129id_/http://www.directedge.com/Portals/0/docs/20090924DirectEdgeNextGenFIXManualV1.pdf
https://web.archive.org/web/20091117080134id_/http://www.directedge.com/Portals/0/docs/20090924DirectEdgeNextGenHighPerfAPIManualV1.pdf
https://web.archive.org/web/20101231125614id_/http://www.directedge.com/Portals/0/docs/Direct%20Edge%20Next%20Gen%20High%20Perf%20API%20Manual.pdf
https://web.archive.org/web/20140419161939id_/http://www.directedge.com/Portals/0/docs/Direct%20Edge%20Next%20Gen%20FIX%20Manual.pdf
https://web.archive.org/web/20140716171112id_/http://www.directedge.com/Portals/0/docs/Direct%20Edge%20Next%20Gen%20High%20Perf%20API%20Manual.pdf
https://web.archive.org/web/20140528170202id_/http://www.directedge.com/Portals/0/docs/Connect/Direct%20Edge%20FIX%20Manual%20V%201.23.pdf
https://web.archive.org/web/20120907224639id_/http://www.directedge.com/Portals/0/docs/Specs/Direct%20Edge%20FIX%20Manual.pdf

Cboe's hours table lists an "Early Order Acceptance" phase that ends where
the Early Trading Session begins: 02:30–04:00 on BZX/EDGX and 06:00–07:00 on
BYX/EDGA. Orders are accepted, amended and cancelled there but nothing
matches until the trading session opens, so those windows are `order_entry`
rather than `extended`.
https://www.cboe.com/about/hours/
https://cdn.cboe.com/resources/release_notes/2016/Update-Bats-to-Begin-Equity-Order-Matching-and-Routing-at-7-am-ET.pdf

Direct Edge's launch-era specifications: orders accepted from 07:00, nothing
matching until the 08:00 Pre-Market Session.

From each exchange's 06:00 queue onset (BYX 2014-12-01, BZX 2014-12-02, EDGX
2014-10-29, EDGA 2014-11-13) through its 2016 matching change: orders were
accepted from 06:00 but matching and routing began at 08:00, so the whole
06:00-08:00 window is `order_entry`.

BZX's January-2010 baseline was 08:00–17:00 ET. BYX launched on
2010-10-15 with that same execution envelope. Direct Edge began production
trading on EDGA and EDGX with one symbol on 2010-07-02, then phased in the
remaining symbols through 2010-07-21; the exchange-level profile begins on
the first production day, carrying the 07:00 order-acceptance window the
launch-era Direct Edge specifications state. Cboe's current hours table also
publishes the order-acceptance queues that precede matching: 02:30 for
BZX/EDGX and 06:00 for BYX/EDGA.
Those queues are `order_entry`, not Extended — the hours table
names them "Early Order Acceptance" and no trade prints until the Early
Trading Session opens at 04:00 (BZX/EDGX) or 07:00 (BYX/EDGA).
https://www.sec.gov/rules/sro/bats/2009/34-59963.pdf
https://www.sec.gov/files/rules/sro/byx/2010/34-63097.pdf
https://cdn.cboe.com/resources/fee_schedule/2010/BATS-Announces-BATS-Y-Exchange-BYX-Pricing-Effective-October-15-2010-and-New-B2B-TRIM-SLIM-and-One-Under-Routing-Strategies.pdf
https://www.nasdaqtrader.com/TraderNews.aspx?id=uva2010-007
https://www.sec.gov/file/34-62431
https://www.globenewswire.com/news-release/2010/07/21/425534/9381/en/Direct-Edge-Launches-Exchange-Operations.html
https://cdn.cboe.com/resources/release_notes/2016/Update-Bats-to-Begin-Equity-Order-Matching-and-Routing-at-7-am-ET.pdf
https://www.cboe.com/about/hours/

The final 2014 operator notice dates BYX's and BZX's 06:00 order-acceptance
queues to 2014-12-01 and 2014-12-02. The 2016 release note then moved
matching and routing one hour earlier, to 07:00 ET, on staggered days (BYX
May 23, EDGA May 24, BZX May 25, EDGX May 26) and published the resulting
sessions: Early Order Acceptance 06:00-07:00, Early Trading Session
07:00-08:00, Pre-Market 08:00-09:30. Before each exchange's 2016 day orders
were accepted from 06:00 but nothing matched until 08:00, so the 2014-2016
profiles carry the whole 06:00-08:00 leg as `order_entry` and extended
starts at 08:00; from the 2016 day the 07:00-08:00 hour matches and joins
`extended`.
The 2018 notice dates each 20:00 close extension,
and the operator independently dates BZX's 02:30 queue / 04:00 active-session
expansion to 2025-05-01.
https://cdn.cboe.com/resources/release_notes/2014/BATS-BYX-Exchange-and-BZX-Exchange-Feature-Release-Postponed-Until-December-2014.pdf
https://www.sec.gov/rules/sro/bats/2014/34-73745.pdf
https://www.sec.gov/rules/sro/byx/2014/34-73744.pdf
https://cdn.cboe.com/resources/release_notes/2016/Update-Bats-to-Begin-Equity-Order-Matching-and-Routing-at-7-am-ET.pdf
https://cdn.cboe.com/resources/release_notes/2018/BZX-Exchange-and-BYX-Exchange-to-Extend-Post-Market-Session-Hours-to-8PM-ET.pdf
https://www.cboe.com/insights/posts/early-birds-and-night-owls-how-extended-trading-hours-are-reshaping-u-s-equities-markets-
https://res.cboe.com/insights/posts/u-s-cash-equities-may-highlights/
Row evidence:
  2014-12-02 "BATS-QUEUE-2014"
    https://cdn.cboe.com/resources/release_notes/2014/BATS-BYX-Exchange-and-BZX-Exchange-Feature-Release-Postponed-Until-December-2014.pdf
  2016-05-25 "Bats release note 2016 7am matching"
    https://cdn.cboe.com/resources/release_notes/2016/Update-Bats-to-Begin-Equity-Order-Matching-and-Routing-at-7-am-ET.pdf
  2018-07-30 "Bats release note 2018 8pm post-market"
    https://cdn.cboe.com/resources/release_notes/2018/BZX-Exchange-and-BYX-Exchange-to-Extend-Post-Market-Session-Hours-to-8PM-ET.pdf
  2025-05-01 "CBOE-BZX-2025"
    https://cdn.cboe.com/resources/trader_news/2025/Trader-E-News-4-25-2025.pdf

Row evidence:
  2010-10-15 "SEC 34-63097"
    https://www.sec.gov/files/rules/sro/byx/2010/34-63097.pdf
  2014-12-01 "SEC 34-73744"
    https://www.sec.gov/rules/sro/byx/2014/34-73744.pdf
  2016-05-23 "Bats release note 2016 7am matching"
    https://cdn.cboe.com/resources/release_notes/2016/Update-Bats-to-Begin-Equity-Order-Matching-and-Routing-at-7-am-ET.pdf
  2018-08-27 "Bats release note 2018 8pm post-market"
    https://cdn.cboe.com/resources/release_notes/2018/BZX-Exchange-and-BYX-Exchange-to-Extend-Post-Market-Session-Hours-to-8PM-ET.pdf

Row evidence:
  2010-07-02 "SEC 34-62431"
    https://www.sec.gov/file/34-62431
  2014-11-13 "SEC 34-73592"
    https://www.sec.gov/files/rules/sro/edga/2014/34-73592.pdf
  2016-05-24 "Bats release note 2016 7am matching"
    https://cdn.cboe.com/resources/release_notes/2016/Update-Bats-to-Begin-Equity-Order-Matching-and-Routing-at-7-am-ET.pdf

EDGA and EDGX open with the 07:00–08:00 acceptance window their launch-era
specifications state, then gain the 06:00 start on the day the SEC approved
the Rule 11.1(a)(1) amendment that first wrote it into the rule book (see the
header comment): 2014-11-13 for EDGA, 2014-10-29 for EDGX. Until each
exchange's 2016 matching change nothing matched before 08:00, so the whole
accepted-only leg is `order_entry`; from the 2016 day the queue shortens to
06:00–07:00 and the 07:00 hour joins `extended`.
EDGX introduced its 03:30 queue / 04:00 active session on 2021-03-08 and
moved the queue to 02:30 on 2021-09-07; both queue legs are `order_entry`
because matching then started at 04:00. [EDGX](cboe_edgx.md) records the
subsequent December 2026 overnight launch, which left BZX unchanged.
https://www.sec.gov/files/rules/sro/edga/2014/34-73592.pdf
https://www.sec.gov/rules/sro/edgx/2014/34-73468.pdf
https://ir.cboe.com/news/news-details/2021/Cboe-EDGX-Equities-Exchange-To-Introduce-Early-Trading-Hours-Beginning-March-8-02-08-2021/default.aspx
https://www.sec.gov/files/rules/sro/cboeedgx/2021/34-92914.pdf
Row evidence:
  2010-07-02 "SEC 34-62431"
    https://www.sec.gov/file/34-62431
  2014-10-29 "SEC 34-73468"
    https://www.sec.gov/rules/sro/edgx/2014/34-73468.pdf
  2016-05-26 "Bats release note 2016 7am matching"
    https://cdn.cboe.com/resources/release_notes/2016/Update-Bats-to-Begin-Equity-Order-Matching-and-Routing-at-7-am-ET.pdf
  2021-03-08 "Cboe press release 2021-02-08"
    https://ir.cboe.com/news/news-details/2021/Cboe-EDGX-Equities-Exchange-To-Introduce-Early-Trading-Hours-Beginning-March-8-02-08-2021/default.aspx
  2021-09-07 "SEC 34-92914"
    https://www.sec.gov/files/rules/sro/cboeedgx/2021/34-92914.pdf
