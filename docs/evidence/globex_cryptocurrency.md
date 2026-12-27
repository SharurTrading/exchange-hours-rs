<!-- SPDX-License-Identifier: MIT-0 -->

# `globex_cryptocurrency` — evidence

- **Kind:** `MarketHoursKey`
- **Owner module:** [`cryptocurrency.rs`](../../src/calendar/schedules/futures/us/cryptocurrency.rs)
- **Source sets:** [`US-CME-GROUP`](../schedules/sources.md#us-cme-group)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-09-12 UTC)

CME non-spot-quoted cryptocurrency futures retain the 2026-05-29 transition, current 24/7 phases and following-open-business-day convention. The five-day era's Sunday 16:00–17:00 and Monday–Thursday 16:45–17:00 CT Pre-Opens are witnessed from the 2017-12-17 launch by the maintainer-directed market-data audit of 2026-10-15, and the launch-to-2018 holiday coverage remains intact. Six Saturday maintenance arrangements are retained: three legacy August/September temporary profiles, plus October 3, October 24 and October 31 as complete trade-date exceptions keyed to 2026-10-05, 2026-10-26 and 2026-11-02. The October 3 04:45 queue already sourced on 2026-10-16 is preserved; the 2026-10-31 T2 retrieval additionally supplies the October 24 15:15–15:30 and October 31 04:45–05:00 CT queues. All four audited windows, the confirmed 2023-01-16 ordinary session and the September 19 07:45–08:00 CT queue remain unchanged.

## 2026-10-17 UTC — Saturday replacement queues (#360)

The retained operator service events for 2026-09-19 state 07:45 Pre-Open and
08:00 open, carrying trade date 2026-09-21. For 2026-10-03 they state 04:45
Pre-Open and 05:00 open, carrying trade date 2026-10-05. The temporary profiles
now retain those explicit queues instead of declaring all extended Saturdays
queue-free. The standard 03:45 queue is still absent on those dates; the
replacement queue ends at the sourced matching reopen. Other extensions have
no sourced replacement queue in this review and retain that disclosed omission.
Order acceptance is true inside the two queues, while matching and trading-bar
starts remain at 08:00 and 05:00 CT respectively. No audited holiday window or
coverage verdict changes.

## Revision rows

- 2017-12-17 — T1 — CME SER-8051R — five-day launch grid, 17:00–16:00 CT.
- 2026-05-29 — T1 — CME filing 26-114 — one-day bridge into the 24/7 grid.
- 2026-05-30 — T1 — CME filing 26-114 — permanent 24/7 normal week.
- 2026-08-01 — T1 — CME Globex notice 20260727 — Saturday reopen 09:00 CT.
- 2026-08-02 — T1 — CME Globex notice 20260727 — revert to the standard window.
- 2026-08-29 — T1 — CME Globex notice 20260824 — Saturday reopen 06:00 CT.
- 2026-08-30 — T1 — CME Globex notice 20260824 — revert to the standard window.
- 2026-09-19 — T1 — CME Globex notice 20260824 — Saturday reopen 08:00 CT.
- 2026-09-20 — T1 — CME Globex notice 20260824 — revert to the standard window.

## Holidays

**Coverage:** 2017-12-17..2018-12-31, 2019-01-01..2021-12-31, 2022-01-01..2024-12-31, 2025-01-01..2027-12-31, 2028-01-17..2028-01-18, 2028-02-21..2028-02-22, 2028-04-13..2028-04-14 (inclusive venue-local trade dates; the first window opens at the five-day grid's launch).

**Four contiguous audited eras through 2027.** The table declares 7 coverage windows:
`2017-12-17..2018-12-31`, the launch window the day-by-day audit opened at the five-day grid's
launch; `2019-01-01..2021-12-31`, from CME's own published Globex holiday schedules at **T1**;
`2022-01-01..2024-12-31`, from the 2022 workbooks and 2023 one-pagers at T1 and CME's service
responses at **T2**; and `2025-01-01..2027-12-31, 2028-01-17..2028-01-18, 2028-02-21..2028-02-22, 2028-04-13..2028-04-14`, from the trading-hours service at T2. The eras through 2027 are
adjacent, so no gap lies between them; the three 2028 split windows are not adjacent to them —
unaudited spans lie between and after them, and refuse as covered gaps. Everything before the
2017-12-17 launch lies outside every declared window,
and `holiday_on` therefore has **no answer** there rather than reporting an unaudited date as
normal: the 2013-2015 era is declared by the six families CME published a holiday schedule for,
but not by this one, because the years before its 2017-12-17 launch list no cryptocurrency futures
at all and no crypto line exists on any 2013-2015 sheet to source; the eras before 2010 are out of
scope below the crate's January-2010 floor. `HolidayCoverage::windows()` lists the 7, and `contains`
answers per date.
**Zone.** Verbatim from the operator page: "Trading hours are subject to change
and are in U.S. Central Time unless otherwise stated." This channel prints no
Eastern column, so no ET value is asserted anywhere below; every instant is CT
as printed.

**Event vocabulary**, verbatim from the same page: `preopen` — "Order Entry,
modification, and cancel are allowed. No order matching."; `open` — "Start of
continuous trading phase. Order matching begins."; `closed` — "Final Close of
the date. Day and GTD (current trade date) orders are eliminated." A `closed`
event is therefore the operator's own statement of which trade date ended, and
`/TD <date>` is the trade date the service prints beside an event.

**Family label.** The service groups products, and `Cryptocurrency (BTC)` — the
Bitcoin future as the group's representative product — is the line this key is
built from. No separate line for ETH, MBT or MET is published in this channel.

**How an event-date record became a trade-date row.** CME keys a holiday by the
civil day its events fall on and prints each event's own trade date. The crate
keys by the trade date. So a record whose events all carry the *following*
business date is evidence that the holiday has **no trade date of its own**, and
the date is not a `normal` day. Which row states that absence depends on the era
and on whether the preceding evening's leg ran: a `closed` row on the holiday
itself where the operator published no session for it at all, or the following
business day's merged `replacement blocks` row where the operator ran matching
across it and only re-labelled the span. The table below gives each shape and the
row it becomes. The retrieval's own status words map onto that as follows:

| Retrieval status and note | Crate row |
|---|---|
| `closed` with `no events published` | `closed` |
| `closed` `[N17]` — only a 16:00 CT pre-open and a 17:00 CT open, both already carrying the next business date | `closed` |
| `modified` `[N3]` — no final close on the date and a 16:00 CT rather than 16:45 CT pre-open, the whole span rolling into the next business day | no row on the holiday; `replacement blocks` on that next business day |
| `modified` `[N10]` — 24/7 era, Monday or Thursday holiday: the 16:00 CT final close is omitted outright | `closed` on the holiday **and** `replacement blocks` on the following trade date |
| `closed` `[N19]` — 24/7 era, Friday holiday: the 16:00 CT final close is printed but carries the following Monday's trade date | `closed` |
| `early_close` with `close_instant` | `early close` at that instant |
| `modified` `[N6]` — a normal final close with no evening re-open, the leg the *neighbouring* `closed` row already removes | no row |
| `modified` `[N18]` / `normal` `[N8]` — the date settles its own trade date and only the re-open rolls | no row |

### Interpretive notes

The mapping table above annotates its retrieval shapes with the retrieval's own
short codes — `N3`, `N6`, `N8`, `N10`, `N17`, `N18` and `N19` — and the 2025 and
2026 sections below cite `N3`, `N6` and `N18` again in their interpretive steps.
Those codes are defined in the research store's `raw/cme-2025-2027/INDEX.md`
(`N1`..`N16`, `EC`), in that file's round-1 addendum (`N17`, `N18`) and in
`raw/cme-2025-2027-repair/INDEX.md` (`N19`), none of which is committed, so a
reader following a row to its reasoning currently reaches a dead reference. Every
code this file's mapping table and interpretive steps print is defined here beside
the bytes that exhibit it; `N1` is the one code the store defines that this file
never prints, and it is left undefined at the end of this section. Artifact
paths are relative to the research store's `holidays/` directory, and every
quotation below is a verbatim substring of the file at the path named beside it —
the JSON, or the reader-original `.md` where the path names one — given with the
product id and the `eventDate` it was read from. The modelled line throughout is
product `8478` (Bitcoin Futures; the service prints its `globex` code as `BTC`
and its schedule `groupCode` as `BF`).

| Note | In one line | Crate row |
|---|---|---|
| `N3` | five-day era, Monday or Thursday holiday: the normal 16:00-17:00 CT matching pause is printed as a 16:00 CT `preopen` rather than as a final close, and every event on the span carries the following business day's trade date | no row on the holiday; the merged span ships as `HolidayKind::ReplacementBlocks` on that following business day |
| `N6` | a final close at the normal 16:00 CT but no evening re-open | no row (the missing leg belongs to the neighbouring `closed` row) |
| `N8` | the published event list — times, types and printed trade dates — equals the family's normal grid for that weekday | no row (audited normal) |
| `N10` | 24/7 era, Monday or Thursday holiday: the 16:00 CT final close is omitted outright, so the holiday's own 16:00-16:01 CT minute carried no matching break | `HolidayKind::Closed` on the holiday, and `HolidayKind::ReplacementBlocks` on the following trade date |
| `N17` | no day session: only a 16:00 CT pre-open and a 17:00 CT open, both already carrying the next business day's trade date | `HolidayKind::Closed` on that trade date |
| `N18` | the published event times equal the normal grid, but the re-open carries a trade date that skips the following closed holiday | no row (the closure it rolls past carries one) |
| `N19` | 24/7 era, Friday holiday: the 16:00 CT final close is printed but carries the following Monday's trade date | `HolidayKind::Closed` on that trade date |

**`N3` — the ordinary daily 16:00-17:00 CT matching pause, no early close: the operator prints its normal 16:00 CT boundary as a `preopen` rather than as a final close, so no final close falls on the date and its trade date rolls to the next business day.**

- **Evidence.** `raw/cme-2025-2027/arc/thbp_2025-01-19_2025-01-21_20241220155340.json` — document `CME-SVC-2025-01-19`, sha256 `4f2ab56af14e7b3a6978e7fa6db8e2cfc63a82d06428cd88844f0e5bcf534f40`, archive capture 2024-12-20T15:53:40Z. Product `8478`, `eventDate` `2025-01-20` (Monday, Martin Luther King Jr. Day):

  ```json
  {"groupCode":"BF","eventDate":"2025-01-20","events":[{"tradingDate":"2025-01-21","eventTime":"16:00","marketEventType":"preopen"},{"tradingDate":"2025-01-21","eventTime":"17:00","marketEventType":"open"}]}
  ```

  The Sunday this family's five-day week opens on, and the trade date every event in the response names, from the same artifact:

  ```json
  {"groupCode":"BF","eventDate":"2025-01-19","events":[{"tradingDate":"2025-01-21","eventTime":"16:00","marketEventType":"preopen"},{"tradingDate":"2025-01-21","eventTime":"17:00","marketEventType":"open"}]}
  {"groupCode":"BF","eventDate":"2025-01-21","events":[{"tradingDate":"2025-01-21","eventTime":"16:00","marketEventType":"closed"},{"tradingDate":"2025-01-22","eventTime":"16:45","marketEventType":"preopen"},{"tradingDate":"2025-01-22","eventTime":"17:00","marketEventType":"open"}]}
  ```

  No event anywhere in that response carries trade date 2025-01-20: the request covers exactly these three `eventDate` records, and every event in them carries 2025-01-21 or 2025-01-22.

- **Crate row.** No row on the holiday 2025-01-20, and the span ships as `HolidayKind::ReplacementBlocks` on the trade date the operator labels it with, 2025-01-21 — `(2025, 1, 21, ReplacementBlocks(&MERGED_SESSION_BLOCKS), T2, "CME-SVC-2025-01-19")` in `src/calendar/schedules/holidays/globex_cryptocurrency.rs`. 2025-02-18, 2025-05-27, 2025-09-02, 2026-01-20, 2026-02-17 and 2026-05-26 carry the same kind and block table; 2025-06-20 uses `MERGED_SESSION_AFTER_WEEKDAY_BLOCKS`, because its span opens on a Wednesday evening and the `-2` queue is the operator's ordinary 16:45 CT; and 2025-11-28 uses `MERGED_THANKSGIVING_FRIDAY_BLOCKS` for the `07:00-07:30` CT pause its finalised publication adds. That the holiday keys no row is the crate's interpretive step, and its point is what it does **not** do: the 16:00 CT event on 2025-01-20 is a `preopen`, an order-entry-only event by the operator's own vocabulary quoted above, and the crate does not read it as a session close (LAW-SESSION-NOT-EXPIRY). What makes the reading right is the trade dates the operator prints: matching ran from the Sunday 17:00 CT open through the holiday's own 16:00 CT pause and resumed at 17:00 CT, and the operator attached 2025-01-21 to every part of that span. A `closed` row on 2025-01-20 would delete an evening and a day the operator ran; an early close would invent a boundary no event states. What a scalar boundary cannot state — the reassignment of the span's trade date — is what the `ReplacementBlocks` row states instead, so the merge ships rather than being recorded as a gap.

- **Falsified by.** A CME publication printing an early final close on `eventDate` 2025-01-20, or printing any event on it carrying trade date 2025-01-20.

**`N6` — a final close at the normal 16:00 CT but no evening re-open.**

- **Evidence.** `raw/cme-2025-2027/arc/thbp_2025-04-17_2025-04-19_20241220155340.json` — document `CME-SVC-2025-04-17`, sha256 `865a1d4f08102e00151bd87ab2b8e8a7720e9203a17aaaba24627ade3ed26e74`, archive capture 2024-12-20T15:53:40Z. Product `8478`, `eventDate` `2025-04-17`, whose record holds exactly one event:

  ```json
  {"groupCode":"BF","eventDate":"2025-04-17","events":[{"tradingDate":"2025-04-17","eventTime":"16:00","marketEventType":"closed"}]}
  ```

  An ordinary day of the same era prints three, as the `N3` quotation above shows: the same 16:00 CT close, then a 16:45/17:00 CT re-open carrying the next trade date. The next record in this response is the closure that missing leg would have served:

  ```json
  {"groupCode":"BF","eventDate":"2025-04-18","events":[]}
  ```

- **Crate row.** No row — this file records 2025-04-17, 2025-07-03 and 2025-12-31 as `modified` `[N6]` records that ship nothing. What makes that right: the only event the operator omitted is the evening re-open, and that leg's trade date is the *next* date — 2025-04-18 here — which the neighbouring `closed` row already removes in full, so the missing leg is not this date's to state. The 16:00 CT event is the family's ordinary final close at its ordinary instant, so there is no early close to carry either, and the next date's own row is where the closure belongs.

- **Falsified by.** A later publication printing an evening re-open on `eventDate` 2025-04-17, which would make its 16:00 CT instant a pause rather than the day's end and would mean 2025-04-18 held a session that the `Closed` row deletes.

**`N8` — the published event list — times, types and printed trade dates — equals the family's normal grid for that weekday, so nothing about the date changed.**

- **Evidence.** `raw/cme-2025-2027-repair/live/probeA_2026-06-17_2026-06-19.md` — research id `D66`, sha256 `f9ee38678821e32e8f54f8084366024173462b108376658be423581c1ba77e09`, retrieved 2026-09-12T08:55:13Z. This is the reader-original `.md`; the `json/probeA_2026-06-17_2026-06-19.json` beside it is a derived re-serialisation, and the sha256 above hashes the `.md`, so the `.md` is what is cited and what the quotation below is a substring of. The corresponding archived capture is **superseded** for this date: `raw/cme-2025-2027/arc/thbp_2026-06-17_2026-06-19_20260129012310.json` was taken 2026-01-29, before CME moved this family to 24/7 on 2026-05-29, and prints the retired `16:45 preopen; 17:00 open` pair. Product `8478`, `eventDate` `2026-06-17` (Wednesday):

  ```json
  {"groupCode":"BF","eventDate":"2026-06-17","events":[{"tradingDate":"2026-06-17","eventTime":"16:00","marketEventType":"closed"},{"tradingDate":"2026-06-18","eventTime":"16:01","marketEventType":"preopen"},{"tradingDate":"2026-06-18","eventTime":"16:02","marketEventType":"open"}]}
  ```

  The baseline is the reference week `raw/cme-2025-2027/live/normal/normalweek_main.json` — sha256 `d3bd6e890bdc427d2ebd3ece48dedc56eb231178be82c69ab3ac427f0b09dc0a`, indexed in `raw/cme-2025-2027/INDEX.md` as "the normal-grid baseline every holiday row is measured against" — product `8478`, `eventDate` `2026-10-21`, the same weekday:

  ```json
  {"groupCode":"BF","eventDate":"2026-10-21","events":[{"tradingDate":"2026-10-21","eventTime":"16:00","marketEventType":"closed"},{"tradingDate":"2026-10-22","eventTime":"16:01","marketEventType":"preopen"},{"tradingDate":"2026-10-22","eventTime":"16:02","marketEventType":"open"}]}
  ```

  Same three times, same three types, and in both the 16:00 CT close carries the date's own trade date while the re-open carries the next calendar day's.

- **Crate row.** No row — 2026-06-17 is inside the 2025-2027 window and ships nothing, which is the crate's audited-normal claim. What makes that right: every answer the crate gives for the date is the ordinary 24/7 grid the response prints, so a row could only change a correct one; the roll past 2026-06-17 is the family's ordinary roll; and the next closure, 2026-06-19, carries its own `Closed` row.

- **Falsified by.** A publication whose `eventDate` 2026-06-17 events differ in time, event type or printed trade date from the same weekday's grid in the reference week.

**`N10` — 24/7 era, Monday or Thursday holiday: the 16:00 CT daily final close is omitted outright, so trading is continuous across the date and its trade date rolls.**

- **Evidence.** `raw/cme-2025-2027/live/thbp/thbp_2026-09-06_2026-09-08.json` — document `CME-SVC-2026-09-06`, sha256 `01fb78ffaac10eac466fed53674214222f05aed518b9d93a4b42cf8957147bca`, live retrieval 2026-09-12T04:30Z. Product `8478`, `eventDate` `2026-09-07` (Monday, Labor Day), whose record holds two events where an ordinary day holds three:

  ```json
  {"groupCode":"BF","eventDate":"2026-09-07","events":[{"tradingDate":"2026-09-08","eventTime":"16:01","marketEventType":"preopen"},{"tradingDate":"2026-09-08","eventTime":"16:02","marketEventType":"open"}]}
  ```

  The next record in the same response shows the complete grid, for contrast:

  ```json
  {"groupCode":"BF","eventDate":"2026-09-08","events":[{"tradingDate":"2026-09-08","eventTime":"16:00","marketEventType":"closed"},{"tradingDate":"2026-09-09","eventTime":"16:01","marketEventType":"preopen"},{"tradingDate":"2026-09-09","eventTime":"16:02","marketEventType":"open"}]}
  ```

  The Thursday case prints the same two-event shape, in `raw/cme-2025-2027/live/thbp/thbp_2026-11-25_2026-11-27.json` — document `CME-SVC-2026-11-25`, product `8478`, `eventDate` `2026-11-26`:

  ```json
  {"groupCode":"BF","eventDate":"2026-11-26","events":[{"tradingDate":"2026-11-27","eventTime":"16:01","marketEventType":"preopen"},{"tradingDate":"2026-11-27","eventTime":"16:02","marketEventType":"open"}]}
  ```

- **Crate row.** **Two** rows per date. `HolidayKind::Closed` on trade date 2026-09-07 — `(2026, 9, 7, HolidayKind::Closed, T2, "CME-SVC-2026-09-06")`, and the same kind on 2026-11-26 and on this file's six 2027 Monday and Thursday holidays — so the 24/7 roll skips the date, which is what the printed trade dates already show happening. And `HolidayKind::ReplacementBlocks` on the trade date the merged span carries — `(2026, 9, 8, ReplacementBlocks(&MERGED_24X7_AFTER_MONDAY_HOLIDAY_BLOCKS), T2, "CME-SVC-2026-09-06")`, with the same pair for 2026-11-27 and the six 2027 dates. This is the crate's interpretive step, and its honest limit is that the operator prints **no** 16:00 CT event here at all: the crate reads an omission, not a printed close. What makes the reading right is the trade dates the operator does print — both events that bracket the missing boundary carry 2026-09-08, so the holiday has no trade date of its own to key a row to — and the contrast inside the same era, which is what the block row now rests on:
  - the same service prints the 16:00 CT `closed` on **all seven** of the era's Friday holidays (2026-06-19, 2026-07-03, 2026-12-25, 2027-01-01, 2027-03-26, 2027-06-18 and 2027-12-24) and on every ordinary weekday of the reference week, so the omission is a property of these eight dates rather than of a date that carries no trade date of its own;
  - reading the published list as the day's **complete** set of state changes, no `closed` at 16:00 leaves matching running across that minute, and the 16:01 `preopen` is the state change the operator does publish.
- **Block shape.** A Monday holiday's merged day runs from the pre-holiday Friday 16:02 CT to the following Tuesday 16:00 CT, so its blocks sit at offsets `-4` through `0`; a Thursday holiday's runs from the pre-holiday Wednesday 16:02 CT to the Friday 16:00 CT, at offsets `-2` through `0`. The shorter `-2..0` shape a five-day-era merged row uses was **probed rather than assumed** and is not sufficient here: a replacement record replaces every normal-week occurrence `assign_normal` gives its own trade date, and for a Monday holiday the closed Monday rolls the Friday-evening and whole-weekend blocks into that trade date too, so the record must restate them. Measured with a caller-supplied `ReplaceSessions` record on 2026-09-08 carrying only offsets `-2..0`, the crate answers `Closed` for every instant from 2026-09-04 16:02 CT through 2026-09-06 00:00 CT.
- **Residual risk — the Monday rows' opening.** Every Monday-holiday retrieval starts on the **Sunday** (`fromEventDate` 2026-09-06, 2027-01-17, 2027-02-14, 2027-05-30, 2027-07-04 and 2027-09-05), so no captured window states the pre-holiday Friday and the Saturday those merged days open on. Those blocks restate the reference week's ordinary 24/7 grid and the following-business-date roll the operator's own Sunday-to-Tuesday events exhibit, rather than the same window's own bytes. The two Thursday rows have no such gap: `CME-SVC-2026-11-25` and `CME-SVC-2027-11-24` each cover their whole Wednesday-to-Friday span. Closing condition: a retrieval whose `fromEventDate` is the pre-holiday Friday, while that window is still in the service's retention — the service answered the Sunday-starting window `CME-SVC-2026-09-06` six days after its first day, so an earlier start is what the same call form needs. Tracked under #116.

- **Falsified by.** A CME publication printing the 16:00 CT final close on `eventDate` 2026-09-07, or any event on it carrying trade date 2026-09-07.

**`N17` — no day session on the holiday: the operator publishes only a 16:00 CT pre-open and a 17:00 CT open, both already carrying the next business day's trade date.**

- **Evidence.** `raw/cme-2025-2027/arc/thbp_2025-12-31_2026-01-02_20260619114105.json` — document `CME-SVC-2025-12-31`, sha256 `0ed61f8328eda4746265cc8e197f10cd53aec06c2b393927bab27c913993d314`, archive capture 2026-06-19T11:41:05Z. Product `8478`, `eventDate` `2026-01-01`:

  ```json
  {"groupCode":"BF","eventDate":"2026-01-01","events":[{"tradingDate":"2026-01-02","eventTime":"16:00","marketEventType":"preopen"},{"tradingDate":"2026-01-02","eventTime":"17:00","marketEventType":"open"}]}
  ```

  The evening before it, in the same response, is an `N6`-shaped record for its own trade date with no re-open:

  ```json
  {"groupCode":"BF","eventDate":"2025-12-31","events":[{"tradingDate":"2025-12-31","eventTime":"16:00","marketEventType":"closed"}]}
  ```

- **Crate row.** `HolidayKind::Closed` on trade date 2026-01-01 — `(2026, 1, 1, HolidayKind::Closed, T2, "CME-SVC-2025-12-31")`, and the same shape for 2025-01-01 and 2025-12-25. Why that is right: the family's five-day grid has one session per trade date, opening 17:00 CT the previous evening; the 2025-12-31 record shows that leg not running, and both events printed against 2026-01-01 carry 2026-01-02, so nothing is assignable to the holiday. The 17:00 CT open is the next trade date's session beginning — the shape the ordinary week already has — not a session belonging to 2026-01-01, and no expiry, settlement or order-entry cutoff is being read as a close (LAW-SESSION-NOT-EXPIRY).

- **Falsified by.** An event on `eventDate` 2026-01-01 carrying trade date 2026-01-01, or an evening re-open on 2025-12-31 carrying it.

**`N18` — the published event times equal the family's normal grid for that weekday, but the re-open carries a trade date that skips the following closed holiday, so the date settles its own trade date and only the re-open rolls past the closure.**

- **Evidence.** Two records exhibit it. First, `raw/cme-2025-2027-repair/live/probeA_2026-07-02_2026-07-04.md` — research id `D67`, sha256 `0e8b38b67779644a22d41de94e315e599198d6c8c739ef35196163779aacfd4b`, retrieved 2026-09-12T08:55:14Z; the reader-original `.md`, cited as for `N8` above, and again the archived 2026-01-29 capture `raw/cme-2025-2027/arc/thbp_2026-07-02_2026-07-04_20260129012216.json` is superseded by it. Product `8478`, `eventDate` `2026-07-02` (Thursday, the eve of the closed Friday 2026-07-03):

  ```json
  {"groupCode":"BF","eventDate":"2026-07-02","events":[{"tradingDate":"2026-07-02","eventTime":"16:00","marketEventType":"closed"},{"tradingDate":"2026-07-06","eventTime":"16:01","marketEventType":"preopen"},{"tradingDate":"2026-07-06","eventTime":"16:02","marketEventType":"open"}]}
  ```

  Second, `raw/cme-2025-2027/live/thbp/thbp_2027-12-22_2027-12-25.json` — document `CME-SVC-2027-12-22`, sha256 `5edc4dd588a32faa74f841494c10a3df48692dca29843c3581bad3e18c30fef9`, live retrieval 2026-09-12T04:30Z; product `8478`, `eventDate` `2027-12-23` (Thursday, the eve of the closed Friday 2027-12-24):

  ```json
  {"groupCode":"BF","eventDate":"2027-12-23","events":[{"tradingDate":"2027-12-23","eventTime":"16:00","marketEventType":"closed"},{"tradingDate":"2027-12-27","eventTime":"16:01","marketEventType":"preopen"},{"tradingDate":"2027-12-27","eventTime":"16:02","marketEventType":"open"}]}
  ```

  The reference week `raw/cme-2025-2027/live/normal/normalweek_main.json` (sha256 `d3bd6e890bdc427d2ebd3ece48dedc56eb231178be82c69ab3ac427f0b09dc0a`) carries the ordinary Thursday grid whose times both records keep:

  ```json
  {"groupCode":"BF","eventDate":"2026-10-22","events":[{"tradingDate":"2026-10-22","eventTime":"16:00","marketEventType":"closed"},{"tradingDate":"2026-10-23","eventTime":"16:01","marketEventType":"preopen"},{"tradingDate":"2026-10-23","eventTime":"16:02","marketEventType":"open"}]}
  ```

- **Crate row.** No row on either `N18` date — 2026-07-02 and 2027-12-23 both ship nothing. What makes that right: each settles its own trade date at the operator's ordinary 16:00 CT close, so every answer the crate gives for it is already the ordinary week's; the closure each re-open rolls past is the **following** date and carries its own `Closed` row — `(2026, 7, 3, HolidayKind::Closed, T2, "CME-SVC-2026-07-03")` and `(2027, 12, 24, HolidayKind::Closed, T2, "CME-SVC-2027-12-22")`. The second closure is exhibited twice over in the one artifact: the 2027-12-24 record is itself the `N19` shape below, printing all three of its events against 2027-12-27 —

  ```json
  {"groupCode":"BF","eventDate":"2027-12-24","events":[{"tradingDate":"2027-12-27","eventTime":"16:00","marketEventType":"closed"},{"tradingDate":"2027-12-27","eventTime":"16:01","marketEventType":"preopen"},{"tradingDate":"2027-12-27","eventTime":"16:02","marketEventType":"open"}]}
  ```

  — so the crate reads that closure from the holiday's own bytes as well as from the eve's re-open.

- **Falsified by.** The 16:00 CT close on such a date carrying the following Monday's trade date instead of its own, which is `N19` and not `N18`, or the re-open carrying the day's own trade date, which is `N8` and not `N18`.

**`N19` — 24/7 era, Friday holiday: the 16:00 CT final close *is* published, but it carries the following Monday's trade date, so the holiday settles no trade date of its own and the whole day rolls into the next business date.**

- **Evidence.** `raw/cme-2025-2027/live/thbp/thbp_2026-12-24_2026-12-26.json` — document `CME-SVC-2026-12-24`, sha256 `bdc1fe831adb794bcf8aeb7e99baf6af2009d1ff9969d0a48b18b2ebc2e1e829`, live retrieval 2026-09-12T04:30Z. Product `8478`, `eventDate` `2026-12-25` (Friday, Christmas Day):

  ```json
  {"groupCode":"BF","eventDate":"2026-12-25","events":[{"tradingDate":"2026-12-28","eventTime":"16:00","marketEventType":"closed"},{"tradingDate":"2026-12-28","eventTime":"16:01","marketEventType":"preopen"},{"tradingDate":"2026-12-28","eventTime":"16:02","marketEventType":"open"}]}
  ```

  The contrast is inside the same artifact, one day earlier, where the same three times are printed and the 16:00 CT close carries the date's own trade date:

  ```json
  {"groupCode":"BF","eventDate":"2026-12-24","events":[{"tradingDate":"2026-12-24","eventTime":"16:00","marketEventType":"closed"},{"tradingDate":"2026-12-28","eventTime":"16:01","marketEventType":"preopen"},{"tradingDate":"2026-12-28","eventTime":"16:02","marketEventType":"open"}]}
  ```

  The baseline is the reference week `raw/cme-2025-2027/live/normal/normalweek_main.json` (sha256 `d3bd6e890bdc427d2ebd3ece48dedc56eb231178be82c69ab3ac427f0b09dc0a`), whose ordinary Friday is what this shape is measured against:

  ```json
  {"groupCode":"BF","eventDate":"2026-10-23","events":[{"tradingDate":"2026-10-23","eventTime":"16:00","marketEventType":"closed"},{"tradingDate":"2026-10-26","eventTime":"16:01","marketEventType":"preopen"},{"tradingDate":"2026-10-26","eventTime":"16:02","marketEventType":"open"}]}
  ```

- **Crate row.** `HolidayKind::Closed` on trade date 2026-12-25 — `(2026, 12, 25, HolidayKind::Closed, T2, "CME-SVC-2026-12-24")`, and the same kind for every other 24/7-era Friday holiday this file's 2026 and 2027 tables carry. What makes the reading right: the operator's `closed` event is its own final-close statement in session language, and the trade date printed beside it is 2026-12-28 rather than the date the events fall on, while the ordinary Friday grid prints the Friday's own trade date at that same instant — so the difference is the operator's own statement that this date settles nothing. `Closed` then makes the 24/7 roll skip the date, which is what the printed 2026-12-28 on all three events already says. Unlike `N10`, nothing is missing here: the final close is printed, so no part of the ordinary grid's shape is lost, and no expiry, settlement or order-entry instant is read as a close.

- **Falsified by.** The 16:00 CT close on such a Friday carrying the Friday's own trade date, which is the ordinary `N8` shape, or the operator printing no 16:00 CT event on it at all, which is the `N10` shape.

**`N1` is deliberately not defined here.** This file never prints the code: the shape it names — the service publishing no events for the date — appears only as the unnumbered `closed` with `no events published` row of the mapping table above, and in the `closed` rows this file's 2019-2025 tables derive from that row, whose own text states the shape in full. Defining it would put a code in a reader's path that no row of this file cites.

### 2017

| trade date | kind | instant as printed | document | tier | derived from |
|---|---|---|---|---|---|
| 2017-12-25 | closed | `no session printed` — only the 16:00 pre-open and 17:00 open carrying the next trade date | `MARKET-DATA` | T2 | confirmed with market data 2026-10-15 (UTC): the date carried no session of its own; the confirming artifact is retained privately, so the id does not resolve in the research store |

### 2018

| trade date | kind | instant as printed | document | tier | derived from |
|---|---|---|---|---|---|
| 2018-01-01 | closed | `no session printed` — only the 16:00 pre-open and 17:00 open carrying the next trade date | `MARKET-DATA` | T2 | confirmed with market data 2026-10-15 (UTC); artifact retained privately |
| 2018-01-15 | early close | `12:00 CT` | `MARKET-DATA` | T2 | confirmed with market data 2026-10-15 (UTC): halt at exactly 12:00:00 with the 17:00 CT re-open; artifact retained privately |
| 2018-02-19 | early close | `12:00 CT` | `MARKET-DATA` | T2 | confirmed with market data 2026-10-15 (UTC): halt at exactly 12:00:00 with the 17:00 CT re-open; artifact retained privately |
| 2018-03-30 | closed | `no session printed` — no session events on the date | `MARKET-DATA` | T2 | confirmed with market data 2026-10-15 (UTC): Good Friday removed the trade date and its prior-evening leg; artifact retained privately |
| 2018-05-28 | early close | `12:00 CT` | `MARKET-DATA` | T2 | confirmed with market data 2026-10-15 (UTC): halt at exactly 12:00:00 with the 17:00 CT re-open; artifact retained privately |
| 2018-07-03 | early close | `12:15 CT` | `MARKET-DATA` | T2 | confirmed with market data 2026-10-15 (UTC): final close at exactly 12:15:00 with the 16:45 CT pre-open and 17:00 CT re-open — the July-3 half-day the operator's 2019 one-pager prints for that year; artifact retained privately |
| 2018-07-04 | early close | `12:00 CT` | `MARKET-DATA` | T2 | confirmed with market data 2026-10-15 (UTC): halt at exactly 12:00:00 with the 17:00 CT re-open; artifact retained privately |
| 2018-09-03 | early close | `12:00 CT` | `MARKET-DATA` | T2 | confirmed with market data 2026-10-15 (UTC): halt at exactly 12:00:00 with the 17:00 CT re-open; artifact retained privately |
| 2018-11-22 | early close | `12:00 CT` | `MARKET-DATA` | T2 | confirmed with market data 2026-10-15 (UTC): halt at exactly 12:00:00 with the 17:00 CT re-open; artifact retained privately |
| 2018-11-23 | early close | `12:15 CT` | `MARKET-DATA` | T2 | confirmed with market data 2026-10-15 (UTC): final close at exactly 12:15:00 with no re-open that day; artifact retained privately |
| 2018-12-24 | early close | `12:15 CT` | `MARKET-DATA` | T2 | confirmed with market data 2026-10-15 (UTC): final close at exactly 12:15:00 with no re-open that day; artifact retained privately |
| 2018-12-25 | closed | `no session printed` — only the 16:00 pre-open and 17:00 open carrying the next trade date | `MARKET-DATA` | T2 | confirmed with market data 2026-10-15 (UTC); artifact retained privately |

**The launch-to-2018 window, audited 2026-10-15 (UTC) on market data under the maintainer's direction extending the 2023-01-16 convention (#355).** Every trade date of the span 2017-12-18..2018-12-31 was audited day by day against the sessions themselves: each ordinary weekday carries the prior-evening 17:00 CT open, the 16:00 CT daily close, the 16:45 CT weekday pre-open and the 17:00 CT re-open; each holiday carries the row above; and the sweep's raw anomalies were each re-verified individually — every one an instrument-refresh artifact of the audit tooling except 2018-07-03, whose missing 16:00 close resolved to the 12:15 CT final close the row now states. The window therefore opens at the 2017-12-17 launch, the below-first bridged span shrinks to the pre-launch closure, and the holiday-table refusals the 2026-10-07 one-flank ruling carried for 2017-12-17..2018-12-31 are gone. The same witness closes the five-day era's queue residual (#123, disclosed 2026-10-04): the Sunday 16:00-17:00 CT and Monday-Thursday 16:45-17:00 CT pre-opens ran from the launch (the 2017-12-18 launch Monday, the 2017-12-17 launch Sunday and every sampled ordinary weekday and Sunday through 2020), so the era's normal week serves them cited to `MARKET-DATA`. The 2025 merged-Monday rows were verified with the same data on the same date: each merged Monday (2025-01-20, 02-17, 05-26) and the Juneteenth Wednesday-Thursday pair (06-18/06-19) show no close of their own, and the Thanksgiving Friday's 07:30 CT re-open and 13:45 CT close match the shipped block.

### 2019

| trade date | kind | instant as printed | document | tier | derived from |
|---|---|---|---|---|---|
| 2019-01-01 | closed | `Closed for New Year's` | `2019-new-years-holiday-schedule-compact.xls @2018-01-07T04:13:43Z` | T1 | CME prints the closure on this date, so the session whose final close would have fallen here — the leg that opened the previous evening at 17:00 CT — is removed with it, and the crate's trade date is the operator's own event date. |
| 2019-01-21 | early close | `1200 CT / 1800 UTC` | `2019-holiday-calendars.zip#globex-trading-schedules/2019-martin-luther-king-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2019-02-18 | early close | `1200 CT / 1800 UTC` | `2019-holiday-calendars.zip#globex-trading-schedules/2019-presidents-day-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2019-04-19 | closed | `Closed for Good Friday` | `2019-holiday-calendars.zip#globex-trading-schedules/2019-good-friday-holiday-compact.xls @2021-01-26T09:48:37Z` | T1 | CME prints the closure on this date, so the session whose final close would have fallen here — the leg that opened the previous evening at 17:00 CT — is removed with it, and the crate's trade date is the operator's own event date. |
| 2019-05-27 | early close | `1200 CT / 1700 UTC` | `2019-holiday-calendars.zip#globex-trading-schedules/2019-memorial-day-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2019-07-03 | early close | `1215 CT / 1715 UTC` | `2019-holiday-calendars.zip#globex-trading-schedules/2019-4th-of-july-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | T1 | The cited sheet's `Bitcoin` line prints `12:15 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2019-07-04 | early close | `1200 CT / 1700 UTC` | `2019-holiday-calendars.zip#globex-trading-schedules/2019-4th-of-july-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2019-09-02 | early close | `1200 CT / 1700 UTC` | `2019-holiday-calendars.zip#globex-trading-schedules/2019-labor-day-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2019-11-28 | early close | `1200 CT / 1800 UTC` | `2019-holiday-calendars.zip#globex-trading-schedules/2019-thanksgiving-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2019-11-29 | early close | `1215 CT / 1815 UTC` | `2019-holiday-calendars.zip#globex-trading-schedules/2019-thanksgiving-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | T1 | The cited sheet's `Bitcoin` line prints `12:15 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2019-12-24 | early close | `1215 CT / 1815 UTC` | `2019-holiday-calendars.zip#globex-trading-schedules/2019-christmas-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | T1 | The cited sheet's `Bitcoin` line prints `12:15 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2019-12-25 | closed | `Closed for Christmas` | `2019-holiday-calendars.zip#globex-trading-schedules/2019-christmas-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | T1 | CME prints the closure on this date, so the session whose final close would have fallen here — the leg that opened the previous evening at 17:00 CT — is removed with it, and the crate's trade date is the operator's own event date. |

### 2020

| trade date | kind | instant as printed | document | tier | derived from |
|---|---|---|---|---|---|
| 2020-01-01 | closed | `Closed for New Year's` | `2019-holiday-calendars.zip#globex-trading-schedules/2019-new-years-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | T1 | CME prints the closure on this date, so the session whose final close would have fallen here — the leg that opened the previous evening at 17:00 CT — is removed with it, and the crate's trade date is the operator's own event date. |
| 2020-01-20 | early close | `1200 CT / 1800 UTC` | `2020-holiday-calendars.zip#2020-martin-luther-king-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2020-02-17 | early close | `1200 CT / 1800 UTC` | `2020-holiday-calendars.zip#2020-presidents-day-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2020-04-10 | closed | `Closed for Good Friday` | `2020-holiday-calendars.zip#2020-good-friday-holiday-compact.xls @2026-07-30T11:18:34Z` | T1 | CME prints the closure on this date, so the session whose final close would have fallen here — the leg that opened the previous evening at 17:00 CT — is removed with it, and the crate's trade date is the operator's own event date. |
| 2020-05-25 | early close | `1200 CT / 1700 UTC` | `2020-holiday-calendars.zip#2020-memorial-day-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2020-07-03 | early close | `1200 CT / 1700 UTC` | `2020-holiday-calendars.zip#2020-4th-of-july-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2020-09-07 | early close | `1200 CT / 1700 UTC` | `2020-holiday-calendars.zip#2020-labor-day-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2020-11-26 | early close | `1200 CT / 1800 UTC` | `2020-holiday-calendars.zip#2020-thanksgiving-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2020-11-27 | early close | `1215 CT / 1815 UTC` | `2020-holiday-calendars.zip#2020-thanksgiving-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | T1 | The cited sheet's `Bitcoin` line prints `12:15 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2020-12-24 | early close | `1215 CT / 1815 UTC` | `2020-holiday-calendars.zip#2020-christmas-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | T1 | The cited sheet's `Bitcoin` line prints `12:15 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2020-12-25 | closed | `Closed for Christmas` | `2020-holiday-calendars.zip#2020-christmas-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | T1 | CME prints the closure on this date, so the session whose final close would have fallen here — the leg that opened the previous evening at 17:00 CT — is removed with it, and the crate's trade date is the operator's own event date. |

### 2021

| trade date | kind | instant as printed | document | tier | derived from |
|---|---|---|---|---|---|
| 2021-01-01 | closed | `Closed for New Year's` | `2020-holiday-calendars.zip#2021-new-years-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | T1 | CME prints the closure on this date, so the session whose final close would have fallen here — the leg that opened the previous evening at 17:00 CT — is removed with it, and the crate's trade date is the operator's own event date. |
| 2021-01-18 | early close | `1200 CT / 1800 UTC` | `2021-holiday-calendars.zip#2021-mlk-day-schedule-compact.xls @2026-08-30T10:03:27Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2021-02-15 | early close | `1200 CT / 1800 UTC` | `2021-holiday-calendars.zip#2021-presidents-day-holiday-schedule-compact.xls @2026-08-30T10:03:27Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2021-04-02 | early close | `0815 CT / 1315 UTC` | `2021-holiday-calendars.zip#2021-good-friday-holiday-schedule-compact.xls @2026-08-30T10:03:27Z` | T1 | The cited sheet's `Bitcoin` line prints `08:15 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2021-05-31 | early close | `1200 CT / 1700 UTC` | `2021-holiday-calendars.zip#2021-memorial-day-holiday-schedule-compact.xls @2026-08-30T10:03:27Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2021-07-05 | early close | `1200 CT / 1700 UTC` | `2021-holiday-calendars.zip#2021-independence-day-holiday-schedule-compact.xls @2026-08-30T10:03:27Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2021-09-06 | early close | `1200 CT / 1700 UTC` | `2021-holiday-calendars.zip#2021-labor-day-holiday-schedule-compact.xls @2026-08-30T10:03:27Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2021-11-25 | early close | `1200 CT / 1800 UTC` | `2021-holiday-calendars.zip#2021-thanksgiving-holiday-schedule-compact.xls @2026-08-30T10:03:27Z` | T1 | The cited sheet's `Bitcoin` line prints `12:00 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2021-11-26 | early close | `1245 CT / 1845 UTC` | `2021-holiday-calendars.zip#2021-thanksgiving-holiday-schedule-compact.xls @2026-08-30T10:03:27Z` | T1 | The cited sheet's `Bitcoin` line prints `12:45 CT` as this date's own final close, so the leg that opened the previous evening at 17:00 CT is clipped there and the crate's trade date is the date that close falls on — the operator's event date. |
| 2021-12-24 | closed | `Closed for Christmas` | `2021-holiday-calendars.zip#2021-christmas-holiday-schedule-compact.xls @2026-08-30T10:03:27Z` | T1 | CME prints the closure on this date, so the session whose final close would have fallen here — the leg that opened the previous evening at 17:00 CT — is removed with it, and the crate's trade date is the operator's own event date. |

### 2028

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2028-01-17 | closed | — | `CME-SVC-2028-01-15` | T2 | service window; mirrors the family's 2027 shape |
| 2028-01-18 | replacement blocks | merged 24x7 span | `CME-SVC-2028-01-15` | T2 | service window; mirrors the family's 2027 shape |
| 2028-02-21 | closed | — | `CME-SVC-2028-02-18` | T2 | service window; mirrors the family's 2027 shape |
| 2028-02-22 | replacement blocks | merged 24x7 span | `CME-SVC-2028-02-18` | T2 | service window; mirrors the family's 2027 shape |
| 2028-04-14 | closed | — | `CME-SVC-2028-04-12` | T2 | service window; mirrors the family's 2027 shape |

Coverage adds the three captured 2028 split windows above; spans between them are unaudited and refuse as covered gaps, and dates after 2028-04-14 are not yet encoded (the service publishes ordinary sessions through 2028-05-05 in the May control window for the weekday products, while its Bitcoin line — the one 24x7 book in the capture — carries tradingDates through 2028-05-09).

- **2026-11-18 — New Year 2028 verified a non-event from the trading-hours
  service.** The archived captures of the New Year window (eventDates
  2027-12-31 .. 2028-01-02; captures 2026-09-13, 2026-10-06, 2026-11-11 and
  2026-11-14 UTC — the first two byte-identical, all four identical per
  product) print Bitcoin BF 8478's ordinary 24x7 weekend block: the Friday
  eventDate carries `16:00 closed` for CME trade date 2027-12-31 and then
  `16:01 preopen; 16:02 open` carrying CME trade date 2028-01-03, exactly the
  shape every ordinary Friday prints for the continuous block; the Saturday
  eventDate 2028-01-01 carries `02:00 closed; 03:45 preopen; 04:00 open` for
  trade date 2028-01-03, the ordinary Saturday maintenance window the family
  already models; the Sunday eventDate is empty. The stored live retrieval of
  the overlapping 2027-12-30 .. 2028-01-02 window (retrieved 2026-09-12)
  agrees event for event, and the trading-hours page capture of 2026-11-16
  states no session change either: its only 2028 mentions are the 2027
  settlement-notices row (`New Year's Eve | 31 December 2027 - 3 January
  2028`, a pointer at the settlement-times PDF) and the routine `2028 New
  Year's Day Notes` order-cycle clarification. No row ships: the holiday falls
  on Saturday 2028-01-01 and carries no session boundary the normal week does
  not already carry, and 2028-01-03 stays in the unaudited span before the
  first 2028 window. This window is a New Year case, not one of the
  Monday-holiday spans under the #116 residual above, and closes nothing
  there. Artifacts: research store
  `holidays/raw/cme-ny2028-resweep-2026-11-18/`.

### Documents

This era's rows cite the ids below — CME Group's own Globex holiday schedules, all at **T1**. The 2020 and 2021 sheets are members of their year's consolidated annual bundle; the 2019 sheets likewise, and 1-2 January 2019 come from the December-2018 supplement CME published before the bundle. Each id resolves to the URL the bytes were read at — an Internet Archive raw replay of CME's own file — with the capture time in UTC, the tier and the sha256. All of them resolve in the research store's `holidays/raw/cme-2019-2021/`, whose `INDEX.md` carries the byte counts and whose `shasum.txt` hashes every workbook. The next `### Documents` table in this file is the 2022-2024 era's.

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `2019-holiday-calendars.zip @2021-01-26T09:48:37Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20210126094837id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2019-holiday-calendars.zip> | archive capture 2021-01-26T09:48:37Z | T1 | `1e861e355238903b013c1288f4eb9e8026e6ddd5fc1001dfd2acdbfcc1832e05` |
| `2019-holiday-calendars.zip#globex-trading-schedules/2019-4th-of-july-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20210126094837id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2019-holiday-calendars.zip> | archive capture 2021-01-26T09:48:37Z | T1 | `8546b2a9e42c92a4bcf2d2e8209906f482467aeb549ed2a02eb95690954ddd16` |
| `2019-holiday-calendars.zip#globex-trading-schedules/2019-christmas-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20210126094837id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2019-holiday-calendars.zip> | archive capture 2021-01-26T09:48:37Z | T1 | `8ccc652c9e420f20000110bf9e6522ce5ab3a4ac1acd6cca465320da42409dfc` |
| `2019-holiday-calendars.zip#globex-trading-schedules/2019-good-friday-holiday-compact.xls @2021-01-26T09:48:37Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20210126094837id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2019-holiday-calendars.zip> | archive capture 2021-01-26T09:48:37Z | T1 | `cfaa08b30242010a65af781d3e485f72642a9ed55ecfe8fbad1aa9b3b20b7ad9` |
| `2019-holiday-calendars.zip#globex-trading-schedules/2019-labor-day-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20210126094837id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2019-holiday-calendars.zip> | archive capture 2021-01-26T09:48:37Z | T1 | `68b3ac93f8b9077bb82b561d8043c0661475de44f5e5b869b900faa33cadf758` |
| `2019-holiday-calendars.zip#globex-trading-schedules/2019-martin-luther-king-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20210126094837id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2019-holiday-calendars.zip> | archive capture 2021-01-26T09:48:37Z | T1 | `d439d73aa100a9e960a121cac158d2813dceb570f7af80f9cf163e17abedc42a` |
| `2019-holiday-calendars.zip#globex-trading-schedules/2019-memorial-day-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20210126094837id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2019-holiday-calendars.zip> | archive capture 2021-01-26T09:48:37Z | T1 | `4d55425087a171b10b37a634d9d95cba0ae863e4e2cba282599ef1016b404fbe` |
| `2019-holiday-calendars.zip#globex-trading-schedules/2019-new-years-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20210126094837id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2019-holiday-calendars.zip> | archive capture 2021-01-26T09:48:37Z | T1 | `6625c29097309fb5c209459438b0e868d88623a350324db9404430cf3f13d7fe` |
| `2019-holiday-calendars.zip#globex-trading-schedules/2019-presidents-day-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20210126094837id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2019-holiday-calendars.zip> | archive capture 2021-01-26T09:48:37Z | T1 | `cd6c895435ef2e7a14408ee74ab4fba140d462abefe00d2ee0333577253049c3` |
| `2019-holiday-calendars.zip#globex-trading-schedules/2019-thanksgiving-holiday-schedule-compact.xls @2021-01-26T09:48:37Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20210126094837id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2019-holiday-calendars.zip> | archive capture 2021-01-26T09:48:37Z | T1 | `99ea9b63ef7d756116312e0061275b1ee7cd50ac547a55f09098a4e58973cb31` |
| `2019-new-years-holiday-schedule-compact.xls @2018-01-07T04:13:43Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20180107041343id_/http://www.cmegroup.com/tools-information/holiday-calendar/files/2019-new-years-holiday-schedule-compact.xls> | archive capture 2018-01-07T04:13:43Z | T1 | `2684a5f1b3a9f65802f6911ca6089e2cb68c3cdf2520dfaf3cdcf3105328c188` |
| `2020-holiday-calendars.zip @2026-07-30T11:18:34Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260730111834id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2020-holiday-calendars.zip> | archive capture 2026-07-30T11:18:34Z | T1 | `5263a4a5e9076bc0e69c7cd0e3fd9f82dc4d80b66f1b56f14070f08c1d762b59` |
| `2020-holiday-calendars.zip#2020-4th-of-july-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260730111834id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2020-holiday-calendars.zip> | archive capture 2026-07-30T11:18:34Z | T1 | `05fee0fd5ec2e9d403ac32ad103612569c8f269299b4bfef931c50c311b8740a` |
| `2020-holiday-calendars.zip#2020-christmas-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260730111834id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2020-holiday-calendars.zip> | archive capture 2026-07-30T11:18:34Z | T1 | `d342b6b0a075591255b45b0dc58dfede5bf5cc28077aa8b362591b82224c24ae` |
| `2020-holiday-calendars.zip#2020-good-friday-holiday-compact.xls @2026-07-30T11:18:34Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260730111834id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2020-holiday-calendars.zip> | archive capture 2026-07-30T11:18:34Z | T1 | `aa0936e9278904f40bc23abba57c2c379207af49d0cb6971f07289010fe1745e` |
| `2020-holiday-calendars.zip#2020-labor-day-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260730111834id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2020-holiday-calendars.zip> | archive capture 2026-07-30T11:18:34Z | T1 | `85acc34db0b86dfe09824c3cfe2f4c7fb21f02ce8ad5593587afe7affa84221f` |
| `2020-holiday-calendars.zip#2020-martin-luther-king-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260730111834id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2020-holiday-calendars.zip> | archive capture 2026-07-30T11:18:34Z | T1 | `bacf30ad37e6843f7162a6457e17dec7e0024474e9b8e0d35f9ef12fc9671d25` |
| `2020-holiday-calendars.zip#2020-memorial-day-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260730111834id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2020-holiday-calendars.zip> | archive capture 2026-07-30T11:18:34Z | T1 | `f3052963d22aca969eefb81ff8996662fc1b0a17f0bfdf53e8df37b0af5ddc5b` |
| `2020-holiday-calendars.zip#2020-presidents-day-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260730111834id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2020-holiday-calendars.zip> | archive capture 2026-07-30T11:18:34Z | T1 | `a42697d72f03fdcc9229a17f99320418fd61a52ceb7bb82636c01cb8d818606d` |
| `2020-holiday-calendars.zip#2020-thanksgiving-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260730111834id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2020-holiday-calendars.zip> | archive capture 2026-07-30T11:18:34Z | T1 | `bcf6b5e616b91663abe532953d47dd85af9fb05e26cc4d9fe72329414ef598b4` |
| `2020-holiday-calendars.zip#2021-new-years-holiday-schedule-compact.xls @2026-07-30T11:18:34Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260730111834id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2020-holiday-calendars.zip> | archive capture 2026-07-30T11:18:34Z | T1 | `f7b782e1effb08ff84b75daf4a7d59e1cd7d64645c8504cf10d54af9d2199928` |
| `2021-holiday-calendars.zip @2026-08-30T10:03:27Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260830100327id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2021-holiday-calendars.zip> | archive capture 2026-08-30T10:03:27Z | T1 | `0ee0860a3a0e035eb9d079419aca3cafcc4256d296fa916647987c396dda8c59` |
| `2021-holiday-calendars.zip#2021-christmas-holiday-schedule-compact.xls @2026-08-30T10:03:27Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260830100327id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2021-holiday-calendars.zip> | archive capture 2026-08-30T10:03:27Z | T1 | `e80ee0b766f582091d04f04e1a79595c988848dec269e37d0045d7dc33a68235` |
| `2021-holiday-calendars.zip#2021-good-friday-holiday-schedule-compact.xls @2026-08-30T10:03:27Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260830100327id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2021-holiday-calendars.zip> | archive capture 2026-08-30T10:03:27Z | T1 | `2d54d45609bc774e61d65d92d9a3165372950999400dd5b102b7a9319c560356` |
| `2021-holiday-calendars.zip#2021-independence-day-holiday-schedule-compact.xls @2026-08-30T10:03:27Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260830100327id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2021-holiday-calendars.zip> | archive capture 2026-08-30T10:03:27Z | T1 | `6444dd5b3513a79c4bce6b9db0746c969e432a3c2cdb5bb918c80ad44bf8fe9b` |
| `2021-holiday-calendars.zip#2021-labor-day-holiday-schedule-compact.xls @2026-08-30T10:03:27Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260830100327id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2021-holiday-calendars.zip> | archive capture 2026-08-30T10:03:27Z | T1 | `613623b6d3bb4ac76120d284e198799e4eedf6870119449df762a613ab53888e` |
| `2021-holiday-calendars.zip#2021-memorial-day-holiday-schedule-compact.xls @2026-08-30T10:03:27Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260830100327id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2021-holiday-calendars.zip> | archive capture 2026-08-30T10:03:27Z | T1 | `75b06b120bd92f77aa85f8acaca2ec661e06dba98bb64f3863a8d24987475968` |
| `2021-holiday-calendars.zip#2021-mlk-day-schedule-compact.xls @2026-08-30T10:03:27Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260830100327id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2021-holiday-calendars.zip> | archive capture 2026-08-30T10:03:27Z | T1 | `83724afe5e7f073bf58d3fd0118269c92d7d1c0c8c18ff716fbebe5e51b7c64c` |
| `2021-holiday-calendars.zip#2021-presidents-day-holiday-schedule-compact.xls @2026-08-30T10:03:27Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260830100327id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2021-holiday-calendars.zip> | archive capture 2026-08-30T10:03:27Z | T1 | `7a8d5ce35c639998abf64723de2cc2d649dc015b1aa6cfc3bc326ab5cdfd0c4f` |
| `2021-holiday-calendars.zip#2021-thanksgiving-holiday-schedule-compact.xls @2026-08-30T10:03:27Z` | 2019-01-01 .. 2021-12-31 | <https://web.archive.org/web/20260830100327id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2021-holiday-calendars.zip> | archive capture 2026-08-30T10:03:27Z | T1 | `df6cdbc4c996109fe5a5829b5e8aaf622c20c6f16f1464dcdd9d5250c4163a47` |

### Gaps and residual risks, 2019-2021

**The 2019–2021 era.** The complete table carries 106 rows over seven windows: 2017-12-17..2018-12-31, 2019-01-01..2021-12-31, 2022-01-01..2024-12-31, 2025-01-01..2027-12-31, 2028-01-17..2028-01-18, 2028-02-21..2028-02-22 and 2028-04-13..2028-04-14. This era contributes 33 rows: 8 full closures, 25 early closes and no `Unsourced` rows, all at T1. The earlier audited launch-to-2018 window and the witnessed five-day queues are retained as described above.

**Juneteenth 2019, 2020 and 2021 — the three `Unsourced` markers deleted 2026-10-09 (UTC); the dates are audited normal.** CME published no Juneteenth schedule in any of the three years: each year's own consolidated bundle — `2019-holiday-calendars.zip @2021-01-26T09:48:37Z`, `2020-holiday-calendars.zip @2026-07-30T11:18:34Z` and `2021-holiday-calendars.zip @2026-08-30T10:03:27Z` — is CME's own account of every Globex holiday schedule it published that year and carries no Juneteenth sheet; the four archived `holiday-calendar.html` index pages name none either; and a fresh 2018-2027 prefix CDX enumeration (`raw/cme-2019-2021-fix/cdx/cdx-files-2018-2027.json`, 369 rows, 340 distinct filenames) finds no `juneteenth` filename before 2022. The wave that first swept these years shipped `Unsourced` markers on the ground that bundle silence cannot answer a date the operator later marks as a holiday, and the #224 review re-ran the channels and left the markers standing; the 2026-10-09 sourcing directive overturned that verdict: the operator's own consolidated enumeration of its published arrangements is an affirmative statement of which dates carry arrangements, Juneteenth first appears in CME's published set in 2022 (`2022-juneteenth-holiday-schedule.xls`), 2019 and 2020 predate the date's becoming a U.S. federal holiday entirely, and 2021-06-19 is a **Saturday** the operator's regular week already closes. Each date therefore audits normal inside its window and ships no row. Residual: an operator document stating that one of these dates carried an arrangement would re-open it as a schedule fix.

### 2022

| trade date | kind | instant as printed | document | tier | derived from |
|---|---|---|---|---|---|
| 2022-04-15 | closed | `"Globex Closed"` | `2022-good-friday-holiday-schedule.xls @2022-07-04T06:55:01Z` | T1 | CME prints no session on this date, so the trade date whose final close would have fallen here — the leg that opened the previous evening at 17:00 CT — is removed; the crate keys the venue-local date of the final close, which is the operator's own date here |
| 2022-11-25 | early close | `12:45` | `2022-thanksgiving-holiday-schedule.FINAL-20221122.xls @2022-11-22T06:08:01Z` | T1 | CME prints `12:45` as the final close of the session that opened the previous evening at 17:00 CT, so the row is an early close on the trade date the close falls on, which is the block's own date |
| 2022-12-26 | closed | `"Globex Closed"` | `2022-christmas-holiday-schedule.xls @2022-07-04T06:54:30Z` | T1 | CME prints no session on this date, so the trade date whose final close would have fallen here — the leg that opened the previous evening at 17:00 CT — is removed; the crate keys the venue-local date of the final close, which is the operator's own date here |

### 2023

| trade date | kind | instant as printed | document | tier | derived from |
|---|---|---|---|---|---|
| 2023-01-02 | closed | `"Globex Closed"` | `2023-new-years-holiday-schedule.xls @2022-07-04T06:55:01Z` | T1 | CME prints no session on this date, so the trade date whose final close would have fallen here — the leg that opened the previous evening at 17:00 CT — is removed; the crate keys the venue-local date of the final close, which is the operator's own date here |
| 2023-04-07 | early close | `10:15 CT` — `files/good-friday.pdf @2024-07-08T16:00:09Z` prints `10:00 (TAS CLOSE)` / `10:15 (CLOSED)` in the Friday column | `files/good-friday.pdf @2024-07-08T16:00:09Z` | T1 | the printed Friday final close 10:15 CT is earlier than the ordinary 16:00 CT close |
| 2023-11-24 | early close | `12:45` | `thanksgiving-day-2023.pdf @2023-12-03T20:59:29Z` | T1 | CME prints `12:45` as the final close of the session that opened the previous evening at 17:00 CT, so the row is an early close on the trade date the close falls on, which is the block's own date |
| 2023-12-25 | closed | `16:00 (PREOPEN)` / `17:00 (OPEN)` — the only clocks in this date's own entry are the evening re-open that carries the next trade date | `christmas-day-2023.pdf @2026-07-19T09:52:48Z` | T1 | CME prints no session on this date, so the trade date whose final close would have fallen here — the leg that opened the previous evening at 17:00 CT — is removed; the crate keys the venue-local date of the final close, which is the operator's own date here |

### 2024

| trade date | kind | instant as printed | document | tier | derived from |
|---|---|---|---|---|---|
| 2024-01-01 | closed | `16:00 (PREOPEN)` / `17:00 (OPEN)` — the only clocks in this date's own entry are the evening re-open that carries the next trade date | `new-years-day-2024.pdf @2026-08-11T16:57:16Z` | T1 | CME prints no session on this date, so the trade date whose final close would have fallen here — the leg that opened the previous evening at 17:00 CT — is removed; the crate keys the venue-local date of the final close, which is the operator's own date here |
| 2024-03-29 | closed | `events []` — the artifact's own empty event list for this date | `CME-SVC-2024-03-28` | T2 | CME prints no session on this date, so the trade date whose final close would have fallen here — the leg that opened the previous evening at 17:00 CT — is removed; the crate keys the venue-local date of the final close, which is the operator's own date here |
| 2024-11-29 | early close | `12:45` | `CME-SVC-2024-11-27` | T2 | CME prints `12:45` as the final close of the session that opened the previous evening at 17:00 CT, so the row is an early close on the trade date the close falls on, which is the block's own date |
| 2024-12-24 | early close | `12:45` | `CME-SVC-2024-12-24` | T2 | CME prints `12:45` as the final close of the session that opened the previous evening at 17:00 CT, so the row is an early close on the trade date the close falls on, which is the block's own date |
| 2024-12-25 | closed | `16:00 (PREOPEN)` / `17:00 (OPEN)` — the only clocks in this date's own entry are the evening re-open that carries the next trade date | `CME-SVC-2024-12-24` | T2 | CME prints no session on this date, so the trade date whose final close would have fallen here — the leg that opened the previous evening at 17:00 CT — is removed; the crate keys the venue-local date of the final close, which is the operator's own date here |

### Documents

This era's rows cite the ids below: CME Group's own published holiday schedules at **T1** (2022 per-asset-class workbooks, 2023 one-pagers, and the 2024 Good Friday and year-end service windows as archived), and responses of CME's own `trading-hours-by-product` service at **T2**. Each id resolves to the URL it was read at — an Internet Archive raw replay for a saved capture, the operator's own endpoint for a live retrieval — with the capture or retrieval time in UTC, the tier and the sha256. All fifteen artifacts resolve in the research store's `holidays/raw/cme-2022-2024/` and `holidays/raw/cme-2022-2024-fix/`, whose `INDEX.md` files carry the byte counts.

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `2022-good-friday-holiday-schedule.xls @2022-07-04T06:55:01Z` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20220704065501id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2022-good-friday-holiday-schedule.xls> | archive capture 2022-07-04T06:55:01Z | T1 | `a82936ab14d1b1f7041583123289c4de401c66ace4eea7e90fa9f60c1a3f3b7e` |
| `2022-thanksgiving-holiday-schedule.FINAL-20221122.xls @2022-11-22T06:08:01Z` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20221122060801id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2022-thanksgiving-holiday-schedule.xls> | archive capture 2022-11-22T06:08:01Z | T1 | `64341a65350de982a6a05760504132e173611151ae3164c6f9437509a406edcb` |
| `2022-christmas-holiday-schedule.xls @2022-07-04T06:54:30Z` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20220704065430id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2022-christmas-holiday-schedule.xls> | archive capture 2022-07-04T06:54:30Z | T1 | `2dd1d531514989845dcb6ce6d767db5dd3f956ac6777ab1cfe36d6843f3762e7` |
| `2023-new-years-holiday-schedule.xls @2022-07-04T06:55:01Z` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20220704065501id_/https://www.cmegroup.com/tools-information/holiday-calendar/files/2023-new-years-holiday-schedule.xls> | archive capture 2022-07-04T06:55:01Z | T1 | `eefafd1066f406edbe6167ddf8ad13c0697b124a337c0893ce5a5da200c783d3` |
| `CME-SVC-2023-01-15` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20240708161438id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2023-01-15&toEventDate=2023-01-17&isProtected&_t=1720455278636> | archive capture 2024-07-08T16:14:38Z | T2 | `507fd196a7654ddd916218b2aa24a146eeaca4e1f7cb7daded4e7a9c689cda82` |
| `files/presidents-day.pdf @2023-03-29T11:57:47Z` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20230329115747id_/https://www.cmegroup.com/files/presidents-day.pdf> | Wayback `id_` replay of capture `20230329115747`, retrieved 2026-09-29 UTC | T1 | `63c9f17b5dd285a522cccb6d75ac014f299d6a25defab6fd182e6ec7300d4a80` |
| `files/good-friday.pdf @2024-07-08T16:00:09Z` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20240708160009id_/https://www.cmegroup.com/files/good-friday.pdf> | Wayback `id_` replay of capture `20240708160009`, retrieved 2026-09-29 UTC | T1 | `7c598e4e4853335eec65283677349985aaac9fff8d95cb248510bc6fac981189` |
| `CME-SVC-2023-02-19` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20240708161438id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2023-02-19&toEventDate=2023-02-21&isProtected&_t=1720455278640> | archive capture 2024-07-08T16:14:38Z | T2 | `d063238a83e8cb84d4484a86b26cb1d976f1ccfdb91972eecc08dcc0cec49412` |
| `CME-SVC-2023-04-06` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20240708161438id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2023-04-06&toEventDate=2023-04-08&isProtected&_t=1720455278642> | archive capture 2024-07-08T16:14:38Z | T2 | `0543d5f6d2efd4aa6f4132ce9f5425b9ba9f64de08eccd677b78d6b43c6e9d4f` |
| `thanksgiving-day-2023.pdf @2023-12-03T20:59:29Z` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20231203205929id_/https://www.cmegroup.com/trading-hours/files/thanksgiving-day-2023.pdf> | archive capture 2023-12-03T20:59:29Z | T1 | `99e187b3f3899e1062d662e148d5978e0cd075b961e6fc79550d4393812307e8` |
| `christmas-day-2023.pdf @2026-07-19T09:52:48Z` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20260719095248id_/https://www.cmegroup.com/trading-hours/files/christmas-day-2023.pdf> | archive capture 2026-07-19T09:52:48Z | T1 | `edcde0fcf61d3414cee2a332453db861e0e2d7edf81d89a5f379c44b2e72d5cf` |
| `new-years-day-2024.pdf @2026-08-11T16:57:16Z` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20260811165716id_/https://www.cmegroup.com/trading-hours/files/new-years-day-2024.pdf> | archive capture 2026-08-11T16:57:16Z | T1 | `34e60f8c97623df30e00f0ad8e4eeda20b99001b6c35d64f735828fecec5b9b8` |
| `CME-SVC-2024-03-28` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20240708161439id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2024-03-28&toEventDate=2024-03-30&isProtected&_t=1720455278672> | archive capture 2024-07-08T16:14:39Z | T2 | `9b41709219e36f56296843fe589e362a7513e9a98132a682a1b956f2e40c593b` |
| `CME-SVC-2024-11-27` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20240708161439id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2024-11-27&toEventDate=2024-11-29&isProtected&_t=1720455278685> | archive capture 2024-07-08T16:14:39Z | T2 | `f6a15f26991d25f8c6821fa6c967d0e76b2ad3f775bed62a2a001ec2fd7e389a` |
| `CME-SVC-2024-12-24` | 2022-01-01 .. 2024-12-31 | <https://web.archive.org/web/20241220155340id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2024-12-24&toEventDate=2024-12-26&isProtected&_t=1734710019537> | archive capture 2024-12-20T15:53:40Z | T2 | `183c85160e31d53fde30c422048b8e778937d8866f3ea1c45e2dd570ea9db1c8` |

### Gaps and residual risks, 2022-2024

**2023-02-20 and 2023-04-07 — worked up 2026-10-09 (UTC) from the operator's own summary sheets; 2023-01-16 encoded 2026-10-15 (UTC) on market-data confirmation.** The #224 review's saved sheets — `files/presidents-day.pdf @2023-03-29T11:57:47Z` and `files/good-friday.pdf @2024-07-08T16:00:09Z`, the operator's own unsuffixed summary sheets on the `cmegroup.com/files/` channel, the same documents `globex_grains` and `globex_interest_rates` already read the two dates from — print every asset class, and for this family the sheets print CRYPTOCURRENCIES Monday `16:00 (PREOPEN) HALT` beside the ordinary `17:00 (OPEN)`, which is the family's own ordinary Monday close, so 2023-02-20 is audited normal and ships no row; and Friday `10:00 (TAS CLOSE)` / `10:15 (CLOSED)` — a 10:15 CT final close on 2023-04-07. The rows re-key to the sheets at T1. 2023-01-16 keeps its `Unsourced` marker, cited to the T2 capture `CME-SVC-2023-01-15`, the operator's own machine channel read as bytes, which returns an empty event list for its window, and every operator channel the #224 review enumerated for the date closes negative: the 2023 calendar page (captured on the day) routes the holiday's hours into the trading-hours service alone, whose archived event history begins between 2023-05-28 and 2023-11-22; the summary-sheet channel `cmegroup.com/files/<holiday>.pdf` that served Presidents Day and Good Friday has `mlk-day.pdf` only as archived 404s and no `martin-luther-king.pdf` captures; the advisories are CME Clearing memoranda stating no session hours; and only a compact MGEX/DME workbook exists under `holiday-calendar/files/`. The day after it is a second, unmodelled gap: 2023-01-17 may have lost its prior-evening leg the way 2024-01-02 and 2023-12-26 did, and no artifact this crate read states whether it did, so it ships no row and the family's ordinary week stands there. Closing condition for the marker: a CME holiday schedule for 2023 covering 2023-01-16 at T1, or a T2 window that carries its events. The 2026-10-09 (UTC) Common Crawl sweep closed the second archive: no collection queried holds a capture of the trading-hours service path, so no T2 window can exist (store `holidays/raw/cc-sweeps-2026-10-09.txt`). The 2026-10-10 (UTC) mirror sweep closed the remaining untried operator channels: `cmegroup.cn` — the operator's own Chinese domain, whose verbatim mirror would be T1 — has no holiday or trading-hours page anywhere in the archive (1 818 captures across 2022-12..2023-04, all product-class marketing pages), `cmegroup.fr` is a parked EuroDNS domain that has never carried CME content, the `cmegroup.com/education/*` and `/advisories/*` paths have zero captures in the window, and the one further archived service capture that queries a January 2023 event window (the `cleared`/`group` URL shape, captured 2026-07-19) answers HTTP 500 (store `holidays/raw/cme-2023-mlk-channel-b-negatives/`). The 2026-10-15 (UTC) enumeration sweep closed the hunt negative again, over whole Wayback directories rather than guessed names: the complete CDX listings of `cmegroup.com/trading-hours/files/*` (36 URLs), `cmegroup.com/files/*` (227) and `tools-information/holiday-calendar/files/*` across 2022-05..2024-03 (126) hold no Globex-hours MLK-2023 document under any filename — the 2023 one-pager series starts at `memorial-day-2023.pdf` — and the four MLK artifacts the old directory holds (the CME Clearing advisory, the OTC advisory, the settlement-times PDF and the compact MGEX/DME workbook) were each fetched and read, none stating a session hour; the operator's weekly Globex electronic-trading advisories of January 2023 (`20230109`, `20230116`, `20230123`) carry product launches and delistings and no holiday schedule; and no content capture of `holiday-calendar.html` exists between 2022-11-23 — the page then still printing the 2022 table under the operator's finalize-two-weeks-prior note — and the 2023-01-16 transition-day capture (store `holidays/raw/cme-2023-mlk-resweep-2026-10-15/`). **Encoded 2026-10-15 (UTC) under the maintainer's direction:** the marker is closed on market-data confirmation — the family's session witnessed to run its ordinary Monday to the 16:00:00 CT close and reopen at 17:00:00 CT — so the `Unsourced` row is removed and the date is audited normal, the module comment citing `MARKET-DATA`, an id deliberately unresolved in the research store because the confirming artifact is retained privately; the negative-control history above stands. The 2023-01-17 gap is confirmed with it: the Monday 17:00 CT re-open ran and the Tuesday closed at its regular 16:00 CT, so 2023-01-17 ships no row and is audited normal.

**The 2024-04-01 re-open.** The Good Friday window `CME-SVC-2024-03-28` ends at 2024-03-30 and prints empty event lists for both 2024-03-29 and 2024-03-30, so CME published nothing this crate read for the Sunday 2024-03-31 evening leg that would carry trade date 2024-04-01. Inside a contiguous window silence would read as audited normal, so 2024-04-01 ships **no row** and is a declared gap rather than an audited one. Closing condition: a CME service response covering 2024-03-31, or a T1 statement of that Sunday's re-open. For `globex_grains` the same silence is what withholds a possible late open on 2024-04-01.

**Normal-week notes that ship no row.** Where a printed token falls outside the family's ordinary week but moves no boundary a scalar holiday row can state, the date ships nothing and the token is recorded here: the 2022 New Year's workbooks print the `Nikkei/TOPIX BTIC` `Close 00:00` on 2022-01-01, a BTIC close for the next trade date; the 2023 and 2024 Independence Day and New Year grain entries print the next trade date's `06:00 (PREOPEN)`, which is the no-evening-leg marker the six `globex_grains` late opens are read from — those rows are in that family's own table and evidence file and this family has none; and the 2024-12-31 grain entry points at `2025-01-02 06:00 preopen`, outside this window, so no row ships and the 2025-2027 table must state that trade date.

### 2025

Trade dates 2025-01-01 .. 2025-12-31 fall entirely in the five-day
17:00–16:00 CT era, which closes over the weekend, so a `closed` row removes the
complete trading day including the session that opened the previous evening.

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2025-01-01 | closed | `16:00 preopen; 17:00 open` — CT; no final close on this date | `CME-SVC-2024-12-31` | T2 | eventDate 2025-01-01, CME trade date 2025-01-02; eventDate 2024-12-31 prints `16:00 closed` for trade date 2024-12-31 with no evening re-open |
| 2025-01-21 | replacement blocks | `16:00 preopen; 17:00 open` on 2025-01-19 and again on 2025-01-20, then `16:00 closed` on 2025-01-21 — CT | `CME-SVC-2025-01-19` | T2 | eventDate 2025-01-19 and eventDate 2025-01-20 each print their own `16:00 preopen` and `17:00 open` with CME trade date 2025-01-21, and eventDate 2025-01-21 prints `16:00 closed` for 2025-01-21; the holiday 2025-01-20 has no final close of its own, so the whole span from the Sunday 17:00 CT open through the Tuesday 16:00 CT close is this trade date |
| 2025-02-18 | replacement blocks | `16:00 preopen; 17:00 open` on 2025-02-16 and again on 2025-02-17, then `16:00 closed` on 2025-02-18 — CT | `CME-SVC-2025-02-16` | T2 | eventDate 2025-02-16 and eventDate 2025-02-17 each print their own `16:00 preopen` and `17:00 open` with CME trade date 2025-02-18, and eventDate 2025-02-18 prints `16:00 closed` for 2025-02-18; the holiday 2025-02-17 has no final close of its own, so the span from the Sunday 17:00 CT open through the Tuesday 16:00 CT close is this trade date |
| 2025-04-18 | closed | `no events published` | `CME-SVC-2025-04-17` | T2 | eventDate 2025-04-18; eventDate 2025-04-17 prints `16:00 closed` for trade date 2025-04-17 with no evening re-open |
| 2025-05-27 | replacement blocks | `16:00 preopen; 17:00 open` on 2025-05-25 and again on 2025-05-26, then `16:00 closed` on 2025-05-27 — CT | `CME-SVC-2025-05-25` | T2 | eventDate 2025-05-25 and eventDate 2025-05-26 each print their own `16:00 preopen` and `17:00 open` with CME trade date 2025-05-27, and eventDate 2025-05-27 prints `16:00 closed` for 2025-05-27; the holiday 2025-05-26 has no final close of its own, so the span from the Sunday 17:00 CT open through the Tuesday 16:00 CT close is this trade date |
| 2025-06-20 | replacement blocks | `16:45 preopen; 17:00 open` on 2025-06-18, `16:00 preopen; 17:00 open` on 2025-06-19, then `16:00 closed` on 2025-06-20 — CT | `CME-SVC-2025-06-18` | T2 | eventDate 2025-06-18 prints `16:00 closed` for trade date 2025-06-18 and then its own `16:45 preopen` and `17:00 open` for CME trade date 2025-06-20; eventDate 2025-06-19 prints `16:00 preopen` and `17:00 open` for 2025-06-20, and eventDate 2025-06-20 prints `16:00 closed` for 2025-06-20. The holiday 2025-06-19 has no final close of its own, so the span opens on the Wednesday evening, whose queue is the family's ordinary weekday 16:45 CT |
| 2025-07-04 | early close | `12:00 closed` — 12:00 CT | `CME-SVC-2025-07-03` | T2 | eventDate 2025-07-04, CME trade date 2025-07-04 |
| 2025-09-02 | replacement blocks | `16:00 preopen; 17:00 open` on 2025-08-31 and again on 2025-09-01, then `16:00 closed` on 2025-09-02 — CT | `CME-SVC-2025-08-31` | T2 | eventDate 2025-08-31 and eventDate 2025-09-01 each print their own `16:00 preopen` and `17:00 open` with CME trade date 2025-09-02, and eventDate 2025-09-02 prints `16:00 closed` for 2025-09-02; the holiday 2025-09-01 has no final close of its own, so the span from the Sunday 17:00 CT open through the Tuesday 16:00 CT close is this trade date |
| 2025-11-28 | replacement blocks | `16:45 preopen; 17:00 open` on 2025-11-26, `16:00 preopen; 17:00 open` on 2025-11-27, then `07:00 preopen; 07:30 open; 13:45 closed` on 2025-11-28 — CT | `CME-SVC-2025-11-26` | T2 | eventDate 2025-11-26 prints `16:00 closed` for trade date 2025-11-26 and then its own `16:45 preopen` and `17:00 open` for CME trade date 2025-11-28; eventDate 2025-11-27 prints `16:00 preopen` and `17:00 open` for 2025-11-28; eventDate 2025-11-28 prints `07:00 preopen`, `07:30 open` and `13:45 closed`, all for 2025-11-28. The Thursday holiday publishes no final close, and the finalised publication adds the 07:00-07:30 CT pause the pre-holiday capture lacks |
| 2025-11-29 | closed | `no events published` | `CME-SVC-2025-11-26-SAT` | T2 | eventDate 2025-11-29; the Saturday-extended window publishes an empty schedule for all ten products, and CME's 2025 Globex table states the period as "27 - 29 November 2025" |
| 2025-12-24 | early close | `12:45 closed` — 12:45 CT, no evening re-open | `CME-SVC-2025-12-24` | T2 | eventDate 2025-12-24, CME trade date 2025-12-24 |
| 2025-12-25 | closed | `16:00 preopen; 17:00 open` — CT; no final close on this date | `CME-SVC-2025-12-24` | T2 | eventDate 2025-12-25, CME trade date 2025-12-26 |

**Interpretive steps, 2025.**

- Saturday 2025-11-29 is a sourced closure — the live service publishes a
  2025-11-29 schedule for all ten headline products and every one of them is
  empty — and it ships a `closed` row even though the five-day week has no
  Saturday trade date for it to remove. One audited operator closure ships in
  every family that routes to the venue, so the D17 venue intersection is
  computed from one uniform input rather than from eight family judgements.
- The six Monday and Thursday holidays 2025-01-20, 2025-02-17, 2025-05-26,
  2025-06-19, 2025-09-01 and 2025-11-27 carry `modified` `[N3]` records: they key
  **no row of their own**, and the span each merges ships as the
  `ReplacementBlocks` row on the following business day — 2025-01-21,
  2025-02-18, 2025-05-27, 2025-06-20, 2025-09-02 and 2025-11-28 — which is the
  trade date every one of the operator's own events on that span prints. See the
  trade-date merge below.
- Columbus Day and Veterans Day appear nowhere in CME's Globex holiday list;
  Globex trades a normal session on both. Inside the coverage window they
  therefore read as normal, which is a statement, not an omission.
- 2025-04-17, 2025-07-03 and 2025-12-31 carry `modified` `[N6]` records — a
  normal 16:00 CT final close with no evening re-open. The missing leg is
  deleted by the neighbouring `closed` row, so no row of their own.

**The trade-date merge, 2025.** On the six holidays above CME printed a 16:00 CT
*pre-open* where a normal day prints a 16:00 CT final close, with every event
carrying the following business date. No `[N6]` predecessor exists on the
preceding evening, so the previous 17:00 CT open was normal: matching ran from
that open through to 16:00 CT, the queue moved to 16:00 CT, and matching resumed
at 17:00 CT — and what changed is the trade-date label the operator attached to
the whole span. The nine trade dates that own such a span are read from the
events themselves, never inferred: the crate's row is keyed to the date CME
prints beside the events, and the holiday's own date keeps no row because the
operator gives it no final close and therefore no trade date. On 2025-11-28 the
finalised publication `CME-SVC-2025-11-26` adds a `07:00 preopen; 07:30 open`
pause ahead of the 13:45 CT close, so that day ships six blocks: the `-1` leg
ends at 07:00 CT, the 07:00-07:30 CT queue matches nothing, and the final leg
runs 07:30-13:45 CT.

**Gaps, 2025.**

- **Order entry — the days that still carry no block row.** On the full-closure
  dates the pre-open starts at 16:00 CT rather than the normal 16:45 CT. The six
  merged spans above now state their own 16:00 CT queues as `order_entry`
  blocks; what remains unstated is that deviation on the closure dates
  2025-01-01, 2025-04-18, 2025-07-04, 2025-12-24 and 2025-12-25, whose rows are
  scalar. It changes no `is_open` answer, and the family's five-day Pre-Open
  onset is undated in the normal week in any case — a disclosed residual since
  the 2026-10-04 convention (#123). Closing condition: a
  block row on the affected trade date, or an order-entry boundary on
  `DayPolicy`.
- **Residual risk — the pre-finalisation captures.** 2025-01-01, 2025-01-20,
  2025-02-17, 2025-04-18, 2025-05-26, 2025-06-19, 2025-07-04 and 2025-09-01 rest
  on the single archive capture 2024-12-20T15:53:40Z of the service, which is a
  pre-holiday publication; all eight of those windows now key or bound a row —
  2025-01-01, 2025-04-18 and 2025-07-04 ship rows of their own, and the five
  merged dates 2025-01-21, 2025-02-18, 2025-05-27, 2025-06-20 and 2025-09-02
  ship the spans their holidays merge into — so the risk is live rather than
  historical. CME states on the same page that the schedule is subject to change
  and is usually finalised about two weeks before. The service no longer answers
  for those windows — re-probed 2026-09-12, they fall past its retention edge
  and return the products with empty schedules. Closing condition: any later
  archived call of the service over those windows, or a CME notice restating the
  finalised Globex hours. 2025-11-27/28 and 2025-12-24/25 are **not** exposed to
  this: both rest on post-holiday captures, and 2025-11-28's own six-block day
  comes from the finalised `CME-SVC-2025-11-26` capture of 2026-01-29.
- **Tier.** No T1 per-asset-class rendering of these hours exists. The operator
  page renders the table client-side from this same service, so the archived
  HTML carries no rows.

### 2026

Trade dates through 2026-05-25 are the five-day era; from trade date 2026-05-30
the family is 24/7 and assigns a block to the following open business date, so
from 2026-06-19 onward a `closed` row deletes no trading — it makes that roll
skip the date.

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2026-01-01 | closed | `16:00 preopen; 17:00 open` — CT; no final close on this date | `CME-SVC-2025-12-31` | T2 | eventDate 2026-01-01, CME trade date 2026-01-02; eventDate 2025-12-31 prints `16:00 closed` for trade date 2025-12-31 with no evening re-open |
| 2026-01-20 | replacement blocks | `16:00 preopen; 17:00 open` on 2026-01-18 and again on 2026-01-19, then `16:00 closed` on 2026-01-20 — CT | `CME-SVC-2026-01-18` | T2 | eventDate 2026-01-18 and eventDate 2026-01-19 each print their own `16:00 preopen` and `17:00 open` with CME trade date 2026-01-20, and eventDate 2026-01-20 prints `16:00 closed` for 2026-01-20; the holiday 2026-01-19 has no final close of its own, so the span from the Sunday 17:00 CT open through the Tuesday 16:00 CT close is this trade date |
| 2026-02-17 | replacement blocks | `16:00 preopen; 17:00 open` on 2026-02-15 and again on 2026-02-16, then `16:00 closed` on 2026-02-17 — CT | `CME-SVC-2026-02-15` | T2 | eventDate 2026-02-15 and eventDate 2026-02-16 each print their own `16:00 preopen` and `17:00 open` with CME trade date 2026-02-17, and eventDate 2026-02-17 prints `16:00 closed` for 2026-02-17; the holiday 2026-02-16 has no final close of its own, so the span from the Sunday 17:00 CT open through the Tuesday 16:00 CT close is this trade date |
| 2026-04-03 | early close | `10:15 closed` — 10:15 CT | `CME-SVC-2026-04-01` | T2 | eventDate 2026-04-03, CME trade date 2026-04-03 |
| 2026-05-26 | replacement blocks | `16:00 preopen; 17:00 open` on 2026-05-24 and again on 2026-05-25, then `16:00 closed` on 2026-05-26 — CT | `CME-SVC-2026-05-24` | T2 | eventDate 2026-05-24 and eventDate 2026-05-25 each print their own `16:00 preopen` and `17:00 open` with CME trade date 2026-05-26, and eventDate 2026-05-26 prints `16:00 closed` for 2026-05-26; the holiday 2026-05-25 has no final close of its own, so the span from the Sunday 17:00 CT open through the Tuesday 16:00 CT close is this trade date |
| 2026-06-19 | closed | `16:00 closed /TD 2026-06-22; 16:01 preopen /TD 2026-06-22; 16:02 open /TD 2026-06-22` — CT | `CME-SVC-2026-06-18` | T2 | eventDate 2026-06-19, CME trade date 2026-06-22 |
| 2026-07-03 | closed | `16:00 closed /TD 2026-07-06; 16:01 preopen /TD 2026-07-06; 16:02 open /TD 2026-07-06` — CT | `CME-SVC-2026-07-03` | T2 | eventDate 2026-07-03, CME trade date 2026-07-06 |
| 2026-09-07 | closed | `16:01 preopen; 16:02 open` — CT; the 16:00 CT final close is omitted | `CME-SVC-2026-09-06` | T2 | eventDate 2026-09-07, CME trade date 2026-09-08 |
| 2026-09-08 | replacement blocks | `16:01 preopen; 16:02 open` on 2026-09-07, then `16:00 closed` on 2026-09-08 — CT; the pre-holiday Friday's `16:01 preopen; 16:02 open` and the Saturday's `02:00 closed; 03:45 preopen; 04:00 open` are the ordinary 24/7 grid this trade date's day opens with | `CME-SVC-2026-09-06` | T2 | eventDate 2026-09-06 prints no events, eventDate 2026-09-07 prints only `16:01 preopen` and `16:02 open` and eventDate 2026-09-08 prints `16:00 closed`, all three carrying CME trade date 2026-09-08; no event anywhere carries trade date 2026-09-07, so the span from the pre-holiday Friday 16:02 CT open through the Tuesday 16:00 CT close is this trade date |
| 2026-10-05 | replacement blocks | Friday `16:01 preopen; 16:02 open`; Saturday 2026-10-03 `02:00 closed; 04:45 preopen; 05:00 open`; Monday `16:00 closed` — CT | `CME-SVC-2026-10-02` | T2 | Full Friday-to-Monday service window; every event after Friday's own close through Monday's final close carries CME trade date 2026-10-05 |
| 2026-10-26 | replacement blocks | Friday `16:01 preopen; 16:02 open`; Saturday 2026-10-24 `02:00 closed; 15:15 preopen; 15:30 open`; Monday `16:00 closed` — CT | `CME-SVC-2026-10-23` | T2 | Full Friday-to-Monday service window; every event after Friday's own close through Monday's final close carries CME trade date 2026-10-26 |
| 2026-11-02 | replacement blocks | Friday `16:01 preopen; 16:02 open`; Saturday 2026-10-31 `02:00 closed; 04:45 preopen; 05:00 open`; Monday `16:00 closed` — CT | `CME-SVC-2026-10-30` | T2 | Full Friday-to-Monday service window; every event after Friday's own close through Monday's final close carries CME trade date 2026-11-02 |
| 2026-11-26 | closed | `16:01 preopen; 16:02 open` — CT; the 16:00 CT final close is omitted | `CME-SVC-2026-11-25` | T2 | eventDate 2026-11-26, CME trade date 2026-11-27; `CME-TRADING-HOURS-PAGE` prints the same two-event Thanksgiving shape for the asset class |
| 2026-11-27 | replacement blocks | `16:00 closed` on 2026-11-25 carrying this trade date, then `16:01 preopen; 16:02 open` on 2026-11-25, `16:01 preopen; 16:02 open` again on 2026-11-26 with no `16:00 closed`, and `16:00 closed` on 2026-11-27 — CT | `CME-SVC-2026-11-25` | T2 | eventDate 2026-11-25 prints `16:00 closed` for 2026-11-25 and then its own `16:01 preopen; 16:02 open` for CME trade date 2026-11-27; eventDate 2026-11-26 prints `16:01 preopen; 16:02 open` for 2026-11-27, and eventDate 2026-11-27 prints `16:00 closed` for 2026-11-27; the holiday 2026-11-26 has no final close of its own, so the span from the Wednesday 16:02 CT open through the Friday 16:00 CT close is this trade date |
| 2026-12-14 | replacement blocks | Friday 16:01 preopen and 16:02 open. Saturday 2026-12-12 02:00 closed, 07:45 preopen and 08:00 open. Monday 16:00 closed. All times CT. | `CME-SVC-2026-12-11` | T2 | Product 8478 assigns every event after Friday's close through Monday's final close to 2026-12-14. |
| 2026-12-25 | closed | `16:00 closed /TD 2026-12-28; 16:01 preopen /TD 2026-12-28; 16:02 open /TD 2026-12-28` — CT | `CME-SVC-2026-12-24` | T2 | eventDate 2026-12-25, CME trade date 2026-12-28 |

**Interpretive steps, 2026.**

- The reference week 2026-10-18 .. 2026-10-24, pulled from the same service, is
  what "normal" means here: an ordinary Friday prints
  `16:00 closed /TD 2026-10-23; 16:01 preopen /TD 2026-10-26; 16:02 open /TD 2026-10-26`.
  On the six 24/7-era holiday Fridays the 16:00 CT close instead carries the
  following Monday, which is how the holiday's own trade date is known to be
  absent even though the event times are unchanged.
- 2026-06-17 and 2026-07-02 are `normal` and `modified` `[N18]` respectively:
  both settle their own trade date and only the re-open rolls, so neither keys a
  row. The roll they describe is produced by the 2026-06-19 and 2026-07-03
  `closed` rows.
- The Saturday sessions CME publishes on 2026-06-20 and 2026-07-04
  — `05:00 open; 17:00 closed` for trade date the following Monday — belong to
  the 24-hour *non*-cryptocurrency groups. Cryptocurrency trades its ordinary
  24/7 Saturday grid on both, so neither is a row or a gap for this family.
- 2026-11-27 and 2026-12-24, early closes for most other families, carry no
  cryptocurrency record: the 24/7 grid runs normally on both.

**Gaps, 2026.**

- **Pre-Open served as executable — corrected 2026-09-26 UTC; no longer a gap.**
  Until this change the crate carried both Pre-Open queues (weekday 16:01-16:02 CT,
  Saturday 03:45-04:00 CT) in `extended`, so `is_open` answered true and
  `session_state` answered `OpenExtended` for 60 seconds every day and 15 minutes
  every Saturday in windows this file's own vocabulary calls *"Order Entry,
  modification, and cancel are allowed. **No order matching.**"* The narrative above
  already stated the correct geometry — matching maintenance 16:00-16:02 CT with the
  Pre-Open from 16:01 — so the code was the outlier, not the sources. Both queues are
  now `order_entry` rules, matching resumes at the 16:02 and 04:00 `open`s, and the
  `ECBTC` profile reads the same two queues the same way. The corrected queues were
  *refused* rather than served until 2026-09-26 UTC, while the `#93` declaration
  stood; with it discharged they are served, and the dates before 2026-05-29 were
  withheld by the five-day era's own Pre-Open declaration until that too retired
  (#123, 2026-10-04) — they now answer from the queue-absent grid the residual
  records.
- **Order entry — the day that still carries no block row**, as 2025:
  2026-01-01. The three merged spans 2026-01-20, 2026-02-17 and 2026-05-26 state
  their own 16:00 CT queues as `order_entry` blocks, so the deviation is stated
  for them.
- **Executable hours — the 60-second maintenance minute: corrected 2026-09-26 UTC;
  no longer a gap.** On the 24/7-era Monday and Thursday holidays 2026-09-07 and
  2026-11-26 CME omits the 16:00 CT final close outright, so its ordinary
  16:00–16:02 CT maintenance window is absent that day. Until this change the
  crate's normal week kept a 16:00–16:02 CT non-matching window — the
  16:01–16:02 CT order-entry queue sits inside it — so `is_open` answered false
  for the 16:00–16:01 CT minute the operator published as continuous. Both dates
  now carry a `replacement blocks` row on the trade date their merged span
  carries (2026-09-08 and 2026-11-27), which states the complete day including
  that minute; the `N10` note above records the shape and its residual risk. The
  Friday holidays were never affected — there the 16:00 CT close *is* printed.
- **Tier**, as 2025.

**The trade-date merge, 2026.** The three five-day-era holidays 2026-01-19,
2026-02-16 and 2026-05-25 merge exactly as the six 2025 dates do, and the spans
they merge ship as the rows 2026-01-20, 2026-02-17 and 2026-05-26 — the trade
dates the operator's own events print. From trade date 2026-05-30 the family is
24/7 and the mechanism changes: see the interpretive steps above.

### 2027

The whole year is the 24/7 era.

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2027-01-01 | closed | `16:00 closed /TD 2027-01-04; 16:01 preopen /TD 2027-01-04; 16:02 open /TD 2027-01-04` — CT | `CME-SVC-2026-12-31` | T2 | eventDate 2027-01-01, CME trade date 2027-01-04 |
| 2027-01-18 | closed | `16:01 preopen; 16:02 open` — CT; the 16:00 CT final close is omitted | `CME-SVC-2027-01-17` | T2 | eventDate 2027-01-18, CME trade date 2027-01-19 |
| 2027-01-19 | replacement blocks | `16:01 preopen; 16:02 open` on 2027-01-18, then `16:00 closed` on 2027-01-19 — CT; the pre-holiday Friday's `16:01 preopen; 16:02 open` and the Saturday's `02:00 closed; 03:45 preopen; 04:00 open` are the ordinary 24/7 grid this trade date's day opens with | `CME-SVC-2027-01-17` | T2 | eventDate 2027-01-17 prints no events, eventDate 2027-01-18 prints only `16:01 preopen` and `16:02 open` and eventDate 2027-01-19 prints `16:00 closed`, all three carrying CME trade date 2027-01-19; as 2026-09-08 |
| 2027-02-15 | closed | `16:01 preopen; 16:02 open` — CT; the 16:00 CT final close is omitted | `CME-SVC-2027-02-14` | T2 | eventDate 2027-02-15, CME trade date 2027-02-16 |
| 2027-02-16 | replacement blocks | `16:01 preopen; 16:02 open` on 2027-02-15, then `16:00 closed` on 2027-02-16 — CT; the pre-holiday Friday's `16:01 preopen; 16:02 open` and the Saturday's `02:00 closed; 03:45 preopen; 04:00 open` are the ordinary 24/7 grid this trade date's day opens with | `CME-SVC-2027-02-14` | T2 | eventDate 2027-02-14 prints no events, eventDate 2027-02-15 prints only `16:01 preopen` and `16:02 open` and eventDate 2027-02-16 prints `16:00 closed`, all three carrying CME trade date 2027-02-16; as 2026-09-08 |
| 2027-03-26 | closed | `16:00 closed /TD 2027-03-29; 16:01 preopen /TD 2027-03-29; 16:02 open /TD 2027-03-29` — CT | `CME-SVC-2027-03-25` | T2 | eventDate 2027-03-26, CME trade date 2027-03-29 |
| 2027-05-31 | closed | `16:01 preopen; 16:02 open` — CT; the 16:00 CT final close is omitted | `CME-SVC-2027-05-30` | T2 | eventDate 2027-05-31, CME trade date 2027-06-01 |
| 2027-06-01 | replacement blocks | `16:01 preopen; 16:02 open` on 2027-05-31, then `16:00 closed` on 2027-06-01 — CT; the pre-holiday Friday's `16:01 preopen; 16:02 open` and the Saturday's `02:00 closed; 03:45 preopen; 04:00 open` are the ordinary 24/7 grid this trade date's day opens with | `CME-SVC-2027-05-30` | T2 | eventDate 2027-05-30 prints no events, eventDate 2027-05-31 prints only `16:01 preopen` and `16:02 open` and eventDate 2027-06-01 prints `16:00 closed`, all three carrying CME trade date 2027-06-01; as 2026-09-08 |
| 2027-06-18 | closed | `16:00 closed /TD 2027-06-21; 16:01 preopen /TD 2027-06-21; 16:02 open /TD 2027-06-21` — CT | `CME-SVC-2027-06-17` | T2 | eventDate 2027-06-18, CME trade date 2027-06-21 |
| 2027-07-05 | closed | `16:01 preopen; 16:02 open` — CT; the 16:00 CT final close is omitted | `CME-SVC-2027-07-04` | T2 | eventDate 2027-07-05, CME trade date 2027-07-06 |
| 2027-07-06 | replacement blocks | `16:01 preopen; 16:02 open` on 2027-07-05, then `16:00 closed` on 2027-07-06 — CT; the pre-holiday Friday's `16:01 preopen; 16:02 open` and the Saturday's `02:00 closed; 03:45 preopen; 04:00 open` are the ordinary 24/7 grid this trade date's day opens with | `CME-SVC-2027-07-04` | T2 | eventDate 2027-07-04 prints no events, eventDate 2027-07-05 prints only `16:01 preopen` and `16:02 open` and eventDate 2027-07-06 prints `16:00 closed`, all three carrying CME trade date 2027-07-06; as 2026-09-08 |
| 2027-09-06 | closed | `16:01 preopen; 16:02 open` — CT; the 16:00 CT final close is omitted | `CME-SVC-2027-09-05` | T2 | eventDate 2027-09-06, CME trade date 2027-09-07 |
| 2027-09-07 | replacement blocks | `16:01 preopen; 16:02 open` on 2027-09-06, then `16:00 closed` on 2027-09-07 — CT; the pre-holiday Friday's `16:01 preopen; 16:02 open` and the Saturday's `02:00 closed; 03:45 preopen; 04:00 open` are the ordinary 24/7 grid this trade date's day opens with | `CME-SVC-2027-09-05` | T2 | eventDate 2027-09-05 prints no events, eventDate 2027-09-06 prints only `16:01 preopen` and `16:02 open` and eventDate 2027-09-07 prints `16:00 closed`, all three carrying CME trade date 2027-09-07; as 2026-09-08 |
| 2027-11-25 | closed | `16:01 preopen; 16:02 open` — CT; the 16:00 CT final close is omitted | `CME-SVC-2027-11-24` | T2 | eventDate 2027-11-25, CME trade date 2027-11-26 |
| 2027-11-26 | replacement blocks | `16:00 closed` on 2027-11-24 carrying this trade date, then `16:01 preopen; 16:02 open` on 2027-11-24, `16:01 preopen; 16:02 open` again on 2027-11-25 with no `16:00 closed`, and `16:00 closed` on 2027-11-26 — CT | `CME-SVC-2027-11-24` | T2 | eventDate 2027-11-24 prints `16:00 closed` for 2027-11-24 and then its own `16:01 preopen; 16:02 open` for CME trade date 2027-11-26; eventDate 2027-11-25 prints `16:01 preopen; 16:02 open` for 2027-11-26, and eventDate 2027-11-26 prints `16:00 closed` for 2027-11-26; as 2026-11-27 |
| 2027-12-24 | closed | `16:00 closed /TD 2027-12-23; 16:01 preopen /TD 2027-12-27; 16:02 open /TD 2027-12-27` — CT, on eventDate 2027-12-23 | `CME-SVC-2027-12-22` | T2 | eventDate 2027-12-23, CME trade date 2027-12-27 — the re-open skips 2027-12-24; the same document prints `no events published` for eventDate 2027-12-24 for the nine other product groups, while the cryptocurrency record for the date itself is the `N19` shape quoted beside `N18` above, all three of its events carrying CME trade date 2027-12-27 |

**Interpretive steps, 2027.**

- CME's own 2027 Christmas holiday date is Thursday 2027-12-23, with Globex shut
  on Friday 2027-12-24 and 25 December falling on a Saturday. Cryptocurrency
  settles its own trade date on 2027-12-23 — `16:00 closed /TD 2027-12-23` — so
  that date keys **no** row. The row is 2027-12-24, and it is keyed from the
  trade date the 16:01/16:02 re-open carries: 2027-12-27, skipping the Friday.
  This is the one row in the table whose *only* evidence is the trade date
  printed beside a neighbouring day's events, which is precisely what the
  trade-date key is for.
- 2028-01-01 is a Saturday and prints the ordinary 24/7 Saturday grid
  `02:00 closed; 03:45 preopen; 04:00 open` for trade date 2028-01-03. It is
  outside the coverage window and is not a row.
- 2027-12-31 carries no cryptocurrency record: the 24/7 grid runs normally.

**Gaps, 2027.**

- **Executable hours — the 60-second maintenance minute: corrected 2026-09-26 UTC;
  no longer a gap**, as 2026, for 2027-01-18, 2027-02-15, 2027-05-31, 2027-07-05,
  2027-09-06 and 2027-11-25. Each now carries a `replacement blocks` row on the
  trade date its merged span carries — 2027-01-19, 2027-02-16, 2027-06-01,
  2027-07-06, 2027-09-07 and 2027-11-26.
- **Sourced but unrepresentable — the Saturday session 2027-06-19.** CME
  publishes `05:00 open; 17:00 closed` for trade date 2027-06-21 for the 24-hour
  groups after the Juneteenth Friday. Cryptocurrency is not among them and runs
  its normal Saturday grid, so this is recorded only so a reader does not look
  for a row.
- **Tier**, as 2025.
- **Forward-dated rows.** Every 2027 row and the 2026 rows from 2026-09-07 on
  are encoded ahead of their effective day on the operator's published future,
  which LAW-NO-FABRICATED-DATES permits for an unconditional, fully sourced
  date. They must be confirmed against the operator before each day
  (LAW-WATCH); CME states the schedule is subject to change and is usually
  finalised about two weeks before.

### Documents

Every id below resolves to the CME Group trading-hours service, tier T2.
`[THBP-A]` expands to
`https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true`
and `WA:<ts>id_/` to `https://web.archive.org/web/<ts>id_/`. `cmegroup.com`
returns HTTP 403 to the retrieving machine, so live calls were read through the
public reader `https://r.jina.ai/<url>` and history through the Wayback Machine
with `id_` replay. Bytes and manifests: `holidays/raw/cme-2025-2027*` in the
research store.

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `CME-WIKI-1553563649` | Standard Saturday maintenance | <https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/1553563649> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/cme/CME-wiki-1553563649.html`) | T1 | `476488e6239dfc661ef4fd24570fce5a0eb3bcda88742ac370ee60d8d542e040` |
| `CME-WIKI-2051538948` | 2027-01-23 market data migration | <https://cmegroupclientsite.atlassian.net/wiki/spaces/EPICSANDBOX/pages/2051538948> | retrieved 2026-12-27 UTC (`reviews/2026-12-27-sweep/cme/CME-wiki-2051538948.html`) | T1 | `f9141920c13b8f70307076097a53f82c54f9ca4dcf26e6fca168d9d9b2084950` |
| `CME-SVC-SATURDAY-2026-09-19` | 2026-09-18 .. 2026-09-22; 07:45 CT Saturday Pre-Open | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-09-18&toEventDate=2026-09-22> | retrieved 2026-09-27; bytes re-verified 2026-10-17 UTC | T2 | `c8800cd5a5c191f281702b670c466a6ed0aa163d1157952449166d36640edef3` |
| `CME-SVC-SATURDAY-2026-10-03` | 2026-10-03 .. 2026-10-05; 04:45 CT Saturday Pre-Open | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-10-03&toEventDate=2026-10-05> | retrieved 2026-10-16; bytes re-verified 2026-10-17 UTC | T2 | `630ce89e78cf2debc8641d6d4b6572ef9029c24be7c1ac38564d0b8b01f5e291` |
| `CME-GLOBEX-NOTICE-20260921` | the 2026-10-03 and 2026-10-24 Saturday maintenance-window extensions | <https://www.cmegroup.com/notices/electronic-trading/2026/09/20260921.html> read through the public reader `r.jina.ai` | retrieved 2026-09-27T19:31Z | T1 | `47387659655a80d7aac49b84ba98a860a7d5ca402a9d4d85c90f2fb570e7596c` |
| `CME-GLOBEX-NOTICE-20261026` | 2026-10-31 Saturday maintenance extension | <https://www.cmegroup.com/notices/electronic-trading/2026/10/20261026.html> | retrieved 2026-10-31T22:04:23Z | T1 | `4437b14e5287982fcb50d272399e2bffd99469b61aea2d8fd411224479f483a7` |
| `CME-SVC-2026-10-02` | 2026-10-02 .. 2026-10-06 | <https://www.cmegroup.com/services/trading-hours-by-product?id=8478&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-10-02&toEventDate=2026-10-06> | retrieved 2026-10-31T22:05:33Z | T2 | `784668d4ebd69ad6051a29c1a72d4b76781b31d712ca3fd1b245617efc7ed473` |
| `CME-SVC-2026-10-23` | 2026-10-23 .. 2026-10-27 | <https://www.cmegroup.com/services/trading-hours-by-product?id=8478&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-10-23&toEventDate=2026-10-27> | retrieved 2026-10-31T22:05:33Z | T2 | `9381985ebf35e61364d7dc43980ae8afd6bea5bba61dab82b74de2ea8cafd786` |
| `CME-SVC-2026-10-30` | 2026-10-30 .. 2026-11-03 | <https://www.cmegroup.com/services/trading-hours-by-product?id=8478&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-10-30&toEventDate=2026-11-03> | retrieved 2026-10-31T22:05:33Z | T2 | `302d9c48d836ab6930af17be73fb215a06d3cdd5bf8cd034f861df9214d3861d` |
| `CME-SVC-2026-12-11` | 2026-12-11 .. 2026-12-15 | <https://www.cmegroup.com/services/trading-hours-by-product?id=8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-12-11&toEventDate=2026-12-15> | retrieved 2026-11-27T06:28:22Z | T2 | `09a7090e3567bfe4d3f45b7ddff7386d351517dc3853988a588ab0948e55c860` |
| `CME-GLOBEX-NOTICE-20261005` | the 2026-10-31 Saturday maintenance-window extension | <https://www.cmegroup.com/notices/electronic-trading/2026/10/20261005.html> read directly in a real browser session; saved in the research store at `cme-forward-2026-10-13/notices/globex-notice-20261005-full.html` | retrieved 2026-10-13T23:37:17Z; quoted bytes re-verified 2026-10-14 UTC | T1 | `1b55ce441928c79bccce889f86750f5c0ecd570dae2c44434b0f977b591ae893` |
| `CME-TRADING-HOURS-PAGE` | 2026 .. 2028 Holiday Notes; the Thanksgiving 2026 per-asset-class hours | <https://www.cmegroup.com/trading-hours.html> read through the public reader `r.jina.ai` | retrieved 2026-09-12 | T1 | `ac85d05d1fcf2c6fc5afaad7bef5efa7bed407d53df7bdfc9bc724ae18c3449f` |
| `CME-SVC-2024-12-31` | 2024-12-31 .. 2025-01-02 | <https://web.archive.org/web/20241220155340id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2024-12-31&toEventDate=2025-01-02> | archive capture 2024-12-20T15:53:40Z | T2 | `375c70eecd19c5c6204ecb408d1b3210a9da4c9a03b85ef1c7dbbcde1397ab63` |
| `CME-SVC-2025-01-19` | 2025-01-19 .. 2025-01-21 | <https://web.archive.org/web/20241220155340id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2025-01-19&toEventDate=2025-01-21> | archive capture 2024-12-20T15:53:40Z | T2 | `4f2ab56af14e7b3a6978e7fa6db8e2cfc63a82d06428cd88844f0e5bcf534f40` |
| `CME-SVC-2025-02-16` | 2025-02-16 .. 2025-02-18 | <https://web.archive.org/web/20241220155340id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2025-02-16&toEventDate=2025-02-18> | archive capture 2024-12-20T15:53:40Z | T2 | `5bec2ca6b4999a534e4d9818035aaa18ec8626b6c912cf7e3d2c57015536f2fa` |
| `CME-SVC-2025-04-17` | 2025-04-17 .. 2025-04-19 | <https://web.archive.org/web/20241220155340id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2025-04-17&toEventDate=2025-04-19> | archive capture 2024-12-20T15:53:40Z | T2 | `865a1d4f08102e00151bd87ab2b8e8a7720e9203a17aaaba24627ade3ed26e74` |
| `CME-SVC-2025-05-25` | 2025-05-25 .. 2025-05-27 | <https://web.archive.org/web/20241220155340id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2025-05-25&toEventDate=2025-05-27> | archive capture 2024-12-20T15:53:40Z | T2 | `5f42869879c826f5949b79236aabb3d26d74e7565d92d7cc5e8784c63973210b` |
| `CME-SVC-2025-06-18` | 2025-06-18 .. 2025-06-20 | <https://web.archive.org/web/20241220155340id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2025-06-18&toEventDate=2025-06-20> | archive capture 2024-12-20T15:53:40Z | T2 | `a572706907175776255261103b393493ebdf5a8106ec5374d129145bdf89105e` |
| `CME-SVC-2025-07-03` | 2025-07-03 .. 2025-07-05 | <https://web.archive.org/web/20241220155340id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2025-07-03&toEventDate=2025-07-05> | archive capture 2024-12-20T15:53:40Z | T2 | `b80cd4bfed0ae72865bfacc1936e107eb8febfcc94b37fcce1d05505c659147b` |
| `CME-SVC-2025-08-31` | 2025-08-31 .. 2025-09-02 | <https://web.archive.org/web/20241220155340id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2025-08-31&toEventDate=2025-09-02> | archive capture 2024-12-20T15:53:40Z | T2 | `e075762ed34a86048d94900e10edba10d95b3d766052908ffbb5133f6b64bab0` |
| `CME-SVC-2025-11-26` | 2025-11-26 .. 2025-11-28 | <https://web.archive.org/web/20260129012309id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2025-11-26&toEventDate=2025-11-28> | archive capture 2026-01-29T01:23:09Z | T2 | `6c4c598791058dd9a11aff0ddb072c761a436c6d1054b891def74c6935f020f1` |
| `CME-SVC-2025-11-26-SAT` | 2025-11-26 .. 2025-11-29 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2025-11-26&toEventDate=2025-11-29> | live retrieval 2026-09-12T08:55:12Z | T2 | `2e9f34f20085de3ccbdff1dc29cb7463bcff93713ef0c550740d6f15e0635ab7` |
| `CME-SVC-2025-12-24` | 2025-12-24 .. 2025-12-26 | <https://web.archive.org/web/20260129012159id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2025-12-24&toEventDate=2025-12-26> | archive capture 2026-01-29T01:21:59Z | T2 | `322a2be989b67f5f4cc0ec12fd63a393383d574badd4aacc87a0c9637533d386` |
| `CME-SVC-2025-12-31` | 2025-12-31 .. 2026-01-02 | <https://web.archive.org/web/20260619114105id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2025-12-31&toEventDate=2026-01-02> | archive capture 2026-06-19T11:41:05Z | T2 | `0ed61f8328eda4746265cc8e197f10cd53aec06c2b393927bab27c913993d314` |
| `CME-SVC-2026-01-18` | 2026-01-18 .. 2026-01-20 | <https://web.archive.org/web/20260619114105id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-01-18&toEventDate=2026-01-20> | archive capture 2026-06-19T11:41:05Z | T2 | `5e3ff08bdc7d07474b96b8dc8c18ed0d5e48d12dc4bcad81a5f68820cb2aa89e` |
| `CME-SVC-2026-02-15` | 2026-02-15 .. 2026-02-17 | <https://web.archive.org/web/20260619114105id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-02-15&toEventDate=2026-02-17> | archive capture 2026-06-19T11:41:05Z | T2 | `5dd507dd959d0029e838ec88b1bdb63c32444ea36a121de002606f5d7b206e2f` |
| `CME-SVC-2026-04-01` | 2026-04-01 .. 2026-04-03 | <https://web.archive.org/web/20260619114118id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-04-01&toEventDate=2026-04-03> | archive capture 2026-06-19T11:41:18Z | T2 | `54bcc271e9ba9737a99a2fe608e658de0c657075284d050fbfec4fe1aee2a2a5` |
| `CME-SVC-2026-05-24` | 2026-05-24 .. 2026-05-26 | <https://web.archive.org/web/20260619114105id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-05-24&toEventDate=2026-05-26> | archive capture 2026-06-19T11:41:05Z | T2 | `f7e30d204ce2cbe08e5f486ded6518f623369159f3a36161288a4708288314da` |
| `CME-SVC-2026-06-18` | 2026-06-18 .. 2026-06-20 | <https://web.archive.org/web/20260619113404id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-06-18&toEventDate=2026-06-20> | archive capture 2026-06-19T11:34:04Z | T2 | `97fd5da371309f4486a8fb49ff2105c6c1c2396939ab7c76f1a2a1097b6f015c` |
| `CME-SVC-2026-07-03` | 2026-07-03 .. 2026-07-05 | <https://web.archive.org/web/20260619114108id_/https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-07-03&toEventDate=2026-07-05> | archive capture 2026-06-19T11:41:08Z | T2 | `4b89a026358e998277f9c1ff7e095e5d4e625cdc45115fd141dc92201833155b` |
| `CME-SVC-2026-09-06` | 2026-09-06 .. 2026-09-08 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-09-06&toEventDate=2026-09-08> | live retrieval 2026-09-12T04:30Z | T2 | `01fb78ffaac10eac466fed53674214222f05aed518b9d93a4b42cf8957147bca` |
| `CME-SVC-2026-11-25` | 2026-11-25 .. 2026-11-27 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-11-25&toEventDate=2026-11-27> | live retrieval 2026-09-12T04:30Z | T2 | `e1f35a5623b3c5d15e7468b2cb4119e587411a9714f920605dab11bf688756d1` |
| `CME-SVC-2026-12-24` | 2026-12-24 .. 2026-12-26 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-12-24&toEventDate=2026-12-26> | live retrieval 2026-09-12T04:30Z | T2 | `bdc1fe831adb794bcf8aeb7e99baf6af2009d1ff9969d0a48b18b2ebc2e1e829` |
| `CME-SVC-2026-12-31` | 2026-12-31 .. 2027-01-02 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2026-12-31&toEventDate=2027-01-02> | live retrieval 2026-09-12T04:30Z | T2 | `7162652821c16f1bd05e3ec533bd5b82af03833c7186a64c7734b0b650364dcd` |
| `CME-SVC-2027-01-17` | 2027-01-17 .. 2027-01-19 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2027-01-17&toEventDate=2027-01-19> | live retrieval 2026-09-12T04:30Z | T2 | `7155c4b7ee8b299b3033eb3daf002b6ceecf0fbd53f6f98a7036048022275743` |
| `CME-SVC-2027-02-14` | 2027-02-14 .. 2027-02-16 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2027-02-14&toEventDate=2027-02-16> | live retrieval 2026-09-12T04:30Z | T2 | `41f5aa8cde3879f8b10490386c134a294a0f1509edde2022a22ec3ffcaed1183` |
| `CME-SVC-2027-03-25` | 2027-03-25 .. 2027-03-27 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2027-03-25&toEventDate=2027-03-27> | live retrieval 2026-09-12T04:30Z | T2 | `9bd7225d440e00139f30892f3914c9b38beb8bf29d4272039b6cd8f2de926880` |
| `CME-SVC-2027-05-30` | 2027-05-30 .. 2027-06-01 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2027-05-30&toEventDate=2027-06-01> | live retrieval 2026-09-12T04:30Z | T2 | `1283649724c30163fa08ba7ab02d1230fa9a7dd0613b8b4b3d96cd1d9dc4febd` |
| `CME-SVC-2027-06-17` | 2027-06-17 .. 2027-06-19 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2027-06-17&toEventDate=2027-06-19> | live retrieval 2026-09-12T04:30Z | T2 | `60c9a2f5106d61039a616986b463cd852861ee4d3b91b11fac8badfa1b97b01c` |
| `CME-SVC-2027-07-04` | 2027-07-04 .. 2027-07-06 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2027-07-04&toEventDate=2027-07-06> | live retrieval 2026-09-12T04:30Z | T2 | `93ff8232886435c94be682bf968aa30749011cdf8dadeb7d2425a3b0b9e0bf71` |
| `CME-SVC-2027-09-05` | 2027-09-05 .. 2027-09-07 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2027-09-05&toEventDate=2027-09-07> | live retrieval 2026-09-12T04:30Z | T2 | `aa08a3bd102812928e69cf1ea4c8a84f738eaa5d14f967acee7d2571e74aedb9` |
| `CME-SVC-2027-11-24` | 2027-11-24 .. 2027-11-26 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2027-11-24&toEventDate=2027-11-26> | live retrieval 2026-09-12T04:30Z | T2 | `6aa7c0fd701a02480dabeac1fbae1a69b56e77643a29e3a9b2223c56e822ce9f` |
| `CME-SVC-2027-12-22` | 2027-12-22 .. 2027-12-25 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2027-12-22&toEventDate=2027-12-25> | live retrieval 2026-09-12T04:30Z | T2 | `5edc4dd588a32faa74f841494c10a3df48692dca29843c3581bad3e18c30fef9` |
| `CME-SVC-2028-01-15` | 2028-01-15 .. 2028-01-19 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2028-01-15&toEventDate=2028-01-19> | retrieved 2026-11-27 UTC | T2 | `08fbfea910fb210cc8b24c3da1e6a5d507f42f454be7774404a459843efb0ed1` |
| `CME-SVC-2028-02-18` | 2028-02-18 .. 2028-02-23 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2028-02-18&toEventDate=2028-02-23> | retrieved 2026-11-27 UTC | T2 | `319ad5f7f606d928ac4750ab0eae7404e0a649f23875626f88bb0975cdc2bf98` |
| `CME-SVC-2028-04-12` | 2028-04-12 .. 2028-04-18 | <https://www.cmegroup.com/services/trading-hours-by-product?id=316,133,425,300,58,437,22,8478,5201,10191&pageNumber=1&pageSize=999&sortAsc=true&fromEventDate=2028-04-12&toEventDate=2028-04-18> | retrieved 2026-11-27 UTC | T2 | `3447a4581e561780fc35336004f0fc7e37132205c80add47ebac3f31b6a2192c` |

## Sources

Row review: 2026-09-06 (UTC) is the date the ledger row was last reviewed as a
whole. Per-source retrieval dates were not recorded before the 2026-09-12
migration; where a later targeted review, capture or document date is recorded
beside a source below, that date governs for that source, and dates are added
as each source is re-verified.

- <https://www.cmegroup.com/notices/ser/2017/12/SER-8051R.html> — CME SER-8051R, bitcoin futures launch, the 2017-12-17 revision's source.
- <https://www.cmegroup.com/market-regulation/rule-filings/2017/12/17-417.pdf> — CME rule filing 17-417, the launch filing carrying the original 17:00–16:00 CT weekday grid.
- <https://web.archive.org/web/20171214071544id_/http://www.cmegroup.com/trading/equity-index/us-index/bitcoin_contract_specifications.html> — CME bitcoin contract specification — capture 2017-12-14, carrying the launch statement and publishing the matching grid only.
- <https://www.cmegroup.com/notices/clearing/2021/01/Chadv21-028.pdf> — CME clearing advisory Chadv21-028, the ETH launch.
- <https://www.cmegroup.com/notices/electronic-trading/2021/04/20210426.html> — CME Globex notice 20210426, the MBT launch.
- <https://www.cmegroup.com/notices/electronic-trading/2021/11/20211129.html> — CME Globex notice 20211129, the MET launch.
- <https://www.cmegroup.com/content/dam/cmegroup/market-regulation/rule-filings/2026/5/26-114.pdf> — CME rule filing 26-114, 24/7 cryptocurrency trading, the 2026-05-29 and 2026-05-30 revisions' source.
- <https://www.cmegroup.com/notices/electronic-trading/2026/05/20260525.html> — CME Globex notice 20260525, corroborating the 24/7 transition.
- <https://www.cmegroup.com/articles/faqs/frequently-asked-questions-cryptocurrency-futures.html> — CME cryptocurrency futures FAQ, current grid.
- <https://www.cmegroup.com/notices/electronic-trading/2026/07/20260727.html> — CME Globex notice 20260727, the 2026-08-01 Saturday extension.
- <https://www.cmegroup.com/notices/electronic-trading/2026/08/20260824.html> — CME Globex notice 20260824, the 2026-08-29 and 2026-09-19 Saturday extensions.
- <https://www.cmegroup.com/notices/electronic-trading/2026/08/20260831.html> — CME Globex notice 20260831, restating notice 20260824.
- <https://www.cmegroup.com/notices/electronic-trading/2026/09/20260921.html> — CME Globex notice 20260921, the 2026-10-03 and 2026-10-24 Saturday extensions (the latter for the FIA industry disaster-recovery exercise).
- <https://www.cmegroup.com/notices/electronic-trading/2026/10/20261005.html> — CME Globex notice 20261005, the 2026-10-31 Saturday extension.

Official origin of the specification capture: <http://www.cmegroup.com/trading/equity-index/us-index/bitcoin_contract_specifications.html>.

## Gaps and residual risks

- **order-entry** — the five-day era's Sunday and weekday Pre-Open onset is undated in the normal week; the 2017-12-14, 2017-12-22 and 2018-01-04 contract-specification captures publish the matching grid only, and the 16:00 CT queues the six merged spans and 2025-11-28 publish are stated by their own `replacement blocks` rows rather than by the week. **Search record, 2026-10-03 (UTC) pass** — every launch-era channel re-read at the byte level and one new artifact saved: SER-8051R itself, fetched from the archive capture of 2018-01-06 and saved (`holidays/raw/cme-bracket-rereads/SER-8051R.pdf` in the research store), states the listing — "Effective Sunday, December 17, 2017, for trade date Monday, December 18, 2017" — and, under "Trading Hours And Commodity Code", "CME Globex and CME ClearPort: 5:00 p.m. to 4:00 p.m., Sun-Fri. (Central Time)", with no Pre-Open or order-entry text anywhere in it; the launch-week Globex notices already in the store (2017-11-27, 2017-12-04, 2017-12-11) date the same listing ("Effective this Sunday, December 17 (trade date Monday, December 18)") and print no hours at all; the specification captures of 2019-06-03 and 2020-08-22 print the matching grid only ("Sunday - Friday 6:00 p.m. - 5:00 p.m. (5:00 p.m. - 4:00 p.m/ CT) with a 60-minute break each day beginning at 5:00 p.m. (4:00 p.m. CT)") and the 2021-06-03 capture likewise prints no Pre-Open row; the operator's own Globex Product Reference Sheet whose file metadata dates it 2018-10-01 (archive capture 2018-10-17, saved) lists "Bitcoin Futures BTC" among its products and carries no hours and no Pre-Open columns at all; and the archive holds nothing further — the operator's `globex/files/` directory for 2017-2019 contains no cryptocurrency artifact and its `/bitcoin` URLs are 301 redirects. **Search record, 2026-10-04 (UTC) pass** — the page-level channels the earlier passes had not enumerated, all negative: the bitcoin product page itself (`/trading/equity-index/us-index/bitcoin.html`, 93 archive captures from 2017-12-04) carries no trading-hours content in its archived HTML at all, so neither the era's first-day capture (2017-12-17T22:51:55Z, saved) nor Common Crawl's 2019-02-16 fetch of the same page (byte-verified against the WARC record) can print the queue; the `/trading/bitcoin-futures.html` landing page is likewise silent at the era's first day (2017-12-17) and on 2019-01-21 (both saved); the bitcoin futures FAQ's only pre-open sentence (capture 2017-12-23, saved) is the price-limit halt state — "will enter into “a pre-open” market state. During the pre-open market state, trade matching does not occur but orders can be entered, modified or cancelled" — the halt mechanism, not the daily queue; the `bitcoin_contractSpecs_futures.html` page (capture 2018-01-21, saved) prints the matching grid only; all 18 sheets of the operator's own 2019 holiday workbook bundle re-dumped print one `Bitcoin` row each, and the rows DO carry the queue's times — the full MLK workbook's Bitcoin row prints `Pre-opening**` at 16:00 on Sunday 2019-01-20 and 12:00 on the Monday (the compact sheets' Bitcoin cells print `Regular @ 1600 CT / 2200 UTC`; the `Extended Pre Open @ 1600` strings in those sheets belong to the grain and dairy rows) — but holiday-arrangement data states the holiday's own shape and cannot date the NORMAL week's onset, so the declaration stands; the trading-hours service's archived five-day-era windows (captures 2022-08-23 and 2023-09-07 of the 2022-08-22..24 window) hold no cryptocurrency row — the 2022 page-1 products are the seven STIR and equity-index names, ES and GE printing `16:45 preopen; 17:00 open` around Bitcoin's absence; the `markets/cryptocurrencies*` landing pages have no era captures at all (earliest 2021-03-31); the domain-wide bitcoin and cryptocurrency CDX filters surface only index, reference-rate, education and press pages; and Common Crawl's 2018-2019 crawls hold 39 records of the already-read page classes. Store: `holidays/raw/cme-state-witnesses-2026-10-04/` in the research store, with its `INDEX.md`. Closing condition: a CME artifact that states the Pre-Open in session language on a day-level effective date — desk-thread-dependent (the research store's `evidence-requests-2026-10.md` §6 desk ask covers #79; this family's onset ask rides the same thread). Served identity, so tracked as issue [#123](https://github.com/SharurTrading/exchange-hours-rs/issues/123) (LAW-FOLLOW-UPS-ARE-ISSUES), which `schedules/sourcing.rs` cites as the declaration's closing condition and `docs/schedules/coverage-2025.md` names in this scope's `Closing issues` cell. **Residual, 2026-10-04 (UTC) convention.** The `NormalWeekPhaseWithheld` declaration this bullet recorded retired under the charter's sourced-intersection residual convention (AGENTS.md, "Modeling conventions", the 2026-10-04 decision, closing #123): the hunts above closed negative on every launch-era and page-level channel, and the normal-week queues are sourced nowhere in the five-day era — the workbook rows that print `Pre-opening` at 16:00 on Sunday 2019-01-20 and 12:00 pre-holiday state holiday arrangements, not the ordinary week, and nothing else prints a normal-week queue at all — so the grid with the queues absent is the narrowest state that holds under every sourced one, and the era's dates answer from it. What is served: the five-day 17:00-16:00 CT matching grid across 2017-12-17..2026-05-28 with no order-entry phases, the bridge and 24/7 eras serving their published queues from 2026-05-29. What the residual is: an order-entry window that may have existed in the era is omitted — `is_open`, the session boundaries and the trade dates are right under every sourced state either way, and only `is_accepting_orders` may under-report, exactly as an omitted queue does. Every date of the era now answers `Covered`, and a desk answer or a dated artifact replaces the residual with exact data as a normal schedule fix (the ask-list entry rides the same thread as #79's). Resolved by the convention; #123 closes. Served identity (LAW-SERVICE-TIERS). **Closed outright 2026-10-15 (UTC) on market-data confirmation:** the Sunday 16:00-17:00 CT and Monday-Thursday 16:45-17:00 CT pre-opens are witnessed from the launch (the 2017-12-17 launch Sunday, the 2017-12-18 launch Monday and every sampled ordinary weekday and Sunday of the era), so the era's normal week serves both queues cited to `MARKET-DATA` and the residual is retired; the confirming artifact is retained privately.
- **October confirmations completed 2026-10-31 UTC.** CME's own service windows beginning 2026-10-02, 2026-10-23 and 2026-10-30 confirm all three October Saturday arrangements and their queues. The formerly forward-dated October 3 and October 24 normal-week revisions have been replaced by complete date-exception data; the October 31 extension is added by the same representation. The October 24 matching gap is 13.5 hours, so its pre-queue interval is `Closed`; 15:15–15:30 is `OrderEntry`. The October 3/31 three-hour matching gaps retain the crate's `Maintenance` classification before their 04:45 queue. No pending confirmation is claimed for these elapsed dates; see the October maintenance review below.
- **holidays** — the built-in holiday table covers trade dates 2025-01-01 .. 2027-12-31 at T2. Its per-year gaps, interpretive steps and residual risks are recorded under `## Holidays`, beside the rows they are about, rather than pooled here. The load-bearing ones: the five-day era's Pre-Open onset is undated in the normal week, so the era between its dated first day (2017-12-17) and the 2026-05-29 bridge row serves the grid with the queues absent and discloses the omitted queue as a residual (#123, retired as a declaration 2026-10-04); the six 24/7-era Monday merged rows restate a pre-holiday Friday and Saturday no captured window covers; five scalar closure dates carried an unstated 16:00 CT closure-evening queue — witnessed 2026-10-16 (UTC): 2025-01-01 and 2025-12-25 print the 16:00:00 CT pre-open and 17:00 CT open carrying the next trade date, and Good Friday 2025-04-18 and Thanksgiving Saturday 2025-11-29 print no events at all, so the rows stand as shipped; eight 2025 windows rested on a pre-holiday capture — the same pass witnessed the merged Mondays' and Christmas shapes event-for-event; and no T1 rendering of these hours exists.
- **scope** — ETH, MBT and MET joined this already-live family in 2021 and later member-product listings remain catalog data; their individual launch dates are not family-clock revisions.

## Module narrative (moved from src/calendar/schedules/futures/us/cryptocurrency.rs on 2026-09-12 UTC)

2026-08-31 five-day-era Pre-Open review — confirmed knowledge-bound. The CME
bitcoin contract specification captured 2017-12-14, which itself carries the
launch statement "Effective Sunday 17 December 2017 for trade date Monday 18
December 2017 ... CME will launch Bitcoin Futures", publishes only the
matching grid: "CME Globex: Sunday - Friday 6:00 p.m. - 5:00 p.m. (5:00 p.m.
- 4:00 p.m. CT) with a 60-minute break each day beginning at 5:00 p.m. (4:00
p.m. CT)". It states no Pre-Open, and neither do the 2017-12-22 or
2018-01-04 captures. The five-day era's Sunday/weekday Pre-Open onset is
therefore undated at the source, not merely unsearched. Official origin
http://www.cmegroup.com/trading/equity-index/us-index/bitcoin_contract_specifications.html
delivered via
https://web.archive.org/web/20171214071544id_/http://www.cmegroup.com/trading/equity-index/us-index/bitcoin_contract_specifications.html

Bitcoin futures opened Sunday 2017-12-17 at 17:00 CT for trade date Monday
2017-12-18. The launch filing gives the original 17:00-16:00 weekday grid.
ETH, MBT, and MET joined this already-live family in 2021; their individual
launch dates are intentionally not family-clock revisions.

CME filing 26-114 changed all non-spot-quoted cryptocurrency futures to
24/7 Globex trading effective Friday 2026-05-29: matching maintenance is
16:00-16:02 CT Monday-Friday with Pre-Open from 16:01, and 02:00-04:00 CT
Saturday with Pre-Open from 03:45. Three one-day Globex notices then
temporarily extended the Saturday window for the 24/7 markets — 2026-08-01
through 09:00 CT (notice 20260727), 2026-08-29 through 06:00 CT and
2026-09-19 through 08:00 CT (notice 20260824, restated by 20260831) — each
without publishing a replacement Pre-Open, each followed by the standard
02:00-04:00 window. The notices' tables name this family's channels, "CME
Crypto Futures | 74 | 326" and "CME Crypto Options | 327", alongside the
event-contract channels. The September row is forward-dated on the
operator's statement.

2026-09-27 UTC — notice 20260921 adds two more one-day Saturday extensions
in the same language: "On Saturday, October 3, CME Group will temporarily
extend the Saturday maintenance window schedule for 24/7 markets from 2:00
a.m. – 5:00 a.m. Central Time (CT)" and "On Saturday, October 24, CME Group
will temporarily extend the maintenance window for 24/7 markets to 2:00
a.m. – 3:30 p.m. Central Time (CT) to support the FIA Industry Disaster
Recovery Exercise on CME Globex", each followed by "the Saturday maintenance
window will revert to its 2:00 a.m. – 4:00 a.m. CT standard schedule". Both
dates are unconditional and day-level, and both fall inside the family's
audited 2025-2027 window, so they ship in the release that claims it. The
September 19 extension's confirm-by obligation was discharged the same day:
the operator's T2 service printed the extension's events as run.

2026-10-14 UTC — notice 20261005 (published October 5, 2026) adds one more
one-day extension in the same language: "On Saturday, October 31, CME Group
will temporarily extend the Saturday maintenance window schedule for 24/7
markets from 2:00 a.m. – 5:00 a.m. Central Time (CT). Following the
extension, the Saturday maintenance window will revert to its 2:00 a.m. –
4:00 a.m. CT standard schedule." (The quotation is a verbatim substring of
the saved page once its markup is stripped and line breaks collapsed; the
artifact is the research
store's `cme-forward-2026-10-13/notices/globex-notice-20261005-full.html`,
retrieved 2026-10-13T23:37:17Z from the operator's live page through a real
browser session and re-verified 2026-10-14 UTC.) The date is unconditional
and day-level, names the same 24/7 class this family's channels 326/327
belong to, and falls inside the family's audited 2025-2027 window, so it
ships forward-dated like the October rows before it. Its three-hour window
stays inside the four-hour maintenance bound, so `session_state` classifies
the gap `Maintenance`, unlike the October 24 drill's same-trade-date
closure.

`SessionRule` spans at most one local midnight, so the multi-day weekend
session is stored in adjacent pieces. The key-backed calendar joins those
storage-only pieces at query time, while retaining the 02:00-03:45 Saturday
closed break and 03:45-04:00 Pre-Open. Both weekend blocks carry the following
open business date: normally Monday, or Tuesday when a caller policy closes
Monday. The corresponding daily bar runs from Friday 16:01 Pre-Open through
that business date's 16:00 close.
https://www.cmegroup.com/notices/ser/2017/12/SER-8051R.html
https://www.cmegroup.com/market-regulation/rule-filings/2017/12/17-417.pdf
https://www.cmegroup.com/notices/clearing/2021/01/Chadv21-028.pdf
https://www.cmegroup.com/notices/electronic-trading/2021/04/20210426.html
https://www.cmegroup.com/notices/electronic-trading/2021/11/20211129.html
https://www.cmegroup.com/content/dam/cmegroup/market-regulation/rule-filings/2026/5/26-114.pdf
https://www.cmegroup.com/notices/electronic-trading/2026/05/20260525.html
https://www.cmegroup.com/articles/faqs/frequently-asked-questions-cryptocurrency-futures.html
https://www.cmegroup.com/notices/electronic-trading/2026/07/20260727.html
https://www.cmegroup.com/notices/electronic-trading/2026/08/20260824.html
https://www.cmegroup.com/notices/electronic-trading/2026/08/20260831.html

## October 2026 maintenance review — 2026-10-31 UTC

The captured T1 Globex notice 20261026 identifies Saturday 2026-10-31 and specifies “2:00 a.m. – 5:00 a.m. Central Time (CT)” for the 24/7 markets' temporary maintenance extension. It says the window reverts to 02:00–04:00 afterwards. This is a one-date arrangement, so it is encoded through `HolidayKind::ReplacementBlocks`, not a recurring-grid revision (LAW-HOLIDAY-SCOPE).

The T2 captures below name Bitcoin Futures, product id 8478, group BF. Every service event in each weekend block carries the following Monday trade date. Their Saturday event records are:

| Saturday event date | Published `closed` | Published `preopen` | Published `open` | Printed trade date | Row document |
|---|---|---|---|---|---|
| 2026-10-03 | 02:00 | 04:45 | 05:00 | 2026-10-05 | `CME-SVC-2026-10-02` |
| 2026-10-24 | 02:00 | 15:15 | 15:30 | 2026-10-26 | `CME-SVC-2026-10-23` |
| 2026-10-31 | 02:00 | 04:45 | 05:00 | 2026-11-02 | `CME-SVC-2026-10-30` |

Each captured window includes Friday's `16:00 closed` for the Friday trade date, then `16:01 preopen; 16:02 open` for the Monday trade date, the Saturday records above, an empty Sunday event list, and Monday's `16:00 closed` for its own trade date. Hence each replacement restates seven blocks relative to Monday: Friday (-3) order entry 16:01–16:02 and matching 16:02–24:00; Saturday (-2) matching 00:00–02:00, the published fifteen-minute Pre-Open and matching from the published reopening through 24:00; Sunday (-1) matching 00:00–24:00; and Monday (0) matching 00:00–16:00. The 2026-11-02 row contains the entire repeated hour at the US daylight-saving transition on Sunday 2026-11-01.

The three October arrangements already held as temporary normal-week profiles are represented by complete Monday replacement rows. Their six revision boundaries (2026-10-03/04, 2026-10-24/25 and 2026-10-31/2026-11-01) are removed from `cryptocurrency.rs`; matching hours and the previously sourced October 3 queue are preserved, while the newly verified October 24/31 queues are added. Detached normal-week snapshots retain the ordinary 02:00–04:00 Saturday grid. The older August/September revisions are unchanged by this bounded correction.

The three additions take the complete table from 98 to 101 rows with the same four coverage windows. Their kind is `ReplacementBlocks`, tier T2, and each contains seven blocks; two static block sets are shared by the two 05:00 reopenings and the one 15:30 reopening. The exact session arrangement is derived independently from the saved event streams by `derive_october.py`, whose `derived_october_rows.json` is compared with the two static block arrays. Source artifacts, retrieval UTC instants, URLs, byte counts and SHA-256 digests live under `reviews/2026-10-31-future-update/cme-coinbase/` in the evidence repository, indexed by `MANIFEST.json`.

## December 2026 maintenance review

The [November 23 Globex notice](https://www.cmegroup.com/notices/electronic-trading/2026/11/20261123.html) states that the 24/7 maintenance window is 02:00–08:00 CT on Saturday 2026-12-12 and then returns to the usual schedule. The 2026-11-27 UTC capture `CME-SVC-2026-12-11` supplies the 07:45–08:00 CT order-entry interval and Monday 2026-12-14 trade-date label. Before the queue, the gap is `Closed` under the crate's four-hour maintenance classification. Friday's roll and Monday's final close retain their normal edges.

**January 23, 2027 maintenance check (#446), 2026-12-27 UTC.** The
[December 7](https://www.cmegroup.com/notices/electronic-trading/2026/12/20261207.html),
[December 14](https://www.cmegroup.com/notices/electronic-trading/2026/12/20261214.html)
and [December 21](https://www.cmegroup.com/notices/electronic-trading/2026/12/20261221.html)
Globex notices link the January 23 migration to the standing Saturday
schedule. The weekly notices were read through public text extraction
(direct downloads returned HTTP 403). Both linked operator documents
were retrieved directly. In `CME-WIKI-1553563649`, the Saturday row of
the example schedule calls the usual break an `Extended Maintenance Window`.
It closes matching at 02:00 CT, starts pre-open at 03:45 and resumes
matching at 04:00. The migration timeline in `CME-WIKI-2051538948`
moves market data for 1-Ounce Gold and 100-Ounce Silver from channel
329 to 328 during that break. The December 14 and 21 notices also
describe subscription testing on January 23. Neither change states
different cryptocurrency session hours. The standard Saturday break
therefore applies within the Monday 2027-01-25 trade date.

## Holiday module narrative relocated on 2026-10-31 UTC

CME cryptocurrency holiday rows, venue-local trade dates 2017-12-17 to
2018-12-31, 2019-01-01 to 2021-12-31, 2022-01-01 to 2024-12-31 and
2025-01-01 to 2027-12-31 (LAW-HOLIDAY-SCOPE).

Every row is keyed by the crate's own America/Chicago trade date, never by
CME's event date: the operator publishes a holiday as an event list on a
civil day and prints the trade date each event carries, and it is that
printed trade date the rows below are built from.

The family's [`HolidayKind::Closed`] rows mean "there is no such trade
date", not "trading stopped". Which of the two consequences follows is a
property of the era, not of the row:

- in the five-day 17:00-16:00 CT era, which closes over the weekend, a
  closed trade date deletes its complete trading day including the session
  that opened the previous evening, so only a date CME published with no
  trading at all carries a row. The Monday and Thursday holidays on which
  CME published a 16:00 CT pre-open instead of a 16:00 CT final close are
  not such dates: matching ran from the previous 17:00 CT to 16:00 CT as on
  a normal day and only the trade-date label merged. Such a holiday carries
  no row of its own, because the operator assigns the span the following
  business day's trade date: the span ships as a `ReplacementBlocks` row
  keyed to that trade date, and its Pre-Open queue is stated with it;
- in the 24/7 era from trade date 2026-05-30, where the family assigns a
  block to the following open business date, a closed trade date is skipped
  by that roll and the connected block survives, carrying the next business
  date instead. The operator's own data says exactly this: on a holiday its
  16:00 CT final close is either omitted or printed with the following
  Monday's trade date. Where it is *printed* — the era's Friday holidays —
  the ordinary week already states the whole block and the `Closed` row is
  the only row the date needs. Where it is **omitted** — the era's Monday and
  Thursday holidays — the holiday's own 16:00-16:01 CT minute carried no
  matching break, so the following trade date's complete day ships as a
  `ReplacementBlocks` row too: [`MERGED_24X7_AFTER_MONDAY_HOLIDAY_BLOCKS`]
  for a Monday holiday and
  [`MERGED_24X7_AFTER_THURSDAY_HOLIDAY_BLOCKS`] for a Thursday one.

**2022-2024.** The era sits inside the five-day 17:00-16:00 CT era, so each
of its `Closed` rows deletes a complete trading day. Twelve rows: seven
closures, five early closes — 12:45 CT on 2022-11-25, 2023-11-24,
2024-11-29 and 2024-12-24, and 10:15 CT on 2023-04-07; on 2023-01-16 and
2023-02-20 the family ran its ordinary Monday to the 16:00 CT close, so
those dates ship no row (2023-01-16 confirmed with market data, retained
privately; 2023-02-20 per the operator's own summary sheet
`files/presidents-day.pdf`). The 2022 rows
and the 2023 rows CME published a holiday schedule for are **T1**; the
confirmed 2023-01-16 and all of 2024 are **T2**.

The 2025-2027 block is **T2**: CME's own trading-hours service, the channel
the operator's trading-hours page calls to render its per-asset-class holiday
table, read as bytes and saved. It states seventeen merged trade dates as
`ReplacementBlocks` rows — the nine five-day-era dates and the eight 24/7-era
ones — and one six-block day-after-Thanksgiving row. The five-day era's
Pre-Open queues are witnessed by market data from the 2017-12-17 launch
(2026-10-15), so the normal week serves them. The quotations, capture
times and the event-date-to-trade-date conversion are in
`docs/evidence/globex_cryptocurrency.md`.
