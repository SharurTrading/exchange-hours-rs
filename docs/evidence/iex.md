<!-- SPDX-License-Identifier: MIT-0 -->

# `iex` — evidence

- **Kind:** `Exchange`
- **Owner module:** [`ats.rs`](../../src/calendar/schedules/equities/us/ats.rs)
- **Source sets:** [`US-IEX`](../schedules/sources.md#us-iex)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-09-12 UTC)

The exchange opened with its first production symbols on 2016-08-19.
The phase-in ended and the predecessor ATS ceased on 2016-09-02.
This equity scope includes the matching system and both executable wings
of its 08:00–17:00 ET System Hours. The ATS and IEX Options are separate
systems outside this scope.

## Revision rows

- 2016-08-19 — T1 — IEX Trading Alert 2016-042 — the exchange launches with its first production symbols on 08:00–17:00 ET System Hours.

## Sources

The equity hours and holidays were reviewed again on 2026-12-27 UTC.
Per-source retrieval dates were not recorded before the 2026-09-12
migration; where a later targeted review, capture or document date is recorded
beside a source below, that date governs for that source, and dates are added
as each source is re-verified.

- <https://www.iex.io/resources/trading/trading-hours-holidays> — IEX trading hours and holidays, the current 08:00–17:00 System Hours.
- <https://www.iex.io/resources/regulation> — the current IEX regulation and rule-book hub.
- <https://www.sec.gov/files/rules/sro/iex/2016/34-78447.pdf> — the SEC's initial exchange-hours correction, which defines System Hours around the 09:30–16:00 regular session.
- <https://iextrading.com/trading/alerts/2016/042/> — Trading Alert 2016-042, the 2016-08-19 first production-symbol launch and the symbol-by-symbol phase-in.
- <https://iextrading.com/trading/alerts/2016/049/> — Trading Alert 2016-049, the 2016-09-02 all-symbol transition and predecessor-ATS cessation.
- <https://www.federalregister.gov/documents/2026/08/25/2026-17281/> — an IEX Options filing captioned "Self-Regulatory Organizations; Investors Exchange LLC". **Federal Register document of 2026-08-25**, published after this row's 2026-08-22 review date, so that document date governs for this source rather than the row review.
- <https://www.federalregister.gov/documents/2026/08/12/2026-16383/> — a fee filing describing changes "in Preparation for the Launch of IEX Options Later This Year". **Federal Register document of 2026-08-12**, which governs for this source.
- <https://www.federalregister.gov/documents/2026/09/01/2026-17806/> — the options listing plan amendment adding Investors Exchange LLC as a plan sponsor. **Federal Register document of 2026-09-01**, published after this row's 2026-08-22 review date, so that document date governs for this source rather than the row review.
- <https://www.iex.io/options> — the operator's IEX Options page, separate from equity trading.

## Holidays

**Coverage:** 2016-08-19..2028-12-31 (inclusive equity trade dates, ET).
The exchange starts at the first live symbol. The 2026-12-27 UTC review
found 118 full closures and 26 abbreviated sessions.

The [Trading Alerts archive](https://iextrading.com/trading-alerts-archive/)
provides individual notices through early 2018. Later alerts through 2025
come from [IEX’s public list](https://iextrading.com/alerts/approved).
The exchange’s words in each approved alert are T1. For the numbered
links below, match the URL fragment to the list’s `Id` and read `Content`.
The files in `reviews/2026-12-27-sweep/iex/` preserve the HTML pages and
each selected alert’s exact UTF-8 body, excluding unrelated records and
administrative fields. The trading alert number identifies the notice
even when its publication year precedes the affected New Year.

- The Thanksgiving 2016 alert and each later shortened-session alert
  give the same executable pre-market, regular and post-market phases.
  The regular session ends at 13:00, with trading continuing until 14:00.
- The national mourning closures are explicit in 2018-040 and 2024-040.
  Alert 2020-023 says Labor Day in the title and Memorial Day in the body.
  The operator gives September 7 and a September 8 resumption. May 25
  is separately closed in 2020-014. The two dated instructions agree.
- The 2021-045 alert explicitly keeps 2021-12-31 on its regular schedule.
  `IEX-HOURS-2026-28` likewise specifies no observed holiday for Saturday
  2028-01-01. The preceding Friday is ordinary. The holiday table’s double
  asterisk selects “Equities Abbreviated Trading Hours” on five dates,
  including 2028-07-03. The regular session runs 09:30–13:00 and the
  post-market runs 13:00–14:00. Options hours, system startup and
  disconnection times do not govern equity matching.

Review the trading alerts and holiday calendar monthly. Confirm each future
date by the preceding trading day, starting by 2026-12-31 for 2027-01-01.
The 2028 year-end is the last published equity calendar.

### 2016

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2016-09-05 | closed | Closed | `IEX-TA-2016-046` | T1 | Labor Day. |
| 2016-11-24 | closed | Closed | `IEX-TA-2016-061` | T1 | Thanksgiving. |
| 2016-11-25 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2016-061` | T1 | After Thanksgiving. |
| 2016-12-26 | closed | Closed | `IEX-TA-2016-063` | T1 | Christmas. |

### 2017

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2017-01-02 | closed | Closed | `IEX-TA-2016-063` | T1 | New Year’s Day. |
| 2017-01-16 | closed | Closed | `IEX-TA-2017-001` | T1 | Martin Luther King Jr. Day. |
| 2017-02-20 | closed | Closed | `IEX-TA-2017-003` | T1 | Presidents Day. |
| 2017-04-14 | closed | Closed | `IEX-TA-2017-008` | T1 | Good Friday. |
| 2017-05-29 | closed | Closed | `IEX-TA-2017-013` | T1 | Memorial Day. |
| 2017-07-03 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2017-017` | T1 | Before Independence Day. |
| 2017-07-04 | closed | Closed | `IEX-TA-2017-017` | T1 | Independence Day. |
| 2017-09-04 | closed | Closed | `IEX-TA-2017-029` | T1 | Labor Day. |
| 2017-11-23 | closed | Closed | `IEX-TA-2017-049` | T1 | Thanksgiving. |
| 2017-11-24 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2017-049` | T1 | After Thanksgiving. |
| 2017-12-25 | closed | Closed | `IEX-TA-2017-054` | T1 | Christmas. |

### 2018

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2018-01-01 | closed | Closed | `IEX-TA-2017-054` | T1 | New Year’s Day. |
| 2018-01-15 | closed | Closed | `IEX-TA-2018-001` | T1 | Martin Luther King Jr. Day. |
| 2018-02-19 | closed | Closed | `IEX-TA-2018-006` | T1 | Presidents Day. |
| 2018-03-30 | closed | Closed | `IEX-TA-2018-011` | T1 | Good Friday. |
| 2018-05-28 | closed | Closed | `IEX-TA-2018-018` | T1 | Memorial Day. |
| 2018-07-03 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2018-022` | T1 | Before Independence Day. |
| 2018-07-04 | closed | Closed | `IEX-TA-2018-022` | T1 | Independence Day. |
| 2018-09-03 | closed | Closed | `IEX-TA-2018-027` | T1 | Labor Day. |
| 2018-11-22 | closed | Closed | `IEX-TA-2018-039` | T1 | Thanksgiving. |
| 2018-11-23 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2018-039` | T1 | After Thanksgiving. |
| 2018-12-05 | closed | Closed | `IEX-TA-2018-040` | T1 | National Day of Mourning. |
| 2018-12-24 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2018-041` | T1 | Christmas Eve. |
| 2018-12-25 | closed | Closed | `IEX-TA-2018-041` | T1 | Christmas. |

### 2019

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2019-01-01 | closed | Closed | `IEX-TA-2018-041` | T1 | New Year’s Day. |
| 2019-01-21 | closed | Closed | `IEX-TA-2019-001` | T1 | Martin Luther King Jr. Day. |
| 2019-02-18 | closed | Closed | `IEX-TA-2019-003` | T1 | Presidents Day. |
| 2019-04-19 | closed | Closed | `IEX-TA-2019-009` | T1 | Good Friday. |
| 2019-05-27 | closed | Closed | `IEX-TA-2019-016` | T1 | Memorial Day. |
| 2019-07-03 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2019-019` | T1 | Before Independence Day. |
| 2019-07-04 | closed | Closed | `IEX-TA-2019-019` | T1 | Independence Day. |
| 2019-09-02 | closed | Closed | `IEX-TA-2019-023` | T1 | Labor Day. |
| 2019-11-28 | closed | Closed | `IEX-TA-2019-034` | T1 | Thanksgiving. |
| 2019-11-29 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2019-034` | T1 | After Thanksgiving. |
| 2019-12-24 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2019-036` | T1 | Christmas Eve. |
| 2019-12-25 | closed | Closed | `IEX-TA-2019-036` | T1 | Christmas. |

### 2020

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2020-01-01 | closed | Closed | `IEX-TA-2019-036` | T1 | New Year’s Day. |
| 2020-01-20 | closed | Closed | `IEX-TA-2020-001` | T1 | Martin Luther King Jr. Day. |
| 2020-02-17 | closed | Closed | `IEX-TA-2020-003` | T1 | Presidents Day. |
| 2020-04-10 | closed | Closed | `IEX-TA-2020-011` | T1 | Good Friday. |
| 2020-05-25 | closed | Closed | `IEX-TA-2020-014` | T1 | Memorial Day. |
| 2020-07-03 | closed | Closed | `IEX-TA-2020-016` | T1 | Independence Day. |
| 2020-09-07 | closed | Closed | `IEX-TA-2020-023` | T1 | Labor Day. |
| 2020-11-26 | closed | Closed | `IEX-TA-2020-031` | T1 | Thanksgiving. |
| 2020-11-27 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2020-031` | T1 | After Thanksgiving. |
| 2020-12-24 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2020-033` | T1 | Christmas Eve. |
| 2020-12-25 | closed | Closed | `IEX-TA-2020-033` | T1 | Christmas. |

### 2021

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2021-01-01 | closed | Closed | `IEX-TA-2020-033` | T1 | New Year’s Day. |
| 2021-01-18 | closed | Closed | `IEX-TA-2021-001` | T1 | Martin Luther King Jr. Day. |
| 2021-02-15 | closed | Closed | `IEX-TA-2021-008` | T1 | Presidents Day. |
| 2021-04-02 | closed | Closed | `IEX-TA-2021-015` | T1 | Good Friday. |
| 2021-05-31 | closed | Closed | `IEX-TA-2021-020` | T1 | Memorial Day. |
| 2021-07-05 | closed | Closed | `IEX-TA-2021-023` | T1 | Independence Day. |
| 2021-09-06 | closed | Closed | `IEX-TA-2021-028` | T1 | Labor Day. |
| 2021-11-25 | closed | Closed | `IEX-TA-2021-041` | T1 | Thanksgiving. |
| 2021-11-26 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2021-041` | T1 | After Thanksgiving. |
| 2021-12-24 | closed | Closed | `IEX-TA-2021-045` | T1 | Christmas. |

### 2022

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2022-01-17 | closed | Closed | `IEX-TA-2022-001` | T1 | Martin Luther King Jr. Day. |
| 2022-02-21 | closed | Closed | `IEX-TA-2022-002` | T1 | Presidents Day. |
| 2022-04-15 | closed | Closed | `IEX-TA-2022-005` | T1 | Good Friday. |
| 2022-05-30 | closed | Closed | `IEX-TA-2022-009` | T1 | Memorial Day. |
| 2022-06-20 | closed | Closed | `IEX-TA-2022-011` | T1 | Juneteenth. |
| 2022-07-04 | closed | Closed | `IEX-TA-2022-012` | T1 | Independence Day. |
| 2022-09-05 | closed | Closed | `IEX-TA-2022-018` | T1 | Labor Day. |
| 2022-11-24 | closed | Closed | `IEX-TA-2022-024` | T1 | Thanksgiving. |
| 2022-11-25 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2022-024` | T1 | After Thanksgiving. |
| 2022-12-26 | closed | Closed | `IEX-TA-2022-027` | T1 | Christmas. |

### 2023

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2023-01-02 | closed | Closed | `IEX-TA-2022-027` | T1 | New Year’s Day. |
| 2023-01-16 | closed | Closed | `IEX-TA-2023-001` | T1 | Martin Luther King Jr. Day. |
| 2023-02-20 | closed | Closed | `IEX-TA-2023-002` | T1 | Presidents Day. |
| 2023-04-07 | closed | Closed | `IEX-TA-2023-006` | T1 | Good Friday. |
| 2023-05-29 | closed | Closed | `IEX-TA-2023-011` | T1 | Memorial Day. |
| 2023-06-19 | closed | Closed | `IEX-TA-2023-012` | T1 | Juneteenth. |
| 2023-07-03 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2023-015` | T1 | Before Independence Day. |
| 2023-07-04 | closed | Closed | `IEX-TA-2023-015` | T1 | Independence Day. |
| 2023-09-04 | closed | Closed | `IEX-TA-2023-018` | T1 | Labor Day. |
| 2023-11-23 | closed | Closed | `IEX-TA-2023-024` | T1 | Thanksgiving. |
| 2023-11-24 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2023-024` | T1 | After Thanksgiving. |
| 2023-12-25 | closed | Closed | `IEX-TA-2023-028` | T1 | Christmas. |

### 2024

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2024-01-01 | closed | Closed | `IEX-TA-2023-028` | T1 | New Year’s Day. |
| 2024-01-15 | closed | Closed | `IEX-TA-2024-001` | T1 | Martin Luther King Jr. Day. |
| 2024-02-19 | closed | Closed | `IEX-TA-2024-004` | T1 | Presidents Day. |
| 2024-03-29 | closed | Closed | `IEX-TA-2024-006` | T1 | Good Friday. |
| 2024-05-27 | closed | Closed | `IEX-TA-2024-014` | T1 | Memorial Day. |
| 2024-06-19 | closed | Closed | `IEX-TA-2024-016` | T1 | Juneteenth. |
| 2024-07-03 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2024-017` | T1 | Before Independence Day. |
| 2024-07-04 | closed | Closed | `IEX-TA-2024-017` | T1 | Independence Day. |
| 2024-09-02 | closed | Closed | `IEX-TA-2024-022` | T1 | Labor Day. |
| 2024-11-28 | closed | Closed | `IEX-TA-2024-035` | T1 | Thanksgiving. |
| 2024-11-29 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2024-035` | T1 | After Thanksgiving. |
| 2024-12-24 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2024-039` | T1 | Christmas Eve. |
| 2024-12-25 | closed | Closed | `IEX-TA-2024-039` | T1 | Christmas. |

### 2025

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2025-01-01 | closed | Closed | `IEX-TA-2024-039` | T1 | New Year’s Day. |
| 2025-01-09 | closed | Closed | `IEX-TA-2024-040` | T1 | National Day of Mourning. |
| 2025-01-20 | closed | Closed | `IEX-TA-2025-001` | T1 | Martin Luther King Jr. Day. |
| 2025-02-17 | closed | Closed | `IEX-TA-2025-003` | T1 | Presidents Day. |
| 2025-04-18 | closed | Closed | `IEX-TA-2025-006` | T1 | Good Friday. |
| 2025-05-26 | closed | Closed | `IEX-TA-2025-010` | T1 | Memorial Day. |
| 2025-06-19 | closed | Closed | `IEX-TA-2025-013` | T1 | Juneteenth. |
| 2025-07-03 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2025-014` | T1 | Before Independence Day. |
| 2025-07-04 | closed | Closed | `IEX-TA-2025-014` | T1 | Independence Day. |
| 2025-09-01 | closed | Closed | `IEX-TA-2025-021` | T1 | Labor Day. |
| 2025-11-27 | closed | Closed | `IEX-TA-2025-033` | T1 | Thanksgiving. |
| 2025-11-28 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2025-033` | T1 | After Thanksgiving. |
| 2025-12-24 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-TA-2025-037` | T1 | Christmas Eve. |
| 2025-12-25 | closed | Closed | `IEX-TA-2025-037` | T1 | Christmas. |

### 2026

| Trade date | Kind | Operator statement or boundaries (ET) | Document | Tier | Reading |
|---|---|---|---|---|---|
| 2026-01-01 | closed | New Year’s Day | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2026-01-19 | closed | Martin Luther King Jr. Day | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2026-02-16 | closed | Presidents Day | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2026-04-03 | closed | Good Friday | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2026-05-25 | closed | Memorial Day | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2026-06-19 | closed | Juneteenth | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2026-07-03 | closed | Independence Day observed | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2026-09-07 | closed | Labor Day | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2026-11-26 | closed | Thanksgiving | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2026-11-27 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-HOURS-2026-28` | T1 | Day after Thanksgiving. |
| 2026-12-24 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-HOURS-2026-28` | T1 | Christmas Eve. |
| 2026-12-25 | closed | Christmas | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |

### 2027

| Trade date | Kind | Operator statement or boundaries (ET) | Document | Tier | Reading |
|---|---|---|---|---|---|
| 2027-01-01 | closed | New Year’s Day | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2027-01-18 | closed | Martin Luther King Jr. Day | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2027-02-15 | closed | Presidents Day | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2027-03-26 | closed | Good Friday | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2027-05-31 | closed | Memorial Day | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2027-06-18 | closed | Juneteenth observed | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2027-07-05 | closed | Independence Day observed | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2027-09-06 | closed | Labor Day | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2027-11-25 | closed | Thanksgiving | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2027-11-26 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-HOURS-2026-28` | T1 | Day after Thanksgiving. |
| 2027-12-24 | closed | Christmas observed | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |

### 2028

| Trade date | Kind | Operator statement or boundaries (ET) | Document | Tier | Reading |
|---|---|---|---|---|---|
| 2028-01-17 | closed | Martin Luther King Jr. Day | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2028-02-21 | closed | Presidents Day | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2028-04-14 | closed | Good Friday | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2028-05-29 | closed | Memorial Day | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2028-06-19 | closed | Juneteenth | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2028-07-03 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-HOURS-2026-28` | T1 | Day before Independence Day. |
| 2028-07-04 | closed | Independence Day | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2028-09-04 | closed | Labor Day | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2028-11-23 | closed | Thanksgiving | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |
| 2028-11-24 | replacement blocks | 08:00, 09:30, 13:00, 14:00 | `IEX-HOURS-2026-28` | T1 | Day after Thanksgiving. |
| 2028-12-25 | closed | Christmas | `IEX-HOURS-2026-28` | T1 | All equity phases closed. |

### Documents

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `IEX-HOURS-2026-28` | 2026-01-01 .. 2028-12-31 | <https://www.iex.io/resources/trading/trading-hours-holidays> | retrieved 2026-12-27 10:01 UTC | T1 | `4ae2f52ef58d8362b98fe7e094202842c7fcb3889cf3c4697bb9bb03d9b2e375` |
| `IEX-34-107103` | Options scope only | <https://www.govinfo.gov/content/pkg/FR-2026-12-14/pdf/2026-25304.pdf> | retrieved 2026-12-27 10:00 UTC | T1 | `d11d27a49c0783992a353c8671a8427d04ef4eda084610d79a70b4417d2e7f43` |
| `IEX-TA-2016-046` | 2016-09-05 | <https://iextrading.com/trading/alerts/2016/046/> | retrieved 2026-12-27 10:09 UTC | T1 | `19b0cf94a89de36e6a97de5b11d47c6d1fa628711c7334cb09a75f8edb04468a` |
| `IEX-TA-2016-061` | 2016-11-24 .. 2016-11-25 | <https://iextrading.com/trading/alerts/2016/061/> | retrieved 2026-12-27 10:09 UTC | T1 | `04af12075ac0deaac66708583b77e6be2d20cbb10d98cec80ea942b414c1e13f` |
| `IEX-TA-2016-063` | 2016-12-26 .. 2017-01-02 | <https://iextrading.com/trading/alerts/2016/063/> | retrieved 2026-12-27 10:09 UTC | T1 | `06e56ac21ebf55aaff07324bf74700ba4d6f4ce2bb1259a3dbcb6e9336150a5c` |
| `IEX-TA-2017-001` | 2017-01-16 | <https://iextrading.com/trading/alerts/2017/001/> | retrieved 2026-12-27 10:09 UTC | T1 | `61dbc1986028fc18ddcbb2e49baa15195f15f8a763db39f7fc471550ff07d323` |
| `IEX-TA-2017-003` | 2017-02-20 | <https://iextrading.com/trading/alerts/2017/003/> | retrieved 2026-12-27 10:09 UTC | T1 | `f353a30b87dd056239e5013c67e3913f6bfe92e0e89f785270f49e5cb190dbca` |
| `IEX-TA-2017-008` | 2017-04-14 | <https://iextrading.com/trading/alerts/2017/008/> | retrieved 2026-12-27 10:09 UTC | T1 | `651553f419df537a8964f3927f3ba9b3c6d7ab7b339cf3cc04f07abb7688f8e9` |
| `IEX-TA-2017-013` | 2017-05-29 | <https://iextrading.com/trading/alerts/2017/013/> | retrieved 2026-12-27 10:09 UTC | T1 | `9c6b95af66b3a3f951e4ef540cbe77455b51ddd144ffd224218c0ba87af78803` |
| `IEX-TA-2017-017` | 2017-07-03 .. 2017-07-04 | <https://iextrading.com/trading/alerts/2017/017/> | retrieved 2026-12-27 10:09 UTC | T1 | `5bccf55080d7f3bf3590beaa8b8caffeaa44bdc3783ca77440a5934db4720566` |
| `IEX-TA-2017-029` | 2017-09-04 | <https://iextrading.com/trading/alerts/2017/029/> | retrieved 2026-12-27 10:09 UTC | T1 | `b6a8781a384c9d105c3b2f586ce2001f180993beb14f0167c5eec108b987c7d0` |
| `IEX-TA-2017-049` | 2017-11-23 .. 2017-11-24 | <https://iextrading.com/trading/alerts/2017/049/> | retrieved 2026-12-27 10:09 UTC | T1 | `ffde89cde91ef97dc325df7d06e7bc4f83f915448f9988eb76ec2f0909c3f844` |
| `IEX-TA-2017-054` | 2017-12-25 .. 2018-01-01 | <https://iextrading.com/trading/alerts/2017/054/> | retrieved 2026-12-27 10:09 UTC | T1 | `bacfcbce9119eaf770253ea8f63a7f054a3cfb4b083a340de4e22686e172f08c` |
| `IEX-TA-2018-001` | 2018-01-15 | <https://iextrading.com/trading/alerts/2018/001/> | retrieved 2026-12-27 10:09 UTC | T1 | `9451e7f1c59dc4f69c65059eafada639f5ce236c562fd5996ab816ce3f171e41` |
| `IEX-TA-2018-006` | 2018-02-19 | <https://iextrading.com/trading/alerts/2018/006/> | retrieved 2026-12-27 10:09 UTC | T1 | `6d2ba5f1e1fe5aa68f6d6f230db6c23899f879bd30c9f6227d7fe83e3118a3fe` |
| `IEX-TA-2018-011` | 2018-03-30 | <https://iextrading.com/trading/alerts/2018/011/> | retrieved 2026-12-27 10:09 UTC | T1 | `1322d5285d05f20211e03380e6a122d0534cfe077b344b9fd41984389d79d632` |
| `IEX-TA-2018-018` | 2018-05-28 | <https://iextrading.com/alerts/#/4> | retrieved 2026-12-27 10:07 UTC | T1 | `65d621fa80d30e13b771057ae614d73567583602c58b1e9e8b7eeb694f9e50d5` |
| `IEX-TA-2018-022` | 2018-07-03 .. 2018-07-04 | <https://iextrading.com/alerts/#/7> | retrieved 2026-12-27 10:07 UTC | T1 | `9c6ec5ad6a0c97f48aa124793bdcd7611ae4025fb8c1c29c7fdc9081cef29974` |
| `IEX-TA-2018-027` | 2018-09-03 | <https://iextrading.com/alerts/#/14> | retrieved 2026-12-27 10:07 UTC | T1 | `4b5de3ea0f2a0e45b1f854aab229358c22eaf5158be2e8c415e894d0b427fcb3` |
| `IEX-TA-2018-039` | 2018-11-22 .. 2018-11-23 | <https://iextrading.com/alerts/#/46> | retrieved 2026-12-27 10:07 UTC | T1 | `e35b5cbffe17402becb3a91ae8ba9631144360e05310ec94eec457bd211feec8` |
| `IEX-TA-2018-040` | 2018-12-05 | <https://iextrading.com/alerts/#/48> | retrieved 2026-12-27 10:07 UTC | T1 | `479d724dd3c6768be5cdb367893833479364d562417737853644805699691cfd` |
| `IEX-TA-2018-041` | 2018-12-24 .. 2019-01-01 | <https://iextrading.com/alerts/#/49> | retrieved 2026-12-27 10:07 UTC | T1 | `6a6b09aa91a6077d53a01854288660e495db28461cf599d069d709a03adba836` |
| `IEX-TA-2019-001` | 2019-01-21 | <https://iextrading.com/alerts/#/50> | retrieved 2026-12-27 10:07 UTC | T1 | `bf192787b811f4d7b66e656fa6a7bef093f4cc7c2ac0a5f4a0fceb98f6eb9af5` |
| `IEX-TA-2019-003` | 2019-02-18 | <https://iextrading.com/alerts/#/54> | retrieved 2026-12-27 10:07 UTC | T1 | `1a85c753f9cffdec35ab585626fa368c69675f552a523a4fa44fa0b328297446` |
| `IEX-TA-2019-009` | 2019-04-19 | <https://iextrading.com/alerts/#/61> | retrieved 2026-12-27 10:07 UTC | T1 | `2b40063211abe66638495c5fff3b347ab3af888e200fa687f255e192fd24e1dd` |
| `IEX-TA-2019-016` | 2019-05-27 | <https://iextrading.com/alerts/#/69> | retrieved 2026-12-27 10:07 UTC | T1 | `f69554f5f1940dd3232ed0356f35b754f892fcfc69f45abcceefe46d0a0a42bd` |
| `IEX-TA-2019-019` | 2019-07-03 .. 2019-07-04 | <https://iextrading.com/alerts/#/74> | retrieved 2026-12-27 10:07 UTC | T1 | `4fdd8625553e14de3348bd39cbffa3232356a17e8818a8a18fece46d2b5f42aa` |
| `IEX-TA-2019-023` | 2019-09-02 | <https://iextrading.com/alerts/#/78> | retrieved 2026-12-27 10:07 UTC | T1 | `1a3b6f690c9ea3ac1d293ee00ccc9f08df8c38964ee3dd6e8f6b4724b145bee2` |
| `IEX-TA-2019-034` | 2019-11-28 .. 2019-11-29 | <https://iextrading.com/alerts/#/90> | retrieved 2026-12-27 10:07 UTC | T1 | `3257ced172e1d29491934015b44043347bda2cba0508acf4a3d81f5b3fd57f1b` |
| `IEX-TA-2019-036` | 2019-12-24 .. 2020-01-01 | <https://iextrading.com/alerts/#/92> | retrieved 2026-12-27 10:07 UTC | T1 | `9ba87dd0e09715bde78debaf5a3f5f05459b261a7cb430b33dab15d838fcce5c` |
| `IEX-TA-2020-001` | 2020-01-20 | <https://iextrading.com/alerts/#/94> | retrieved 2026-12-27 10:07 UTC | T1 | `4736f91658629bb82ba160d190a4802d2a9ad0c337ec606ea65985f09fffe4c2` |
| `IEX-TA-2020-003` | 2020-02-17 | <https://iextrading.com/alerts/#/96> | retrieved 2026-12-27 10:07 UTC | T1 | `cefbf5365d253ff4e1974d491d2ce7324c9628737278117cc148da926d46d03b` |
| `IEX-TA-2020-011` | 2020-04-10 | <https://iextrading.com/alerts/#/107> | retrieved 2026-12-27 10:07 UTC | T1 | `ac1dd18ad5bbb4444cc181930cc67347d01f6bbe2aec8aa2b9f2e1345df8b622` |
| `IEX-TA-2020-014` | 2020-05-25 | <https://iextrading.com/alerts/#/110> | retrieved 2026-12-27 10:07 UTC | T1 | `35d2ba9b27013a35f49d31ea85db763dcc21c06952049abf22625dbfc4af4e80` |
| `IEX-TA-2020-016` | 2020-07-03 | <https://iextrading.com/alerts/#/113> | retrieved 2026-12-27 10:07 UTC | T1 | `e1096c790245412532a632a9f36bc227a1be6350ec43437d4cf371dab3ff2c8a` |
| `IEX-TA-2020-023` | 2020-09-07 | <https://iextrading.com/alerts/#/120> | retrieved 2026-12-27 10:07 UTC | T1 | `b9e9b4b5f16124daac132f9ae08c1aa9c0983efc288713f0a2b34f07de420813` |
| `IEX-TA-2020-031` | 2020-11-26 .. 2020-11-27 | <https://iextrading.com/alerts/#/128> | retrieved 2026-12-27 10:07 UTC | T1 | `9e503c057ac9ff7129f620f21cbb386dced1cd9b1c5eb61f3f084df9f5c10b94` |
| `IEX-TA-2020-033` | 2020-12-24 .. 2021-01-01 | <https://iextrading.com/alerts/#/130> | retrieved 2026-12-27 10:07 UTC | T1 | `c71299026aeb4b80c00dfcd65ba07c467abe1e717f445d9bf31b7094a22bbd58` |
| `IEX-TA-2021-001` | 2021-01-18 | <https://iextrading.com/alerts/#/133> | retrieved 2026-12-27 10:07 UTC | T1 | `fc94fa323c1b4f67b33be4497b33255ea90e5650f72c9aad5f7e80751d630084` |
| `IEX-TA-2021-008` | 2021-02-15 | <https://iextrading.com/alerts/#/140> | retrieved 2026-12-27 10:07 UTC | T1 | `9f879151c726b122613b5b95314a8e58516f2f366ff40bb0697db4633b7eeb4b` |
| `IEX-TA-2021-015` | 2021-04-02 | <https://iextrading.com/alerts/#/147> | retrieved 2026-12-27 10:07 UTC | T1 | `23a725ee23e6e2cf96045cefb87ee872198cfb5df8696829437932bd5a621ebc` |
| `IEX-TA-2021-020` | 2021-05-31 | <https://iextrading.com/alerts/#/152> | retrieved 2026-12-27 10:07 UTC | T1 | `f6a3c954e5eb87ef4b47ddb4e73ce7d98975b465b82466b6eb9a581c11e75566` |
| `IEX-TA-2021-023` | 2021-07-05 | <https://iextrading.com/alerts/#/156> | retrieved 2026-12-27 10:07 UTC | T1 | `cce81148d49307a460921461025e91fd839e239cba1e132a53a53ffa111e99a3` |
| `IEX-TA-2021-028` | 2021-09-06 | <https://iextrading.com/alerts/#/160> | retrieved 2026-12-27 10:07 UTC | T1 | `40db300b15473ce370dc25fc7a4c5325445744693f06aa98d7ee9c674ded7798` |
| `IEX-TA-2021-041` | 2021-11-25 .. 2021-11-26 | <https://iextrading.com/alerts/#/173> | retrieved 2026-12-27 10:07 UTC | T1 | `bdf4542607c79a99ab4775b662ce1ae245e7fe9de72d3b42f17abd0fa0aaf0f0` |
| `IEX-TA-2021-045` | 2021-12-24 | <https://iextrading.com/alerts/#/177> | retrieved 2026-12-27 10:07 UTC | T1 | `debb34a1f033b3ac23fd324ff5c97b7ca4fe5a3f3f996266aff9a98e134f0d6d` |
| `IEX-TA-2022-001` | 2022-01-17 | <https://iextrading.com/alerts/#/179> | retrieved 2026-12-27 10:07 UTC | T1 | `2ecf440dbfadb52a54dfe66329c8f837f798e2f2fa4bac6fdb05b71e188b83f4` |
| `IEX-TA-2022-002` | 2022-02-21 | <https://iextrading.com/alerts/#/180> | retrieved 2026-12-27 10:07 UTC | T1 | `1c9e857280b5bc513e58a9d2d9229cc7ec2cf52673976a5b8b542336e899555f` |
| `IEX-TA-2022-005` | 2022-04-15 | <https://iextrading.com/alerts/#/183> | retrieved 2026-12-27 10:07 UTC | T1 | `d4b4419cf2ac3244061c3664927b95ccbbf277d9326746ed5e4ee9437898bad2` |
| `IEX-TA-2022-009` | 2022-05-30 | <https://iextrading.com/alerts/#/187> | retrieved 2026-12-27 10:07 UTC | T1 | `ff5952009ab82542bc64c9055519580a29611d20923dc4cbfb4aba46c1811944` |
| `IEX-TA-2022-011` | 2022-06-20 | <https://iextrading.com/alerts/#/189> | retrieved 2026-12-27 10:07 UTC | T1 | `01b539f55c23f3059d9b217d1e9b59e0a404bb410494e701240b28fd27147b8c` |
| `IEX-TA-2022-012` | 2022-07-04 | <https://iextrading.com/alerts/#/190> | retrieved 2026-12-27 10:07 UTC | T1 | `c82446d41e7f5838028834e1c497aed468db5af77a649a60409403782a576f94` |
| `IEX-TA-2022-018` | 2022-09-05 | <https://iextrading.com/alerts/#/197> | retrieved 2026-12-27 10:07 UTC | T1 | `3074573da7faabfb0d64d774d34d8f2196d0f23fad6973cf3f4bb2b143b87569` |
| `IEX-TA-2022-024` | 2022-11-24 .. 2022-11-25 | <https://iextrading.com/alerts/#/202> | retrieved 2026-12-27 10:07 UTC | T1 | `7b877ce7049a6726057ebe78c9483c6a225f08db7a5a26c825947b9fb0291294` |
| `IEX-TA-2022-027` | 2022-12-26 .. 2023-01-02 | <https://iextrading.com/alerts/#/206> | retrieved 2026-12-27 10:07 UTC | T1 | `dd71450f0d91ab1a44b243404f8a2747850123d1838edd66c87dd72bbd1ed93c` |
| `IEX-TA-2023-001` | 2023-01-16 | <https://iextrading.com/alerts/#/207> | retrieved 2026-12-27 10:07 UTC | T1 | `4fc858ab161baa75ab03d31a19b2836810c84d5fa7582dbd2e3c73c7b1c85597` |
| `IEX-TA-2023-002` | 2023-02-20 | <https://iextrading.com/alerts/#/209> | retrieved 2026-12-27 10:07 UTC | T1 | `d3ee31674b674c8eea6623600999683dbd62cd48c2c074560869a22d9ebd179e` |
| `IEX-TA-2023-006` | 2023-04-07 | <https://iextrading.com/alerts/#/213> | retrieved 2026-12-27 10:07 UTC | T1 | `91de6092e1450ef8c335b1ab0e7d0a3886bb9913b94d62be62f84479a4dc91e9` |
| `IEX-TA-2023-011` | 2023-05-29 | <https://iextrading.com/alerts/#/219> | retrieved 2026-12-27 10:07 UTC | T1 | `431b9a0666675ef1e29d25eba4546bb11211b2a843ac01402d71527e927b4d75` |
| `IEX-TA-2023-012` | 2023-06-19 | <https://iextrading.com/alerts/#/220> | retrieved 2026-12-27 10:07 UTC | T1 | `420cc73149e72f2fac7cec2eaa07ec184605b5cb41964b684a00691b402db320` |
| `IEX-TA-2023-015` | 2023-07-03 .. 2023-07-04 | <https://iextrading.com/alerts/#/222> | retrieved 2026-12-27 10:07 UTC | T1 | `0036aa3ce55e82d26b30b0003a96550fa5a467aba802fe4215b73512126764d0` |
| `IEX-TA-2023-018` | 2023-09-04 | <https://iextrading.com/alerts/#/226> | retrieved 2026-12-27 10:07 UTC | T1 | `2b3a2c943389591653d439ea31f2b730981f117984cbd7a247c3e3f6eae41d62` |
| `IEX-TA-2023-024` | 2023-11-23 .. 2023-11-24 | <https://iextrading.com/alerts/#/232> | retrieved 2026-12-27 10:07 UTC | T1 | `c24f443014656c8a2e19f028a7ee498da15efe6b12a912fc06dc16e58ad2448b` |
| `IEX-TA-2023-028` | 2023-12-25 .. 2024-01-01 | <https://iextrading.com/alerts/#/236> | retrieved 2026-12-27 10:07 UTC | T1 | `90bbff0c5aeb61104fc56b891cf9bb49a03896cc6b2bd827a4264153447db0e7` |
| `IEX-TA-2024-001` | 2024-01-15 | <https://iextrading.com/alerts/#/237> | retrieved 2026-12-27 10:07 UTC | T1 | `0599b121c62a6c15016b7d82bd0f948bf6648c86d4d74aa4aded31c40adce64d` |
| `IEX-TA-2024-004` | 2024-02-19 | <https://iextrading.com/alerts/#/240> | retrieved 2026-12-27 10:07 UTC | T1 | `be123ec7ac24d2e55b6fef3f59186c02ce39464d45b6f2ca777094bede31e830` |
| `IEX-TA-2024-006` | 2024-03-29 | <https://iextrading.com/alerts/#/242> | retrieved 2026-12-27 10:07 UTC | T1 | `cad0953e284b025a02ced7821ef90de95180c079f56e560bd589e12e06d7e4b5` |
| `IEX-TA-2024-014` | 2024-05-27 | <https://iextrading.com/alerts/#/251> | retrieved 2026-12-27 10:07 UTC | T1 | `f5c6e959cfa17f7407160b05fed3b16de3270af8cd68201618f65ef240371c5a` |
| `IEX-TA-2024-016` | 2024-06-19 | <https://iextrading.com/alerts/#/253> | retrieved 2026-12-27 10:07 UTC | T1 | `d522aa705fd6a8a62f23b4b5fb467c5b50ca507bc30e884145403d960a0ef0a8` |
| `IEX-TA-2024-017` | 2024-07-03 .. 2024-07-04 | <https://iextrading.com/alerts/#/254> | retrieved 2026-12-27 10:07 UTC | T1 | `df7965c9e0317de8e4da1b5d3a2875348dad7cee8f8c704080f029305d6ae51d` |
| `IEX-TA-2024-022` | 2024-09-02 | <https://iextrading.com/alerts/#/261> | retrieved 2026-12-27 10:07 UTC | T1 | `548e380c0d05db46d0f97741e324d9ac5a7fa0f76233998f3d940d6b794e3cec` |
| `IEX-TA-2024-035` | 2024-11-28 .. 2024-11-29 | <https://iextrading.com/alerts/#/273> | retrieved 2026-12-27 10:07 UTC | T1 | `137444a4d64d5e524b46a7801bf6964b1f3d98bdaa6a752afa8ff905917c0683` |
| `IEX-TA-2024-039` | 2024-12-24 .. 2025-01-01 | <https://iextrading.com/alerts/#/279> | retrieved 2026-12-27 10:07 UTC | T1 | `a9a999285a1acd538824f07f42c3b97c9d7aba111ecbced46804b3017780a811` |
| `IEX-TA-2024-040` | 2025-01-09 | <https://iextrading.com/alerts/#/281> | retrieved 2026-12-27 10:07 UTC | T1 | `6cc86d29ffb5080796c344a8689a7844968f066064861956dbd8598c95bf30e8` |
| `IEX-TA-2025-001` | 2025-01-20 | <https://iextrading.com/alerts/#/282> | retrieved 2026-12-27 10:07 UTC | T1 | `f6cd7df67dc6d9ee1b185aa9df6b956183e9c931d68e33b85ee066e584535a08` |
| `IEX-TA-2025-003` | 2025-02-17 | <https://iextrading.com/alerts/#/284> | retrieved 2026-12-27 10:07 UTC | T1 | `2ac9ab55e0bcabf0e625454979e6927d023f9b43c708fee483061c4c77dc3db3` |
| `IEX-TA-2025-006` | 2025-04-18 | <https://iextrading.com/alerts/#/288> | retrieved 2026-12-27 10:07 UTC | T1 | `ff84298b1d2577df97f3c4e640da5fa3080098732e6c7bfd069c4f8f1c7c4588` |
| `IEX-TA-2025-010` | 2025-05-26 | <https://iextrading.com/alerts/#/292> | retrieved 2026-12-27 10:07 UTC | T1 | `89f5a89908b93a60251da4568218a90617443834b9baecd534506db6f9810c36` |
| `IEX-TA-2025-013` | 2025-06-19 | <https://iextrading.com/alerts/#/295> | retrieved 2026-12-27 10:07 UTC | T1 | `46dc323772d004f02fff56cfe2c6bf66491d25247421c038339f04ae3f929040` |
| `IEX-TA-2025-014` | 2025-07-03 .. 2025-07-04 | <https://iextrading.com/alerts/#/296> | retrieved 2026-12-27 10:07 UTC | T1 | `3bb87485d9a25fff74f804112d8d7ba17c06fd80a6464ccd27e24ac0f7de5e5e` |
| `IEX-TA-2025-021` | 2025-09-01 | <https://iextrading.com/alerts/#/304> | retrieved 2026-12-27 10:07 UTC | T1 | `5ef90cbf70af36c0ce7f0e8306d1796ddf8042d3eb86b5103d114c7fb89578b1` |
| `IEX-TA-2025-033` | 2025-11-27 .. 2025-11-28 | <https://iextrading.com/alerts/#/319> | retrieved 2026-12-27 10:07 UTC | T1 | `692dbd0db78146246bf8bcbb70336bf887c0b8bd410ac648faf63d54a374cfd7` |
| `IEX-TA-2025-037` | 2025-12-24 .. 2025-12-25 | <https://iextrading.com/alerts/#/323> | retrieved 2026-12-27 10:07 UTC | T1 | `234d0eb173b5c57baa48a75a1eea470046fc0d95dc0f0e453e95286b006bc7ea` |

## Gaps and residual risks

- **None below the launch.** The exchange identity is `CLOSED` before the sourced
  2016-08-19 launch, so nothing is carried and the horizon is `—`. The
  predecessor IEX ATS is out of scope by identity. A session query before
  launch observes the closed profile. Holiday classification there returns
  `UnresolvedGap` because the first audited window begins at launch.
- **IEX Options, discrepancy #4.** The later operator statement in
  `IEX-34-107103`, Federal Register 91, page 82317, section II.A.1, resolves
  the August filings’ planning language. “IEX Options commenced trading on
  October 2, 2026.” The IEX hours page publishes separate options sessions.
  This facility of Investors Exchange LLC stays outside the equity identity.
  Its options schedule would require an independently admitted identity.
  The filing is archived at
  `reviews/2026-12-27-sweep/us_equities/iex-34-107103.pdf`.

## Module narrative (moved from src/calendar/schedules/equities/us/ats.rs on 2026-09-12 UTC)

Investors Exchange's initial exchange rules and living hours table define
System Hours as 08:00–17:00 ET around the 09:30–16:00 regular session.
Trading Alert 2016-042 dates the exchange launch to 2016-08-19 and records
the symbol-by-symbol phase-in through 2016-09-02, when the predecessor ATS
ceased. The stable `iex` exchange identity is therefore closed before the
first non-test securities transitioned; ATS history is not conflated with it.
Both System Hours wings are executable: the exchange rules run the same
continuous order book in the pre-market and post-market sessions as in the
regular one, so trades print throughout and neither wing is order entry.
https://www.sec.gov/files/rules/sro/iex/2016/34-78447.pdf
https://www.iex.io/resources/trading/trading-hours-holidays
https://iextrading.com/trading/alerts/2016/042/

Blue Ocean ATS 20:00→04:00 ET new-order trading window, Sunday through Thursday.

The window matches continuously — Blue Ocean's overnight book crosses and
prints throughout it, so it is a tradeable extended session, not order entry.

The live SEC Form ATS-N ends new-order acceptance at 04:00. It permits
resting-book clearing matches for less than a further minute, but that
bounded cleanup is outside this new-order session scope. Friday night is
excluded because the reporting facility is unavailable on Saturday.
<https://www.sec.gov/Archives/edgar/data/1795131/000090266426001359/xslATS-N_X01/primary_doc.xml>

The `blue_ocean_ats` profile is scoped to Blue Ocean's production ATS
service, whose official launch was 2021-10-05. The operator describes an
earlier June 2021 beta without a day-level start; testing/beta activity is
outside this production-service identity and is not backfilled as trading.
The launch-era, 2023, and live ATS-N filings all end new-order acceptance at
04:00. The live filing's sub-minute resting-book cleanup is excluded from the
stated new-order trading-window scope, so it creates no schedule revision.
https://blueocean-tech.io/2021/10/05/announcing-launch-of-blue-ocean-ats-afterhours-trading/
https://blueocean-tech.io/timeline/
https://www.sec.gov/Archives/edgar/data/1795131/000153949721000764/primary_doc.xml
https://www.sec.gov/Archives/edgar/data/1795131/000153949723000091/primary_doc.xml
