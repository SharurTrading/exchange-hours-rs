<!-- SPDX-License-Identifier: MIT-0 -->

# `nyse_american` — evidence

- **Kind:** `Exchange`
- **Owner module:** [`nyse.rs`](../../src/calendar/schedules/equities/us/nyse.rs)
- **Source sets:** [`US-NYSE-EQUITIES`](../schedules/sources.md#us-nyse-equities)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-09-12 UTC)

**Core session reviewed 2026-12-27 UTC.** The NYSE Amex equities filings
on either side of 2010-01-01 establish the 09:30–16:00 ET regular session
from the support floor. The separate Off-Hours Trading Facility remains
an executable gap (#455). Starting 2017-07-24, Rule 7.34E(a)(1) places the
order queue 30 minutes before early trading at 07:00. The dated Pillar
transition establishes the 06:30–20:00 envelope from that day.

### Pre-Pillar core hours

The operator’s 2009 filing, SR-NYSEAmex-2009-07, explains the change
of name from NYSE Alternext and the application of the equity rules
effective 2008-12-01. Its description of the official close identifies
the “9:30 a.m. to 4 p.m. trading session”. SR-NYSEAmex-2010-60, 75 FR
36750 note 5, explicitly attributes those regular hours to NYSE Amex
Equities Rule 51 in Eastern Time. Both filings are T1. This dates the
existing core profile to the floor without introducing a revision there.
It does not establish any earlier order queue or off-hours boundaries.

The two rule texts agree. [Alternext Rule 51, Exhibit 5, page 39](https://www.sec.gov/files/rules/sro/amex/2008/34-58265-ex5.pdf#page=39)
separates the core and Rule 900 off-hours sessions. [Amex Rule 51(a),
Exhibit 5, page 2](https://www.sec.gov/files/rules/sro/nyseamex/2010/34-61809-ex5.pdf#page=2)
retains the same timetable. The latter exhibit was readable online but
direct retrieval returned 403. The archived operator statements below
independently establish the core session.

Both captures were retrieved 2026-12-27 UTC and saved under
`reviews/2026-12-27-sweep/arca/`.

| Document | Source | Tier | sha256 |
|---|---|---|---|
| `SR-NYSEAmex-2009-07` | <https://www.govinfo.gov/content/pkg/FR-2009-04-28/html/E9-9556.htm> | T1 | `0ab73ee307b02c1f0c92879be94a3b876b27f10d5359c110d17b90beca890ec0` |
| `SR-NYSEAmex-2010-60` | <https://www.govinfo.gov/content/pkg/FR-2010-06-28/pdf/2010-15541.pdf> | T1 | `3be0c949bb4b1a94d36a37cd474542d0dcacebf7bc0799b856a20f31770c6fd1` |

## Revision rows

- 2017-07-24 — T1 — NYSE American Pillar update 2017-07-21 — the cash-equity market transitions to Pillar, adding the 06:30–07:00 acceptance queue around the 07:00–20:00 execution grid.

## Holidays

**Coverage:** 2010-01-01..2029-12-31 (inclusive trade dates, T1).

Reviewed 2026-12-27 UTC.

The [holiday table](../../src/calendar/schedules/holidays/nyse_arca_american.rs)
covers the cash equity book. The first calendars name NYSE Amex and NYSE
Arca. The successor pages cover all NYSE markets, with separate provisions
for the late sessions. Each date below is the local trading day in New York.
The second Hurricane Sandy notice confirms Tuesday independently of Sunday's
conditional statement. The Bush and Carter notices each name this venue.
The 2022 calendar adds Juneteenth. The exchange states that New Year's Day
2028 has no observed closure.

Through 2017-07-03 the early close clips the regular book at 13:00.
The separately identified 13:00–13:30 crossing period falls under the
Off-Hours Trading Facility gap (#455). That period does not establish
an extended Pillar session. The 2014 calendar calls July 3 a Wednesday,
but `NYSE-TU-13398` explicitly gives Thursday, July 3, 2014.
The 2017-11-24 notice names American Equities and gives the first
post-Pillar short day a 16:00 extended close.

The September 2018 capture still lists 16:00 for that November and
December. The subsequent Trader Update `NYSE-TU-110000111900` supersedes
it. The notice dates the change to 2018-11-23 and states “Previously, the
extended trading session on such days ended at 4:00pm Eastern Time.”
It moves the end to 17:00, reconfirmed for Christmas Eve by
`NYSE-TU-110000117350` and by the later annual calendars. All of these
short days retain the usual queue and early trading. The core starts at
09:30 and gives way to late trading at 13:00. Option exceptions are outside
this scope. The 2027 Christmas footnote is attached to the observed closure
on Friday, December 24. It identifies no short session on December 23.

For every post-Pillar short day the replacement includes the 06:30
queue and 07:00 early opening. The overnight provisions in the December
2026 calendar and `NYSE-GROUP-2029` are specific to NYSE Arca Equities.

The `NYSE-TU` identifiers refer to the operator's dated Trader Updates.
The JSON captures preserve the operator's own prose from the public
notification archive. Match the numeric ID to its `body` field.

### 2010

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2010-01-01 | closed | New Year’s Day | `NYSE-HOL-2010` | T1 | Friday, January 01 |
| 2010-01-18 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2010` | T1 | Monday, January 18 |
| 2010-02-15 | closed | Washington’s Birthday | `NYSE-HOL-2010` | T1 | Monday, February 15 |
| 2010-04-02 | closed | Good Friday | `NYSE-HOL-2010` | T1 | Friday, April 02 |
| 2010-05-31 | closed | Memorial Day | `NYSE-HOL-2010` | T1 | Monday, May 31 |
| 2010-07-05 | closed | Independence Day | `NYSE-HOL-2010` | T1 | Monday, July 05 |
| 2010-09-06 | closed | Labor Day | `NYSE-HOL-2010` | T1 | Monday, September 06 |
| 2010-11-25 | closed | Thanksgiving | `NYSE-HOL-2010` | T1 | Thursday, November 25 |
| 2010-11-26 | early close | regular close 13:00 ET | `NYSE-HOL-2010LATE` | T1 | Friday after Thanksgiving |
| 2010-12-24 | closed | Christmas | `NYSE-HOL-2010` | T1 | Friday, December 24 |

### 2011

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2011-01-17 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2011` | T1 | Monday, January 17 |
| 2011-02-21 | closed | Washington’s Birthday | `NYSE-HOL-2011` | T1 | Monday, February 21 |
| 2011-04-22 | closed | Good Friday | `NYSE-HOL-2011` | T1 | Friday, April 22 |
| 2011-05-30 | closed | Memorial Day | `NYSE-HOL-2011` | T1 | Monday, May 30 |
| 2011-07-04 | closed | Independence Day | `NYSE-HOL-2011` | T1 | Monday, July 04 |
| 2011-09-05 | closed | Labor Day | `NYSE-HOL-2011` | T1 | Monday, September 05 |
| 2011-11-24 | closed | Thanksgiving | `NYSE-HOL-2011` | T1 | Thursday, November 24 |
| 2011-11-25 | early close | regular close 13:00 ET | `NYSE-HOL-2011` | T1 | Friday after Thanksgiving |
| 2011-12-26 | closed | Christmas | `NYSE-HOL-2011` | T1 | Monday, December 26 |

### 2012

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2012-01-02 | closed | New Year’s Day | `NYSE-HOL-2011` | T1 | Monday, January 02 |
| 2012-01-16 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2011` | T1 | Monday, January 16 |
| 2012-02-20 | closed | Washington’s Birthday | `NYSE-HOL-2011` | T1 | Monday, February 20 |
| 2012-04-06 | closed | Good Friday | `NYSE-HOL-2011` | T1 | Friday, April 06 |
| 2012-05-28 | closed | Memorial Day | `NYSE-HOL-2011` | T1 | Monday, May 28 |
| 2012-07-03 | early close | regular close 13:00 ET | `NYSE-HOL-2011` | T1 | Independence Day eve |
| 2012-07-04 | closed | Independence Day | `NYSE-HOL-2011` | T1 | Wednesday, July 04 |
| 2012-09-03 | closed | Labor Day | `NYSE-HOL-2011` | T1 | Monday, September 03 |
| 2012-10-29 | closed | Hurricane Sandy | `NYSE-SANDY-2012A` | T1 | Monday, October 29 |
| 2012-10-30 | closed | Hurricane Sandy | `NYSE-SANDY-2012B` | T1 | Tuesday, October 30 |
| 2012-11-22 | closed | Thanksgiving | `NYSE-HOL-2011` | T1 | Thursday, November 22 |
| 2012-11-23 | early close | regular close 13:00 ET | `NYSE-HOL-2011` | T1 | Friday after Thanksgiving |
| 2012-12-24 | early close | regular close 13:00 ET | `NYSE-HOL-2011` | T1 | Christmas Eve |
| 2012-12-25 | closed | Christmas | `NYSE-HOL-2011` | T1 | Tuesday, December 25 |

### 2013

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2013-01-01 | closed | New Year’s Day | `NYSE-HOL-2011` | T1 | Tuesday, January 01 |
| 2013-01-21 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2011` | T1 | Monday, January 21 |
| 2013-02-18 | closed | Washington’s Birthday | `NYSE-HOL-2011` | T1 | Monday, February 18 |
| 2013-03-29 | closed | Good Friday | `NYSE-HOL-2011` | T1 | Friday, March 29 |
| 2013-05-27 | closed | Memorial Day | `NYSE-HOL-2011` | T1 | Monday, May 27 |
| 2013-07-03 | early close | regular close 13:00 ET | `NYSE-HOL-2011` | T1 | Independence Day eve |
| 2013-07-04 | closed | Independence Day | `NYSE-HOL-2011` | T1 | Thursday, July 04 |
| 2013-09-02 | closed | Labor Day | `NYSE-HOL-2011` | T1 | Monday, September 02 |
| 2013-11-28 | closed | Thanksgiving | `NYSE-HOL-2011` | T1 | Thursday, November 28 |
| 2013-11-29 | early close | regular close 13:00 ET | `NYSE-HOL-2011` | T1 | Friday after Thanksgiving |
| 2013-12-24 | early close | regular close 13:00 ET | `NYSE-HOL-2011` | T1 | Christmas Eve |
| 2013-12-25 | closed | Christmas | `NYSE-HOL-2011` | T1 | Wednesday, December 25 |

### 2014

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2014-01-01 | closed | New Year’s Day | `NYSE-HOL-2014` | T1 | Wednesday, January 01 |
| 2014-01-20 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2014` | T1 | Monday, January 20 |
| 2014-02-17 | closed | Washington’s Birthday | `NYSE-HOL-2014` | T1 | Monday, February 17 |
| 2014-04-18 | closed | Good Friday | `NYSE-HOL-2014` | T1 | Friday, April 18 |
| 2014-05-26 | closed | Memorial Day | `NYSE-HOL-2014` | T1 | Monday, May 26 |
| 2014-07-03 | early close | regular close 13:00 ET | `NYSE-HOL-2014` | T1 | Independence Day eve |
| 2014-07-04 | closed | Independence Day | `NYSE-HOL-2014` | T1 | Friday, July 04 |
| 2014-09-01 | closed | Labor Day | `NYSE-HOL-2014` | T1 | Monday, September 01 |
| 2014-11-27 | closed | Thanksgiving | `NYSE-HOL-2014` | T1 | Thursday, November 27 |
| 2014-11-28 | early close | regular close 13:00 ET | `NYSE-HOL-2014` | T1 | Friday after Thanksgiving |
| 2014-12-24 | early close | regular close 13:00 ET | `NYSE-HOL-2014` | T1 | Christmas Eve |
| 2014-12-25 | closed | Christmas | `NYSE-HOL-2014` | T1 | Thursday, December 25 |

### 2015

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2015-01-01 | closed | New Year’s Day | `NYSE-HOL-2015` | T1 | Thursday, January 01 |
| 2015-01-19 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2015` | T1 | Monday, January 19 |
| 2015-02-16 | closed | Washington’s Birthday | `NYSE-HOL-2015` | T1 | Monday, February 16 |
| 2015-04-03 | closed | Good Friday | `NYSE-HOL-2015` | T1 | Friday, April 03 |
| 2015-05-25 | closed | Memorial Day | `NYSE-HOL-2015` | T1 | Monday, May 25 |
| 2015-07-03 | closed | Independence Day | `NYSE-HOL-2015` | T1 | Friday, July 03 |
| 2015-09-07 | closed | Labor Day | `NYSE-HOL-2015` | T1 | Monday, September 07 |
| 2015-11-26 | closed | Thanksgiving | `NYSE-HOL-2015` | T1 | Thursday, November 26 |
| 2015-11-27 | early close | regular close 13:00 ET | `NYSE-HOL-2015` | T1 | Friday after Thanksgiving |
| 2015-12-24 | early close | regular close 13:00 ET | `NYSE-HOL-2015` | T1 | Christmas Eve |
| 2015-12-25 | closed | Christmas | `NYSE-HOL-2015` | T1 | Friday, December 25 |

### 2016

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2016-01-01 | closed | New Year’s Day | `NYSE-HOL-2016` | T1 | Friday, January 01 |
| 2016-01-18 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2016` | T1 | Monday, January 18 |
| 2016-02-15 | closed | Washington’s Birthday | `NYSE-HOL-2016` | T1 | Monday, February 15 |
| 2016-03-25 | closed | Good Friday | `NYSE-HOL-2016` | T1 | Friday, March 25 |
| 2016-05-30 | closed | Memorial Day | `NYSE-HOL-2016` | T1 | Monday, May 30 |
| 2016-07-04 | closed | Independence Day | `NYSE-HOL-2016` | T1 | Monday, July 04 |
| 2016-09-05 | closed | Labor Day | `NYSE-HOL-2016` | T1 | Monday, September 05 |
| 2016-11-24 | closed | Thanksgiving | `NYSE-HOL-2016` | T1 | Thursday, November 24 |
| 2016-11-25 | early close | regular close 13:00 ET | `NYSE-HOL-2016` | T1 | Friday after Thanksgiving |
| 2016-12-26 | closed | Christmas | `NYSE-HOL-2016` | T1 | Monday, December 26 |

### 2017

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2017-01-02 | closed | New Year’s Day | `NYSE-HOL-2017` | T1 | Monday, January 02 |
| 2017-01-16 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2017` | T1 | Monday, January 16 |
| 2017-02-20 | closed | Washington’s Birthday | `NYSE-HOL-2017` | T1 | Monday, February 20 |
| 2017-04-14 | closed | Good Friday | `NYSE-HOL-2017` | T1 | Friday, April 14 |
| 2017-05-29 | closed | Memorial Day | `NYSE-HOL-2017` | T1 | Monday, May 29 |
| 2017-07-03 | early close | regular close 13:00 ET | `NYSE-HOL-2017` | T1 | Independence Day eve |
| 2017-07-04 | closed | Independence Day | `NYSE-HOL-2017` | T1 | Tuesday, July 04 |
| 2017-09-04 | closed | Labor Day | `NYSE-HOL-2017` | T1 | Monday, September 04 |
| 2017-11-23 | closed | Thanksgiving | `NYSE-HOL-2017` | T1 | Thursday, November 23 |
| 2017-11-24 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-110000078374` | T1 | Friday after Thanksgiving |
| 2017-12-25 | closed | Christmas | `NYSE-HOL-2017` | T1 | Monday, December 25 |

### 2018

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2018-01-01 | closed | New Year’s Day | `NYSE-HOL-2018` | T1 | Monday, January 01 |
| 2018-01-15 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2018` | T1 | Monday, January 15 |
| 2018-02-19 | closed | Washington’s Birthday | `NYSE-HOL-2018` | T1 | Monday, February 19 |
| 2018-03-30 | closed | Good Friday | `NYSE-HOL-2018` | T1 | Friday, March 30 |
| 2018-05-28 | closed | Memorial Day | `NYSE-HOL-2018` | T1 | Monday, May 28 |
| 2018-07-03 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-HOL-2018` | T1 | Independence Day eve |
| 2018-07-04 | closed | Independence Day | `NYSE-HOL-2018` | T1 | Wednesday, July 04 |
| 2018-09-03 | closed | Labor Day | `NYSE-HOL-2018` | T1 | Monday, September 03 |
| 2018-11-22 | closed | Thanksgiving | `NYSE-HOL-2018` | T1 | Thursday, November 22 |
| 2018-11-23 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-TU-110000111900` | T1 | Friday after Thanksgiving |
| 2018-12-05 | closed | Bush national day of mourning | `NYSE-BUSH-2018` | T1 | Wednesday, December 05 |
| 2018-12-24 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-TU-110000117350` | T1 | Christmas Eve |
| 2018-12-25 | closed | Christmas | `NYSE-HOL-2018` | T1 | Tuesday, December 25 |

### 2019

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2019-01-01 | closed | New Year’s Day | `NYSE-HOL-2019` | T1 | Tuesday, January 01 |
| 2019-01-21 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2019` | T1 | Monday, January 21 |
| 2019-02-18 | closed | Washington’s Birthday | `NYSE-HOL-2019` | T1 | Monday, February 18 |
| 2019-04-19 | closed | Good Friday | `NYSE-HOL-2019` | T1 | Friday, April 19 |
| 2019-05-27 | closed | Memorial Day | `NYSE-HOL-2019` | T1 | Monday, May 27 |
| 2019-07-03 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2019` | T1 | Independence Day eve |
| 2019-07-04 | closed | Independence Day | `NYSE-HOL-2019` | T1 | Thursday, July 04 |
| 2019-09-02 | closed | Labor Day | `NYSE-HOL-2019` | T1 | Monday, September 02 |
| 2019-11-28 | closed | Thanksgiving | `NYSE-HOL-2019` | T1 | Thursday, November 28 |
| 2019-11-29 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2019` | T1 | Friday after Thanksgiving |
| 2019-12-24 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2019` | T1 | Christmas Eve |
| 2019-12-25 | closed | Christmas | `NYSE-HOL-2019` | T1 | Wednesday, December 25 |

### 2020

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2020-01-01 | closed | New Year’s Day | `NYSE-HOL-2020` | T1 | Wednesday, January 01 |
| 2020-01-20 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2020` | T1 | Monday, January 20 |
| 2020-02-17 | closed | Washington’s Birthday | `NYSE-HOL-2020` | T1 | Monday, February 17 |
| 2020-04-10 | closed | Good Friday | `NYSE-HOL-2020` | T1 | Friday, April 10 |
| 2020-05-25 | closed | Memorial Day | `NYSE-HOL-2020` | T1 | Monday, May 25 |
| 2020-07-03 | closed | Independence Day | `NYSE-HOL-2020` | T1 | Friday, July 03 |
| 2020-09-07 | closed | Labor Day | `NYSE-HOL-2020` | T1 | Monday, September 07 |
| 2020-11-26 | closed | Thanksgiving | `NYSE-HOL-2020` | T1 | Thursday, November 26 |
| 2020-11-27 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2020` | T1 | Friday after Thanksgiving |
| 2020-12-24 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2020` | T1 | Christmas Eve |
| 2020-12-25 | closed | Christmas | `NYSE-HOL-2020` | T1 | Friday, December 25 |

### 2021

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2021-01-01 | closed | New Year’s Day | `NYSE-HOL-2021` | T1 | Friday, January 01 |
| 2021-01-18 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2021` | T1 | Monday, January 18 |
| 2021-02-15 | closed | Washington’s Birthday | `NYSE-HOL-2021` | T1 | Monday, February 15 |
| 2021-04-02 | closed | Good Friday | `NYSE-HOL-2021` | T1 | Friday, April 02 |
| 2021-05-31 | closed | Memorial Day | `NYSE-HOL-2021` | T1 | Monday, May 31 |
| 2021-07-05 | closed | Independence Day | `NYSE-HOL-2021` | T1 | Monday, July 05 |
| 2021-09-06 | closed | Labor Day | `NYSE-HOL-2021` | T1 | Monday, September 06 |
| 2021-11-25 | closed | Thanksgiving | `NYSE-HOL-2021` | T1 | Thursday, November 25 |
| 2021-11-26 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2021` | T1 | Friday after Thanksgiving |
| 2021-12-24 | closed | Christmas | `NYSE-HOL-2021` | T1 | Friday, December 24 |

### 2022

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2022-01-17 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2022` | T1 | Monday, January 17 |
| 2022-02-21 | closed | Washington’s Birthday | `NYSE-HOL-2022` | T1 | Monday, February 21 |
| 2022-04-15 | closed | Good Friday | `NYSE-HOL-2022` | T1 | Friday, April 15 |
| 2022-05-30 | closed | Memorial Day | `NYSE-HOL-2022` | T1 | Monday, May 30 |
| 2022-06-20 | closed | Juneteenth | `NYSE-HOL-2022` | T1 | Monday, June 20 |
| 2022-07-04 | closed | Independence Day | `NYSE-HOL-2022` | T1 | Monday, July 04 |
| 2022-09-05 | closed | Labor Day | `NYSE-HOL-2022` | T1 | Monday, September 05 |
| 2022-11-24 | closed | Thanksgiving | `NYSE-HOL-2022` | T1 | Thursday, November 24 |
| 2022-11-25 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2022` | T1 | Friday after Thanksgiving |
| 2022-12-26 | closed | Christmas | `NYSE-HOL-2022` | T1 | Monday, December 26 |

### 2023

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2023-01-02 | closed | New Year’s Day | `NYSE-HOL-2023` | T1 | Monday, January 02 |
| 2023-01-16 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2023` | T1 | Monday, January 16 |
| 2023-02-20 | closed | Washington’s Birthday | `NYSE-HOL-2023` | T1 | Monday, February 20 |
| 2023-04-07 | closed | Good Friday | `NYSE-HOL-2023` | T1 | Friday, April 07 |
| 2023-05-29 | closed | Memorial Day | `NYSE-HOL-2023` | T1 | Monday, May 29 |
| 2023-06-19 | closed | Juneteenth | `NYSE-HOL-2023` | T1 | Monday, June 19 |
| 2023-07-03 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2023` | T1 | Independence Day eve |
| 2023-07-04 | closed | Independence Day | `NYSE-HOL-2023` | T1 | Tuesday, July 04 |
| 2023-09-04 | closed | Labor Day | `NYSE-HOL-2023` | T1 | Monday, September 04 |
| 2023-11-23 | closed | Thanksgiving | `NYSE-HOL-2023` | T1 | Thursday, November 23 |
| 2023-11-24 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2023` | T1 | Friday after Thanksgiving |
| 2023-12-25 | closed | Christmas | `NYSE-HOL-2023` | T1 | Monday, December 25 |

### 2024

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2024-01-01 | closed | New Year’s Day | `NYSE-HOL-2024` | T1 | Monday, January 01 |
| 2024-01-15 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2024` | T1 | Monday, January 15 |
| 2024-02-19 | closed | Washington’s Birthday | `NYSE-HOL-2024` | T1 | Monday, February 19 |
| 2024-03-29 | closed | Good Friday | `NYSE-HOL-2024` | T1 | Friday, March 29 |
| 2024-05-27 | closed | Memorial Day | `NYSE-HOL-2024` | T1 | Monday, May 27 |
| 2024-06-19 | closed | Juneteenth | `NYSE-HOL-2024` | T1 | Wednesday, June 19 |
| 2024-07-03 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2024` | T1 | Independence Day eve |
| 2024-07-04 | closed | Independence Day | `NYSE-HOL-2024` | T1 | Thursday, July 04 |
| 2024-09-02 | closed | Labor Day | `NYSE-HOL-2024` | T1 | Monday, September 02 |
| 2024-11-28 | closed | Thanksgiving | `NYSE-HOL-2024` | T1 | Thursday, November 28 |
| 2024-11-29 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2024` | T1 | Friday after Thanksgiving |
| 2024-12-24 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2024` | T1 | Christmas Eve |
| 2024-12-25 | closed | Christmas | `NYSE-HOL-2024` | T1 | Wednesday, December 25 |

### 2025

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2025-01-01 | closed | New Year’s Day | `NYSE-HOL-2025` | T1 | Wednesday, January 01 |
| 2025-01-09 | closed | Carter national day of mourning | `NYSE-CARTER-2025` | T1 | Thursday, January 09 |
| 2025-01-20 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2025` | T1 | Monday, January 20 |
| 2025-02-17 | closed | Washington’s Birthday | `NYSE-HOL-2025` | T1 | Monday, February 17 |
| 2025-04-18 | closed | Good Friday | `NYSE-HOL-2025` | T1 | Friday, April 18 |
| 2025-05-26 | closed | Memorial Day | `NYSE-HOL-2025` | T1 | Monday, May 26 |
| 2025-06-19 | closed | Juneteenth | `NYSE-HOL-2025` | T1 | Thursday, June 19 |
| 2025-07-03 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2025` | T1 | Independence Day eve |
| 2025-07-04 | closed | Independence Day | `NYSE-HOL-2025` | T1 | Friday, July 04 |
| 2025-09-01 | closed | Labor Day | `NYSE-HOL-2025` | T1 | Monday, September 01 |
| 2025-11-27 | closed | Thanksgiving | `NYSE-HOL-2025` | T1 | Thursday, November 27 |
| 2025-11-28 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2025` | T1 | Friday after Thanksgiving |
| 2025-12-24 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2025` | T1 | Christmas Eve |
| 2025-12-25 | closed | Christmas | `NYSE-HOL-2025` | T1 | Thursday, December 25 |

### 2026

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2026-01-01 | closed | New Year’s Day | `NYSE-HOL-2026-DEC` | T1 | Thursday, January 01 |
| 2026-01-19 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2026-DEC` | T1 | Monday, January 19 |
| 2026-02-16 | closed | Washington’s Birthday | `NYSE-HOL-2026-DEC` | T1 | Monday, February 16 |
| 2026-04-03 | closed | Good Friday | `NYSE-HOL-2026-DEC` | T1 | Friday, April 03 |
| 2026-05-25 | closed | Memorial Day | `NYSE-HOL-2026-DEC` | T1 | Monday, May 25 |
| 2026-06-19 | closed | Juneteenth | `NYSE-HOL-2026-DEC` | T1 | Friday, June 19 |
| 2026-07-03 | closed | Independence Day | `NYSE-HOL-2026-DEC` | T1 | Friday, July 03 |
| 2026-09-07 | closed | Labor Day | `NYSE-HOL-2026-DEC` | T1 | Monday, September 07 |
| 2026-11-26 | closed | Thanksgiving | `NYSE-HOL-2026-DEC` | T1 | Thursday, November 26 |
| 2026-11-27 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2026-DEC` | T1 | Friday after Thanksgiving |
| 2026-12-24 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2026-DEC` | T1 | Christmas Eve |
| 2026-12-25 | closed | Christmas | `NYSE-HOL-2026-DEC` | T1 | Friday, December 25 |

### 2027

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2027-01-01 | closed | New Year’s Day | `NYSE-GROUP-2029` | T1 | Friday, January 01 |
| 2027-01-18 | closed | Martin Luther King Jr. Day | `NYSE-GROUP-2029` | T1 | Monday, January 18 |
| 2027-02-15 | closed | Washington’s Birthday | `NYSE-GROUP-2029` | T1 | Monday, February 15 |
| 2027-03-26 | closed | Good Friday | `NYSE-GROUP-2029` | T1 | Friday, March 26 |
| 2027-05-31 | closed | Memorial Day | `NYSE-GROUP-2029` | T1 | Monday, May 31 |
| 2027-06-18 | closed | Juneteenth | `NYSE-GROUP-2029` | T1 | Friday, June 18 |
| 2027-07-05 | closed | Independence Day | `NYSE-GROUP-2029` | T1 | Monday, July 05 |
| 2027-09-06 | closed | Labor Day | `NYSE-GROUP-2029` | T1 | Monday, September 06 |
| 2027-11-25 | closed | Thanksgiving | `NYSE-GROUP-2029` | T1 | Thursday, November 25 |
| 2027-11-26 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-GROUP-2029` | T1 | Friday after Thanksgiving |
| 2027-12-24 | closed | Christmas | `NYSE-GROUP-2029` | T1 | Friday, December 24 |

### 2028

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2028-01-17 | closed | Martin Luther King Jr. Day | `NYSE-GROUP-2029` | T1 | Monday, January 17 |
| 2028-02-21 | closed | Washington’s Birthday | `NYSE-GROUP-2029` | T1 | Monday, February 21 |
| 2028-04-14 | closed | Good Friday | `NYSE-GROUP-2029` | T1 | Friday, April 14 |
| 2028-05-29 | closed | Memorial Day | `NYSE-GROUP-2029` | T1 | Monday, May 29 |
| 2028-06-19 | closed | Juneteenth | `NYSE-GROUP-2029` | T1 | Monday, June 19 |
| 2028-07-03 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-GROUP-2029` | T1 | Independence Day eve |
| 2028-07-04 | closed | Independence Day | `NYSE-GROUP-2029` | T1 | Tuesday, July 04 |
| 2028-09-04 | closed | Labor Day | `NYSE-GROUP-2029` | T1 | Monday, September 04 |
| 2028-11-23 | closed | Thanksgiving | `NYSE-GROUP-2029` | T1 | Thursday, November 23 |
| 2028-11-24 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-GROUP-2029` | T1 | Friday after Thanksgiving |
| 2028-12-25 | closed | Christmas | `NYSE-GROUP-2029` | T1 | Monday, December 25 |

### 2029

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2029-01-01 | closed | New Year’s Day | `NYSE-GROUP-2029` | T1 | Monday, January 01 |
| 2029-01-15 | closed | Martin Luther King Jr. Day | `NYSE-GROUP-2029` | T1 | Monday, January 15 |
| 2029-02-19 | closed | Washington’s Birthday | `NYSE-GROUP-2029` | T1 | Monday, February 19 |
| 2029-03-30 | closed | Good Friday | `NYSE-GROUP-2029` | T1 | Friday, March 30 |
| 2029-05-28 | closed | Memorial Day | `NYSE-GROUP-2029` | T1 | Monday, May 28 |
| 2029-06-19 | closed | Juneteenth | `NYSE-GROUP-2029` | T1 | Tuesday, June 19 |
| 2029-07-03 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-GROUP-2029` | T1 | Independence Day eve |
| 2029-07-04 | closed | Independence Day | `NYSE-GROUP-2029` | T1 | Wednesday, July 04 |
| 2029-09-03 | closed | Labor Day | `NYSE-GROUP-2029` | T1 | Monday, September 03 |
| 2029-11-22 | closed | Thanksgiving | `NYSE-GROUP-2029` | T1 | Thursday, November 22 |
| 2029-11-23 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-GROUP-2029` | T1 | Friday after Thanksgiving |
| 2029-12-24 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-GROUP-2029` | T1 | Christmas Eve |
| 2029-12-25 | closed | Christmas | `NYSE-GROUP-2029` | T1 | Tuesday, December 25 |

### Documents

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `NYSE-HOL-2010` | 2010-01-01 .. 2011-12-31 | <https://web.archive.org/web/20100208104805id_/https://www.nyse.com/about/newsevents/1176373643795.html> | captured 2010-02-08, retrieved 2026-09-27 | T1 | `63cd364803122479ed9dec3abdfef7b1ebe9c19d6c30ab6ce69db51c50b83607` |
| `NYSE-HOL-2010LATE` | 2010-11-26 .. 2011-12-31 | <https://web.archive.org/web/20101203013357id_/https://www.nyse.com/about/newsevents/1176373643795.html> | captured 2010-12-03, retrieved 2026-09-27 | T1 | `abab3022188dbf14665db5bc94a9c8cd8a9782b44c9bb933f6153e1457751d87` |
| `NYSE-HOL-2011` | 2011-01-01 .. 2013-12-31 | <https://web.archive.org/web/20110702021005id_/https://www.nyse.com/about/newsevents/1176373643795.html> | captured 2011-07-02, retrieved 2026-09-27 | T1 | `4a54a54923e01ce867992cb8328a50f23b3af75437aa7724b3b84c3d932ea5d6` |
| `NYSE-SANDY-2012A` | 2012-10-29 | <https://www.nyse.com/press/1351243418010.html> | captured 2012-11-01, retrieved 2026-09-27 | T1 | `01e6ac79aaa6feaf26273ff2e5b31826b01907243de18aed4d4f6cc67d215751` |
| `NYSE-SANDY-2012B` | 2012-10-30 | <https://www.nyse.com/press/1351243421978.html> | captured 2012-11-02, retrieved 2026-09-27 | T1 | `33e019250494c1935c0ac9a0f900fdadd6c09c7f76d7f55163c763e1205073f4` |
| `NYSE-HOL-2014` | 2014-01-01 .. 2015-12-31 | <https://web.archive.org/web/20141124052340id_/https://www.nyse.com/markets/hours-calendars> | captured 2014-11-24, retrieved 2026-09-27 | T1 | `df0829142b81b746d41c084a8b361c4abf239d878b9933537f57aee8671adfc0` |
| `NYSE-HOL-2015` | 2015-01-01 .. 2017-12-31 | <https://web.archive.org/web/20151225081701id_/https://www.nyse.com/markets/hours-calendars> | captured 2015-12-25, retrieved 2026-09-27 | T1 | `0ac69e6e3d4e42ff4c2bae49223b294a7e49d1992dcb2477fb0d8cedc260662f` |
| `NYSE-HOL-2016` | 2016-01-01 .. 2018-12-31 | <https://web.archive.org/web/20160909175058id_/https://www.nyse.com/markets/hours-calendars> | captured 2016-09-09, retrieved 2026-09-27 | T1 | `3d75bd0fd16fb9e54ffc5de2c029d18857fd7df07b75f42801f05aa678f0f0b1` |
| `NYSE-HOL-2017` | 2017-01-01 .. 2019-12-31 | <https://web.archive.org/web/20170902160103id_/https://www.nyse.com/markets/hours-calendars> | captured 2017-09-02, retrieved 2026-09-27 | T1 | `a2b7b8eb6c57408d0cb780c3f48b6b7997c3253726ca349c3b0fb91da90b5f44` |
| `NYSE-TU-110000078374` | 2017-11-24 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=10916&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-110000078374.json`) | T1 | `6941eb907fe3bca8562deaabe51c2e376fad93bfe7e564fed9551c8e66c0063c` |
| `NYSE-HOL-2018` | 2018-01-01 .. 2020-12-31 | <https://web.archive.org/web/20180901004308id_/https://www.nyse.com/markets/hours-calendars> | captured 2018-09-01, retrieved 2026-09-27 | T1 | `dfd6ef772a5e3e816b4e394249b347c2e2c1c833a4d2fbcf5471399c7739a8ed` |
| `NYSE-TU-110000111900` | 2018-11-23 and prior short-day rule | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=11722&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-110000111900.json`) | T1 | `30c6fb6383ef4e43260ebaca325e931b67ede434bb2887a954cf989fde4141d8` |
| `NYSE-BUSH-2018` | 2018-12-05 | <https://ir.theice.com/press/news-details/2018/New-York-Stock-Exchange-to-Honor-President-George-H-W-Bush/default.aspx> | retrieved 2026-12-27 | T1 | `8100ef251cb4f5bbd528efdb2992dcf495db43e23c38c25075079b1d110dd242` |
| `NYSE-TU-110000117350` | 2018-12-24 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=11778&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-110000117350.json`) | T1 | `000c2aaa1b64a0288a03d5ae6d4354ed961ebf4817e7a79867c074e787ce781d` |
| `NYSE-HOL-2019` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20190902131814id_/https://www.nyse.com/markets/hours-calendars> | captured 2019-09-02, retrieved 2026-09-27 | T1 | `fffbd78bec84d0cf962acffc8adb205aa2730edd4a70552cd5327783c5501ca1` |
| `NYSE-HOL-2020` | 2020-01-01 .. 2022-12-31 | <https://web.archive.org/web/20200904174658id_/https://www.nyse.com/markets/hours-calendars> | captured 2020-09-04, retrieved 2026-09-27 | T1 | `9ffde1b57bd7fee83b95adfbe4bad77d40f715e39463d3416f5e13a3530dc48a` |
| `NYSE-HOL-2021` | 2021-01-01 .. 2023-12-31 | <https://web.archive.org/web/20210905140537id_/https://www.nyse.com/markets/hours-calendars> | captured 2021-09-05, retrieved 2026-09-27 | T1 | `a59ce59af7259b81582b1627aa8a6d8ced18355fa410e3cb758b0154693e84b3` |
| `NYSE-HOL-2022` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20220901141553id_/https://www.nyse.com/markets/hours-calendars> | captured 2022-09-01, retrieved 2026-09-27 | T1 | `b766c50b82e21a0f9d70946dcc95f74a7da424ef23b15f7c7ce44a750cc71b0d` |
| `NYSE-HOL-2023` | 2023-01-01 .. 2025-12-31 | <https://web.archive.org/web/20230903115422id_/https://www.nyse.com/markets/hours-calendars> | captured 2023-09-03, retrieved 2026-09-27 | T1 | `cb79b8a8127778306ffb13d167f6662a153d5444a3e27e1e33aeca3335a01035` |
| `NYSE-HOL-2024` | 2024-01-01 .. 2026-12-31 | <https://web.archive.org/web/20240901130644id_/https://www.nyse.com/markets/hours-calendars> | captured 2024-09-01, retrieved 2026-09-27 | T1 | `408f99c7809dd412e00903a98ae5029cb9b74607b9d1773c6a94b1314f22ceea` |
| `NYSE-HOL-2025` | 2025-01-01 .. 2027-12-31 | <https://web.archive.org/web/20250901035035id_/https://www.nyse.com/markets/hours-calendars> | captured 2025-09-01, retrieved 2026-09-27 | T1 | `f5d72690309f62db4ae40a04048dbf5d69ac63095490a9a24efcf3cf7264a7ff` |
| `NYSE-CARTER-2025` | 2025-01-09 | <https://ir.theice.com/press/news-details/2024/The-New-York-Stock-Exchange-Will-Close-Markets-on-January-9-to-Honor-the-Passing-of-Former-President-Jimmy-Carter-on-National-Day-of-Mourning/default.aspx> | captured 2024-12-30, retrieved 2026-09-27 | T1 | `ea4d74e47babed59481977b0ff5950a189015a099901702cadd72582d667501e` |
| `NYSE-HOL-2026-DEC` | 2026-01-01 .. 2028-12-31 | <https://www.nyse.com/trade/hours-calendars> | retrieved 2026-12-19 UTC (`reviews/2026-12-19-sweep/us_equities/nyse_hours_calendars_2026-12-19.html`) | T1 | `ef96db5e183821fd6072b02e215b63727c43daffb0601d0b106a108984e007a1` |
| `NYSE-GROUP-2029` | 2027-01-01 .. 2029-12-31 | <https://ir.theice.com/press/news-details/2026/NYSE-Group-Announces-2027-2028-and-2029-Holiday-and-Early-Closings-Calendar/default.aspx> | retrieved 2026-12-27 | T1 | `5d807e9538be4fb70d53cdd78b26588abbb2f6b2b6cfe06a68cc302afb225053` |
| `NYSE-TU-13398` | 2014-07-03 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=7950&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-13398.json`) | T1 | `50082c16a35cf61069681d43b1dec1cda8b1ec9c5576cb5c07a2df5032742822` |

## Sources

Per-source retrieval dates were not recorded before the 2026-09-12
migration; where a later targeted review, capture or document date is recorded
beside a source below, that date governs for that source, and dates are added
as each source is re-verified.

- <https://www.nyse.com/trade/hours-calendars?os=.> — NYSE American hours and calendars, the current 06:30–20:00 envelope.
- <https://www.federalregister.gov/documents/2017/02/15/2017-02990/self-regulatory-organizations-nyse-mkt-llc-notice-of-filing-of-proposed-rule-change-to-adopt-new> — SR-NYSEMKT-2017-01 (82 FR 10814), adopting Rule 7.34E(a)(1).
- <https://www.federalregister.gov/documents/2018/03/29/2018-06339/self-regulatory-organizations-new-york-stock-exchange-llc-notice-of-filing-of-amendment-no-1-and> — 83 FR 13553: "NYSE American's cash equities market transitioned to Pillar on July 24, 2017."
- <https://www.nyse.com/publicdocs/nyse/markets/nyse-american/Pillar_Update_NYSE_American_March_2017.pdf> — the operator's March-2017 Pillar update.
- <https://www.nyse.com/publicdocs/nyse/markets/nyse-american/Pillar_Update_NYSE_American_Weekend_Test_Update_July21_2017.pdf> — the 2017-07-21 weekend-test update naming the production day.
- <https://www.sec.gov/rules/sro/nyseamex/2010/34-61890.pdf> — a 2010 NYSE Amex filing from the off-hours crossing era.
- <https://www.federalregister.gov/documents/2024/02/29/2024-04168/self-regulatory-organizations-new-york-stock-exchange-llc-notice-of-filing-and-immediate> — 89 FR 14909, which records Crossing Session II running until 18:30 on 2024-01-31.
- <https://www.federalregister.gov/documents/full_text/text/2022/08/18/2022-17750.txt> — SR-NYSEAMER-2022-35 (87 FR 50894), deleting Rule 7.39E and designating 2022-09-01 as the decommissioning day.

## Gaps and residual risks

- **Off-hours trading (#455).** NYSE Amex participated in the Off-Hours
  Trading Facility at the floor. Crossing Session I ended in 2009. For
  Crossing Session II the pre-Pillar opening, closing and order acceptance
  times and intervening amendments remain unverified. Only the regular
  09:30–16:00 session is modelled until the 2017-07-24 transition. Closing
  the executable gap requires the facility’s historical timetable and
  applicable changes. The NYSE American filing SR-NYSEAMER-2022-35 dates
  its Rule 7.39E decommissioning to 2022-09-01. The 2024-01-31 reference
  in 89 FR 14909 concerns NYSE itself.
- **Order entry.** The post-Pillar queue is established by Rule 7.34E(a)(1)
  and the operator’s production notice. NYSE American Options has its own
  identity, `nyse_american_options`.

> Shared module. The narrative for
> [`nyse.rs`](../../src/calendar/schedules/equities/us/nyse.rs)
> lives in [`nyse`](nyse.md#module-narrative-moved-from-srccalendarschedulesequitiesusnysers-on-2026-09-12-utc).
> Sibling identities: [`nyse_arca`](nyse_arca.md), [`nyse_national`](nyse_national.md), [`nyse_texas`](nyse_texas.md).
