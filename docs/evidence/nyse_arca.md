<!-- SPDX-License-Identifier: MIT-0 -->

# `nyse_arca` — evidence

- **Kind:** `Exchange`
- **Owner module:** [`nyse.rs`](../../src/calendar/schedules/equities/us/nyse.rs)
- **Source sets:** [`US-NYSE-EQUITIES`](../schedules/sources.md#us-nyse-equities)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-09-12 UTC)

Gap closed 2026-09-02. The acceptance edge is rulebook text throughout: pre-Pillar Rule 7.35(a)(1) began accepting orders 30 minutes before the 04:00 Opening Session, and the Pillar I filing carried that into Rule 7.34-E(a)(1) "without any substantive differences" (80 FR 28721), so 03:30 is carried back to the January-2010 floor with no cutover asserted. SR-NYSEArca-2021-71 (86 FR 46296) moved it to 90 minutes and deferred production to a Trader Update; that Trader Update, issued 2021-08-11 and repeated 2021-09-09, names the day without condition — "Beginning on Monday, September 13, 2021, NYSE Arca will change the time for order entry to 2:30 a.m. ET" — and archived captures of the exchange's hours page show 3:30 on 2021-09-12 and 2:30 on 2021-09-27. This daytime envelope applied until the overnight launch below. Arca Options has its own identity, `nyse_arca_options`.

## Revision rows

- 2021-09-13 — T1 — NYSE Trader Update 2021-08-11 — order entry moves from 03:30 to 02:30 ET, 90 minutes before the 04:00 Opening Session.

## Dated selectors

- 2026-12-06 — T1 — NYSE-TU-2026-12-19-P1 — notice 110000962209, 20:59 ET order entry, 21:00 ET matching.

## Overnight hours (#448, verified 2026-12-27 UTC)

The Pillar update specifies “Entry of orders in all symbols for all trade
sessions begin at 8:59 PM ET”. The 20:40 connectivity and 20:55 start-of-day
messages do not accept orders. The exchange confirms the December 6 launch
and lists Overnight 21:00–04:00, Early 04:00–09:30, Core 09:30–16:00 and Late
16:00–20:00 ET. This resolves the temporary rule's readiness condition.
The first queue opens at 01:59 UTC on December 7. It replaces the 02:30
queue, now inside active trading. Other NYSE Group markets keep their hours.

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

The 2010 and 2011 Thanksgiving notices expressly give eligible equities a
13:00–16:00 extended session. The 2012–2015 Trader Updates list separate
core and extended closes under NYSE Arca Equities. The 2016-11-25 and
2017-07-03 notices (`NYSE-TU-110000057004` and `NYSE-TU-110000069400`)
specify shortened trading without a late endpoint. The annual tables give
the 13:00 core close and warn that Arca's extended hours may vary.
`NYSE-TU-110000078374` confirms the 16:00 late close for 2017-11-24.
The retrospective statement below supplies the prior rule for both dates.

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

The queue opens at 03:30, then 02:30 from 2021-09-13, for execution at
04:00. From 2026-12-06, the previous evening's 20:59 queue and 21:00
opening belong to the next trade date. Footnote 1 of `NYSE-GROUP-2029`
and the December 2026 calendar remove the preceding overnight session
for a holiday. Trading resumes that evening when it is Sunday through
Thursday. The Friday exceptions resume on Sunday, including the three
Good Friday weekends. A Thursday Thanksgiving therefore retains its
evening queue and opening for Friday's short session. Christmas Eve
2026 ends at 17:00, followed by the next queue on Sunday, December 27.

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
| 2010-11-26 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-32414616` | T1 | Friday after Thanksgiving |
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
| 2011-11-25 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-32413944` | T1 | Friday after Thanksgiving |
| 2011-12-26 | closed | Christmas | `NYSE-HOL-2011` | T1 | Monday, December 26 |

### 2012

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2012-01-02 | closed | New Year’s Day | `NYSE-HOL-2011` | T1 | Monday, January 02 |
| 2012-01-16 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2011` | T1 | Monday, January 16 |
| 2012-02-20 | closed | Washington’s Birthday | `NYSE-HOL-2011` | T1 | Monday, February 20 |
| 2012-04-06 | closed | Good Friday | `NYSE-HOL-2011` | T1 | Friday, April 06 |
| 2012-05-28 | closed | Memorial Day | `NYSE-HOL-2011` | T1 | Monday, May 28 |
| 2012-07-03 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-11057` | T1 | Independence Day eve |
| 2012-07-04 | closed | Independence Day | `NYSE-HOL-2011` | T1 | Wednesday, July 04 |
| 2012-09-03 | closed | Labor Day | `NYSE-HOL-2011` | T1 | Monday, September 03 |
| 2012-10-29 | closed | Hurricane Sandy | `NYSE-SANDY-2012A` | T1 | Monday, October 29 |
| 2012-10-30 | closed | Hurricane Sandy | `NYSE-SANDY-2012B` | T1 | Tuesday, October 30 |
| 2012-11-22 | closed | Thanksgiving | `NYSE-HOL-2011` | T1 | Thursday, November 22 |
| 2012-11-23 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-11577` | T1 | Friday after Thanksgiving |
| 2012-12-24 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-11697` | T1 | Christmas Eve |
| 2012-12-25 | closed | Christmas | `NYSE-HOL-2011` | T1 | Tuesday, December 25 |

### 2013

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2013-01-01 | closed | New Year’s Day | `NYSE-HOL-2011` | T1 | Tuesday, January 01 |
| 2013-01-21 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2011` | T1 | Monday, January 21 |
| 2013-02-18 | closed | Washington’s Birthday | `NYSE-HOL-2011` | T1 | Monday, February 18 |
| 2013-03-29 | closed | Good Friday | `NYSE-HOL-2011` | T1 | Friday, March 29 |
| 2013-05-27 | closed | Memorial Day | `NYSE-HOL-2011` | T1 | Monday, May 27 |
| 2013-07-03 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-12408` | T1 | Independence Day eve |
| 2013-07-04 | closed | Independence Day | `NYSE-HOL-2011` | T1 | Thursday, July 04 |
| 2013-09-02 | closed | Labor Day | `NYSE-HOL-2011` | T1 | Monday, September 02 |
| 2013-11-28 | closed | Thanksgiving | `NYSE-HOL-2011` | T1 | Thursday, November 28 |
| 2013-11-29 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-12857` | T1 | Friday after Thanksgiving |
| 2013-12-24 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-12936` | T1 | Christmas Eve |
| 2013-12-25 | closed | Christmas | `NYSE-HOL-2011` | T1 | Wednesday, December 25 |

### 2014

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2014-01-01 | closed | New Year’s Day | `NYSE-HOL-2014` | T1 | Wednesday, January 01 |
| 2014-01-20 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2014` | T1 | Monday, January 20 |
| 2014-02-17 | closed | Washington’s Birthday | `NYSE-HOL-2014` | T1 | Monday, February 17 |
| 2014-04-18 | closed | Good Friday | `NYSE-HOL-2014` | T1 | Friday, April 18 |
| 2014-05-26 | closed | Memorial Day | `NYSE-HOL-2014` | T1 | Monday, May 26 |
| 2014-07-03 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-13398` | T1 | Independence Day eve |
| 2014-07-04 | closed | Independence Day | `NYSE-HOL-2014` | T1 | Friday, July 04 |
| 2014-09-01 | closed | Labor Day | `NYSE-HOL-2014` | T1 | Monday, September 01 |
| 2014-11-27 | closed | Thanksgiving | `NYSE-HOL-2014` | T1 | Thursday, November 27 |
| 2014-11-28 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-13478` | T1 | Friday after Thanksgiving |
| 2014-12-24 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-13495` | T1 | Christmas Eve |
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
| 2015-11-27 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-110000014319` | T1 | Friday after Thanksgiving |
| 2015-12-24 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-110000015732` | T1 | Christmas Eve |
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
| 2016-11-25 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-110000111900` | T1 | Friday after Thanksgiving, `NYSE-TU-110000057004` and `NYSE-HOL-2016` |
| 2016-12-26 | closed | Christmas | `NYSE-HOL-2016` | T1 | Monday, December 26 |

### 2017

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2017-01-02 | closed | New Year’s Day | `NYSE-HOL-2017` | T1 | Monday, January 02 |
| 2017-01-16 | closed | Martin Luther King Jr. Day | `NYSE-HOL-2017` | T1 | Monday, January 16 |
| 2017-02-20 | closed | Washington’s Birthday | `NYSE-HOL-2017` | T1 | Monday, February 20 |
| 2017-04-14 | closed | Good Friday | `NYSE-HOL-2017` | T1 | Friday, April 14 |
| 2017-05-29 | closed | Memorial Day | `NYSE-HOL-2017` | T1 | Monday, May 29 |
| 2017-07-03 | replacement blocks | core close 13:00 ET, late close 16:00 ET | `NYSE-TU-110000111900` | T1 | Independence Day eve, `NYSE-TU-110000069400` and `NYSE-HOL-2017` |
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
| 2026-12-24 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-HOL-2026-DEC` | T1 | Christmas Eve, overnight from 2026-12-23 |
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
| 2027-11-26 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-GROUP-2029` | T1 | Friday after Thanksgiving, overnight from 2027-11-25 |
| 2027-12-24 | closed | Christmas | `NYSE-GROUP-2029` | T1 | Friday, December 24 |

### 2028

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2028-01-17 | closed | Martin Luther King Jr. Day | `NYSE-GROUP-2029` | T1 | Monday, January 17 |
| 2028-02-21 | closed | Washington’s Birthday | `NYSE-GROUP-2029` | T1 | Monday, February 21 |
| 2028-04-14 | closed | Good Friday | `NYSE-GROUP-2029` | T1 | Friday, April 14 |
| 2028-05-29 | closed | Memorial Day | `NYSE-GROUP-2029` | T1 | Monday, May 29 |
| 2028-06-19 | closed | Juneteenth | `NYSE-GROUP-2029` | T1 | Monday, June 19 |
| 2028-07-03 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-GROUP-2029` | T1 | Independence Day eve, overnight from 2028-07-02 |
| 2028-07-04 | closed | Independence Day | `NYSE-GROUP-2029` | T1 | Tuesday, July 04 |
| 2028-09-04 | closed | Labor Day | `NYSE-GROUP-2029` | T1 | Monday, September 04 |
| 2028-11-23 | closed | Thanksgiving | `NYSE-GROUP-2029` | T1 | Thursday, November 23 |
| 2028-11-24 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-GROUP-2029` | T1 | Friday after Thanksgiving, overnight from 2028-11-23 |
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
| 2029-07-03 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-GROUP-2029` | T1 | Independence Day eve, overnight from 2029-07-02 |
| 2029-07-04 | closed | Independence Day | `NYSE-GROUP-2029` | T1 | Wednesday, July 04 |
| 2029-09-03 | closed | Labor Day | `NYSE-GROUP-2029` | T1 | Monday, September 03 |
| 2029-11-22 | closed | Thanksgiving | `NYSE-GROUP-2029` | T1 | Thursday, November 22 |
| 2029-11-23 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-GROUP-2029` | T1 | Friday after Thanksgiving, overnight from 2029-11-22 |
| 2029-12-24 | replacement blocks | core close 13:00 ET, late close 17:00 ET | `NYSE-GROUP-2029` | T1 | Christmas Eve, overnight from 2029-12-23 |
| 2029-12-25 | closed | Christmas | `NYSE-GROUP-2029` | T1 | Tuesday, December 25 |

### Documents

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `NYSE-TU-2026-12-19-P1` | 2026-12-06 onward | <https://www.nyse.com/trader-update/history> | retrieved 2026-12-19 UTC (`reviews/2026-12-19-sweep/us_equities/nyse_trader_updates_p1_2026-12-19.json`) | T1 | `95b4e33e31665c23ed2da313ae88a6a9da798f887f67fade19656633ac9dd4ee` |
| `NYSE-ARCA-LAUNCH` | 2026-12-06 onward | <https://www.nyse.com/trade/equities/extended-hours-trading> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/us_equities/arca-launch.html`) | T1 | `c3fa958696ee281912828fb35de1ff3b29b3aaa5f74f921e901fd2137e521b6b` |
| `NYSE-HOL-2010` | 2010-01-01 .. 2011-12-31 | <https://web.archive.org/web/20100208104805id_/https://www.nyse.com/about/newsevents/1176373643795.html> | captured 2010-02-08, retrieved 2026-09-27 | T1 | `63cd364803122479ed9dec3abdfef7b1ebe9c19d6c30ab6ce69db51c50b83607` |
| `NYSE-TU-32414616` | 2010-11-26 | <https://www.nyse.com/publicdocs/nyse/notifications/trader-update/20101122_ThanksgivingHolidayHours.pdf> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/32414616.pdf`) | T1 | `d663c6133f96a62fa46df7e9748378e2f68906025294cd6ea8b65acad1cc68e9` |
| `NYSE-HOL-2011` | 2011-01-01 .. 2013-12-31 | <https://web.archive.org/web/20110702021005id_/https://www.nyse.com/about/newsevents/1176373643795.html> | captured 2011-07-02, retrieved 2026-09-27 | T1 | `4a54a54923e01ce867992cb8328a50f23b3af75437aa7724b3b84c3d932ea5d6` |
| `NYSE-TU-32413944` | 2011-11-25 | <https://www.nyse.com/publicdocs/nyse/notifications/trader-update/20111117_Thanksgiving_v%203.pdf> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/20111117.pdf`) | T1 | `fd0d80c3d3832000ba607a7a9be874c07fdd412749c7f408e6c986139ef7b8da` |
| `NYSE-TU-11057` | 2012-07-03 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=4489&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-11057.json`) | T1 | `7e2eacf6d65a66e90783171d885326e6b793fca58bda1d29e24c1292f93fd008` |
| `NYSE-SANDY-2012A` | 2012-10-29 | <https://www.nyse.com/press/1351243418010.html> | captured 2012-11-01, retrieved 2026-09-27 | T1 | `01e6ac79aaa6feaf26273ff2e5b31826b01907243de18aed4d4f6cc67d215751` |
| `NYSE-SANDY-2012B` | 2012-10-30 | <https://www.nyse.com/press/1351243421978.html> | captured 2012-11-02, retrieved 2026-09-27 | T1 | `33e019250494c1935c0ac9a0f900fdadd6c09c7f76d7f55163c763e1205073f4` |
| `NYSE-TU-11577` | 2012-11-23 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=5198&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-11577.json`) | T1 | `ccd9b2e152b43f022717f8a21c3222d16f75135dd072ee5c70cebc9dae761398` |
| `NYSE-TU-11697` | 2012-12-24 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=5371&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-11697.json`) | T1 | `c21c974231003ed6b43df48edbbe035245f01dd17adc06e71b0921ed0344066d` |
| `NYSE-TU-12408` | 2013-07-03 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=6373&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-12408.json`) | T1 | `4b1ca9e4e0082e53b9260eaea00a2e8c73cfc9371dab0ac1abbac646752e9360` |
| `NYSE-TU-12857` | 2013-11-29 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=7111&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-12857.json`) | T1 | `34fb8a9bf43315784675364a81c030d04578225e801d6b521e094810308b3327` |
| `NYSE-TU-12936` | 2013-12-24 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=7256&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-12936.json`) | T1 | `08f43e6a56fd28c942b34b94c606ae991224a02ed3229c8419f969ebf2d56456` |
| `NYSE-HOL-2014` | 2014-01-01 .. 2015-12-31 | <https://web.archive.org/web/20141124052340id_/https://www.nyse.com/markets/hours-calendars> | captured 2014-11-24, retrieved 2026-09-27 | T1 | `df0829142b81b746d41c084a8b361c4abf239d878b9933537f57aee8671adfc0` |
| `NYSE-TU-13398` | 2014-07-03 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=7950&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-13398.json`) | T1 | `50082c16a35cf61069681d43b1dec1cda8b1ec9c5576cb5c07a2df5032742822` |
| `NYSE-TU-13478` | 2014-11-28 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=8340&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-13478.json`) | T1 | `0bceb566d355fbc31ccf82359dbbc697c337210163e1f5c96c44a87e7e2dd29c` |
| `NYSE-TU-13495` | 2014-12-24 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=8425&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-13495.json`) | T1 | `ca9e022af9ffb1a4a4fff9b8e71f29ea6b1b69c7b9d5dd9622d58604bee337e8` |
| `NYSE-HOL-2015` | 2015-01-01 .. 2017-12-31 | <https://web.archive.org/web/20151225081701id_/https://www.nyse.com/markets/hours-calendars> | captured 2015-12-25, retrieved 2026-09-27 | T1 | `0ac69e6e3d4e42ff4c2bae49223b294a7e49d1992dcb2477fb0d8cedc260662f` |
| `NYSE-TU-110000014319` | 2015-11-27 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=9165&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-110000014319.json`) | T1 | `894fd289a2d0439e279d311e88585a678afcd5da61cff887a513caa746d60abb` |
| `NYSE-TU-110000015732` | 2015-12-24 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=9245&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-110000015732.json`) | T1 | `8ecde7b6c4e68d6649ce0978bd4cd99521158b256dd64088058fc0cd2abd6a31` |
| `NYSE-HOL-2016` | 2016-01-01 .. 2018-12-31 | <https://web.archive.org/web/20160909175058id_/https://www.nyse.com/markets/hours-calendars> | captured 2016-09-09, retrieved 2026-09-27 | T1 | `3d75bd0fd16fb9e54ffc5de2c029d18857fd7df07b75f42801f05aa678f0f0b1` |
| `NYSE-TU-110000111900` | 2018-11-23 and prior short-day rule | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=11722&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-110000111900.json`) | T1 | `30c6fb6383ef4e43260ebaca325e931b67ede434bb2887a954cf989fde4141d8` |
| `NYSE-HOL-2017` | 2017-01-01 .. 2019-12-31 | <https://web.archive.org/web/20170902160103id_/https://www.nyse.com/markets/hours-calendars> | captured 2017-09-02, retrieved 2026-09-27 | T1 | `a2b7b8eb6c57408d0cb780c3f48b6b7997c3253726ca349c3b0fb91da90b5f44` |
| `NYSE-TU-110000078374` | 2017-11-24 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=10916&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-110000078374.json`) | T1 | `6941eb907fe3bca8562deaabe51c2e376fad93bfe7e564fed9551c8e66c0063c` |
| `NYSE-HOL-2018` | 2018-01-01 .. 2020-12-31 | <https://web.archive.org/web/20180901004308id_/https://www.nyse.com/markets/hours-calendars> | captured 2018-09-01, retrieved 2026-09-27 | T1 | `dfd6ef772a5e3e816b4e394249b347c2e2c1c833a4d2fbcf5471399c7739a8ed` |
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
| `NYSE-TU-110000057004` | 2016-11-25 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=9999&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-110000057004.json`) | T1 | `8d4381170022d8311db17edaf76822941ed807b8d219f3ca8450ed76c2e86bee` |
| `NYSE-TU-110000069400` | 2017-07-03 | <https://www.nyse.com/api/notifications/public/system/1/summaries/filter?pageSize=1&pageNumber=10499&sortKey=publishedDate&sortOrder=asc> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/arca/tu-110000069400.json`) | T1 | `47d60f085d9478b425a070553af348addfd9fe876b8cc3740cda0fe525cf3232` |

## Sources

The overnight review is dated separately above. Per-source retrieval dates were not recorded before the 2026-09-12
migration; where a later targeted review, capture or document date is recorded
beside a source below, that date governs for that source, and dates are added
as each source is re-verified.

- <https://www.nyse.com/trade/hours-calendars?os=.> — NYSE Arca hours and calendars, the earlier 02:30–20:00 accepted-order envelope.
- <https://www.sec.gov/files/rules/sro/nysearca/2008/34-57505.pdf> — the SEC's pre-2010 Arca evidence for Rule 7.35(a)(1)'s 30-minute acceptance edge.
- <https://www.federalregister.gov/documents/2015/05/19/2015-12028/self-regulatory-organizations-nyse-arca-inc-notice-of-filing-of-proposed-rule-change-adopting-new> — the Pillar I filing, which carried that text into Rule 7.34-E(a)(1) "without any substantive differences" (80 FR 28721).
- <https://www.federalregister.gov/documents/2021/08/18/2021-17673/self-regulatory-organizations-nysearca-inc-notice-of-filing-and-immediate-effectiveness-of-proposed> — SR-NYSEArca-2021-71 (86 FR 46296), the 30-to-90-minute amendment that deferred production to a Trader Update.
- <https://www.nyse.com/publicdocs/nyse/markets/nyse-arca/rule-filings/filings/2021/SR-NYSEArca-2021-71.pdf> — the filing as published by the exchange.
- <https://www.nyse.com/trader-update/history#110000372318> — the Trader Update of 2021-08-11: "Beginning on Monday, September 13, 2021, NYSE Arca will change the time for order entry to 2:30 a.m. ET."
- <https://www.nyse.com/publicdocs/nyse/data/ArcaBook_Client_Specification.pdf> — the ArcaBook client specification.

## Gaps and residual risks

- **None open.** The acceptance edge is rulebook text on both sides of the
  January-2010 floor, so 03:30 is carried back to the floor with no cutover
  asserted, and the 2021 move is dated by the exchange's own Trader Update.
  Archived captures of the hours page corroborate it, showing 3:30 on
  2021-09-12 and 2:30 on 2021-09-27.
- **System coverage (2026-09-02).** No discrepancy. NYSE Arca Options is
  `nyse_arca_options`.

> Shared module. The narrative for
> [`nyse.rs`](../../src/calendar/schedules/equities/us/nyse.rs)
> lives in [`nyse`](nyse.md#module-narrative-moved-from-srccalendarschedulesequitiesusnysers-on-2026-09-12-utc).
> Sibling identities: [`nyse_american`](nyse_american.md), [`nyse_national`](nyse_national.md), [`nyse_texas`](nyse_texas.md).
