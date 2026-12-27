<!-- SPDX-License-Identifier: MIT-0 -->

# `nasdaq` — evidence

- **Kind:** `Exchange`
- **Owner module:** [`equities.rs`](../../src/calendar/schedules/equities/us/equities.rs)<br>[`history.rs`](../../src/calendar/schedules/equities/us/history.rs)
- **Source sets:** [`US-NASDAQ-EQUITIES`](../schedules/sources.md#us-nasdaq-equities)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-09-12 UTC)

Nasdaq Stock Market matching is sourced to the 2010-01-01 floor. The cited revisions cover the 2013 pre-market extension and the 2026 Night Session launch. The scope is cash equities. ACT and ACES reporting or administrative functions, testing, and index dissemination are excluded. The Nasdaq Options Market and FINRA/Nasdaq TRF have separate identities.

## Revision rows

- 2013-03-18 — T1 — Nasdaq Equity Trader Alert 2013-21 — pre-market open moves from 07:00 to 04:00 ET; the operator's own SR-NASDAQ-2013-033 filing (34-69151) marks Rule 4120(b)(4)(B)'s in-force "[7:00] 4:00 a.m." text and states "NASDAQ will implement this proposal on March 18, 2013", so the effective day is stated twice at T1.

## Dated selectors

- 2026-12-06 — T1 — NQ-NIGHT-ETA2026-72 — the first Night Session opens at 21:00 New York time (2026-12-07 02:00 UTC). The policy is keyed to that exact instant.

## December 2026 Night Session

Nasdaq's readiness filing SR-NASDAQ-2026-108 (SEC release 34-107074)
states the readiness requirement and the December 6 operative date. It
conditions implementation on the December 5 final readiness decision.
Nasdaq’s December 4 production reminder (ETA2026-77) gives
the Sunday 21:00 launch, and its 23/5 hub confirms the expansion took effect
on December 6. Together they discharge the condition on the earlier
SR-NASDAQ-2025-109 approval and the planned date tracked in
[#396](https://github.com/SharurTrading/exchange-hours-rs/issues/396).

Nasdaq Equity 1 §1(a)(19) describes a nominal 21:00–04:00 Night Session on
evenings that precede a business day. Equity Trader Alert 2026-72 specifies
the production matching close and cancellation of remaining orders at 03:55,
with re-entry in a subsequent session. The retained member FAQ
(`NQ-NIGHT-GTH-FAQS`) gives the 04:00 pre-market boundary. The live
[December issuer FAQ](https://www.nasdaq.com/docs/nasdaq-global-trading-hours-faqs-for-issuers)
(pp. 1–3 and 6) corroborates the five-minute transition. The 20:35
connectivity event in ETA2026-72 carries no order-entry
phase. The regular phase remains 09:30–16:00 and post-market ends at 20:00.
The 20:00–21:00 gap between consecutive weekday sessions is maintenance.
All times are local to New York.

The Sunday-through-Thursday Night Session wraps to the following trade date,
consistent with the CTA/CQ and UTP trade-date definitions. Full weekday
closures therefore suppress the evening opening on the preceding civil day.
Trading can reopen at 21:00 on a Monday-through-Thursday holiday if the next
day is a business day. The December 2026 and November 2027 Scheduled Early Closes retain the
preceding Night Session because each following date is a business day.

The primary rollout captures are retained under
`normal-weeks/nasdaq-night-session-2026-12-10/` in the research store.

## Normal week

**The pre-2013 grid is the operator's own published history, at the floor.**
The 07:00–20:00 envelope below the sourced 2013-03-18 cutover rests on the
operator's own statements in its SEC rule filings and its own pre-2013
Trading Hours page:

- **Floor envelope (in force January 2010).** SR-NASDAQ-2010-008 (Release
  34-61521; notice at 75 FR 8156, 2010-02-23; filed 2010-01-15,
  `NQ-NW-2010-008`) quotes the rulebook text then in force in the operator's
  own electronic manual, and the in-force IM-5250-1 text states "Nasdaq market
  hours (7 a.m. to 8 p.m. ET)" four times, with the filing's own purpose
  statement repeating it once — the operator naming its own market-hours
  envelope at the floor. The parenthetical is unchanged text in the marked
  proposal; the amendment moves only the issuer pre-notification mechanics
  around it.
- **The interior grid, restated (2012–2013).** Four Nasdaq filings print the
  operator's own footnote citing Nasdaq Rule 4120(b)(4) "describing the three
  trading sessions on the Exchange": `(1) Pre-Market Session from 7 a.m. to
  9:30 a.m.; (2) Regular Market Session from 9:30 a.m. to 4 p.m. or 4:15 p.m.;
  and (3) Post-Market Session from 4 p.m. or 4:15 p.m. to 8 p.m.`
  (`NQ-NW-2012-1285`, 2012-01-24; `NQ-NW-2012-5367`, 2012-03-06;
  `NQ-NW-2012-21815`, 2012-09-05; `NQ-NW-2012-26253`, 2012-10-25), and the
  2013-02-28 approval order restates it again three weeks before the cutover
  (`NQ-NW-2013-04614`, with "7:00 a.m." spelled out). The operator's own
  Trading Hours page states the same grid in session language across all five
  of its surviving captures: "The NASDAQ Stock Market Trading Sessions
  (Eastern Time) Pre-Market Trading Hours from 7:00 a.m. to 9:30 a.m. Market
  Hours from 9:30 a.m. to 4:00 p.m. After-Market Hours from 4:00 p.m. to 8:00
  p.m. Quote and order-entry from 7:00 a.m. to 8:00 p.m."
  (`NQ-NW-2012-PAGE-20120325` through `-20121005`, captured 2012-03-25,
  2012-05-06, 2012-09-22, 2012-09-24 and 2012-10-05; no earlier capture
  survives — the page witnesses from March 2012, and the floor statement is
  the 2010-008 quoted rulebook text).
- **The outgoing state, immediately before the cutover.** SR-NASDAQ-2013-033
  ("the 4 a.m. Filing"; filed 2013-03-05, Release 34-69151, notice at 78 FR
  17464, `NQ-NW-2013-033-NOTICE` and the operator's own filing PDF
  `NQ-NW-2013-033-FILING`) states, in the Exchange's own Background: "NASDAQ's
  equities trading day is divided into three sessions: (1) the pre-market
  session which runs from 7:00 a.m. to 9:29:59 a.m.; (2) the regular session
  which runs from 9:30 a.m. to 4:00 p.m.; and (3) the post-market session
  which runs from 4:00:00:01 p.m. to 8:00 p.m." — second-precision boundaries
  in session language. Its Exhibit 5 prints the marked rule text
  "(B) Pre-Market Session means the trading session that begins at **[7:00]**
  4:00 a.m. and continues until 9:30 a.m." — the bracketed 7:00 is the
  in-force rulebook value the amendment deletes — and states "NASDAQ will
  implement this proposal on March 18, 2013", the same day the 2013-21 alert
  keys.

The ledger horizon is therefore the January-2010 floor: nothing is carried.

**Residual.** The envelope is stated at the floor (2010-01-15 in-force
rulebook text); the interior 9:30/16:00 boundaries are first restated in a
Federal Register document on 2012-01-24 (`NQ-NW-2012-1285` — the
4120(b)(4)-footnote practice begins there; the exact-phrase sweep over
"three trading sessions on the Exchange" returns no 2010–2011 document), and
no dated operator artifact restating the interior between the floor and that
date was found. The envelope's unchanged ends across that sub-span, the
operator's unchanged marked rule text at the 2013 filing, and the swept
absence of any session-hour change filing between 2010-01-01 and the keyed
2013-03-18 cutover carry the claim, and this record states exactly that
rather than a capture per year.

**The "or 4:15 p.m." alternative is per-series ETP designation, not the
venue grid.** Rule 4120(b)(4)(C)/(D) and Rule 4420(i)(7) state the regular
session runs "between 9:30 a.m. and either 4:00 p.m. or 4:15 p.m. for each
series of Portfolio Depository Receipts, as specified by Nasdaq" — a
per-series designation for ETP classes, which is product-level data outside
this identity's venue envelope (and out of the normal-week model's scope).
Every venue-level statement in the set — the 2013-03-21 Background twice, the
Trading Hours page, and the keyed 2013-03-18 row's alert — states the 4:00
p.m. close, so the crate's 09:30–16:00 regular session is the undisputed
intersection. The printed "4:00:00:01 p.m." post-market start and "9:29:59
a.m." pre-market end are the operator's own statement of the end-exclusive
boundaries the crate encodes; the 16:00:00 instant is the regular session's
own end-exclusive close, exactly as the sourced 2013-03-18 row already
encodes. Nasdaq's "Quote and order-entry from 7:00 a.m. to 8:00 p.m. Quotes
are open and firm from 7:00 a.m. to 8:00 p.m." (Trading Hours page) states
the same envelope the extended rules carry.

**The 2012–2013 FR footnotes and orders are the Exchange's own statements.**
Each Items I/II text is "prepared by the Exchange" inside its 19b-4 filing
and published verbatim by the SEC in the Federal Register, the same class the
NYSE Rule 51 statements are (LAW-PRIMARY-SOURCES: T1, the operator's own
statement).

## Holidays

**Coverage:** 2010-01-01..2027-12-31 (inclusive trade dates). Tier: T1 throughout.
The 2012 Christmas Eve early close retains a scalar boundary pending historical phase evidence.

**Service tier.** SharurPlatform routes Nasdaq cash equities. The calendar is reviewed monthly under LAW-WATCH. On 2026-11-27 UTC, Nasdaq's own holiday page linked its 2027 trading calendar. The PDF gives ten full exchange holidays and one 13:00 ET core close. The rest of 2027 is audited against that calendar.

**Corpus and retrieval story (2026-09-27 UTC).** Every artifact is the operator's own page or alert, saved under `holidays/raw/nyse-nasdaq/nasdaq/` in the research store with its sha256 (`manifest.json` beside each directory). The cash-equity schedule is the operator's "U.S. Equity and Options Markets Holiday Schedule" page on `nasdaqtrader.com` (the operator's own trader channel): captured roughly monthly by the Wayback Machine 2010-2025, one replay per schedule year is saved, plus the live 2026 page and the live `nasdaq.com` holiday-schedule page and its PDF twin (which restate the 2026 grid with "1:00 p.m. ET" times). A December-of-year-Y capture normally carries the year Y+1 schedule, so row citations follow the schedule an artifact governs, and the Documents table records each artifact's stated window. The 2010 and 2011 pages print the cash market's early close as `Early Market Close* TBA` with the footnote "NASDAQ will continue to send alerts to notify customers of days when the Market will close early. Please refer to those alerts for full information, including system operating times"; from the 2012 page on, the cash market's own times are printed (`Early Close - U.S. 1:00 p.m.`). The TBA-era alerts the footnote defers to — Equity Trader Alerts 2010-73 and 2011-54, plus the Sandy pair 2012-44/2012-45 and the mourning alert 2025-1 — were recovered 2026-10-09 UTC (three live off the operator's still-serving Trader News pages through a cookie warm-up, one as a Wayback `id_` replay) and are saved beside the sheets under `alerts/`.

**Abbreviated trading and phase evidence.** Nasdaq directs readers to dated alerts for the complete timetable. The alerts for the 15 historical replacement dates and 2026-11-27 give the Nasdaq Stock Market's regular and extended closes at 13:00 and 17:00 ET. The normal-week evidence supplies the 09:30 ET regular open and the pre-market open at 07:00 ET before 2013-03-18 or 04:00 ET from that day. The 2023 Thanksgiving alert's Thursday sentence mistypes the year as 2022. Its November 2023 dateline, repeated Friday November 24 reference and the annual calendar identify the early close as 2023-11-24. The new raw captures are under `holidays/raw/nyse-nasdaq/nasdaq/early-closes-2026-12-10/`.

Fifteen further dated Nasdaq Trader releases recovered on 2026-12-11 also
give the 13:00 and 17:00 ET matching boundaries. The Data Technical News
alerts identify the Nasdaq Stock Market in the trading schedule, separately
from feed transmission. The UTP alerts explicitly describe market trading
sessions, including the Nasdaq market as a participant, and separately
document the SIP transmission schedule. The original bytes are under
`holidays/raw/nyse-nasdaq/nasdaq/early-closes-2026-12-11/`. Christmas Eves
2013-12-24 and 2014-12-24 have since been verified in Equity Trader Alerts
2013-119 and 2014-127. Both alerts name the Nasdaq extended matching close
at 17:00 ET, and UTP 2014-10 independently states the 2014 session hours.
The captured notices are under
`holidays/raw/nyse-nasdaq/nasdaq/christmas-eves-2026-12-11/`.
The 2012-12-24 regular close remains a scalar; its extended session still
needs contemporaneous confirmation in #418.

The December 2026 review of `ETA2026-79` confirms the December 24
13:00 ET regular and 17:00 ET extended closes and the December 27
and January 3 Sunday resumptions at 21:00 ET. Its “Friday, January 1, 2026”
has the wrong year. The 2027 calendar and Friday weekday establish 2027-01-01.

The annual calendars designate 2026-12-24 and 2027-11-26 as scheduled
13:00 ET early closes. Nasdaq’s explanatory statement in SR-NASDAQ-2022-069
describes the extended matching session as ending at 17:00 ET on a Scheduled
Early Close. The statement specifies a session end in addition to the related
IOC handling. Equity 4 Rule 4753(e) retains the special 17:00 boundary in the
operative Night Session filing, Amendment No. 2 to SR-NASDAQ-2025-109.
ETA2026-69 confirms the same daytime grid for the preceding scheduled early
close. Equity 1 §1(a)(19) conditions the night opening on the next civil day
being a business day. The preceding Wednesday and Thursday evenings therefore open at
21:00 ET, and the scoped trade dates have matching phases through 03:55,
04:00–09:30, 09:30–13:00 and 13:00–17:00 ET. The annual calendars and standing
rule supply the phases for [#418](https://github.com/SharurTrading/exchange-hours-rs/issues/418).
Reconfirm both schedules against Nasdaq’s trader notices before each date
(2026-12-23 and 2027-11-24 respectively), including any override of the
standing rule or change to the production night endpoint.

**The four former withholdings closed 2026-10-09 UTC on the operator's own Equity Trader Alerts.** LAW-NO-FABRICATED-DATES kept each date out of the table until an operator artifact stated it, and the retrievals that day supplied one per date:

- **2010-11-26 and 2011-11-25.** The sheets defer to Equity Trader Alerts **2010-73** and **2011-54**. Both alerts give a 13:00 regular close and a 17:00 extended close. The 07:00 pre-market open comes from the normal-week sources below. The original operator responses are retained under `alerts/`.
- **2012-10-30.** Equity Trader Alert **2012-45**, "NASDAQ OMX Markets Closed on Tuesday, October 30, 2012 Due to Hurricane Sandy", states the closure unconditionally: "NASDAQ OMX will close all U.S. equity and derivatives exchanges, as well as the NASDAQ/FINRA TRF on Tuesday, October 30th, due to Hurricane Sandy" and "NASDAQ OMX has made the decision to close all of its U.S. equity and derivatives exchanges ... on Tuesday, October 30th". The alert also still serves live from the operator's own page (`id=ETA2012-45`); the Wayback CDX holds no capture of that URL (the store's `cdx_tradernews_eta2012-4x` file shows 44, 46, 47 and 49 captured and 45 absent), which is why the four attempts recorded through 2026-09-27 closed negative, and the sibling alert 2012-47 (a testing notice that runs the production system "in a testing capacity" on the Tuesday) stays out of the record because its language is conditional ("the expected resumption of trading on Wednesday").
- **2025-01-09.** Equity Trader Alert **2025-1**, "Trade Settlement and EX dates for Thursday, January 9, 2025", restates the closure the operator announced in its Equity Trader Alert 2024-86: "As announced in Equity Trader Alert #2024-86, Nasdaq U.S. equities markets, options markets, and the FINRA/Nasdaq TRFs will be closed on Thursday, January 9, 2025, in observance of the passing of President Jimmy Carter", with "Markets Impacted: The Nasdaq Stock Market". The row keys on the 2025-1 replay (Wayback capture `20250122151135`) because the live channel's Trader News redesign serves stale content on replay — the capture of the `id=ETA2024-86` URL at the same archive instant serves alert 2024-85's bytes, which is recorded here so a future pass does not cite that capture for the closure.

**Gaps and residual risks.** December 24, 2012 retains the published
13:00 scalar close. The contemporaneous extended matching boundary remains
tracked in #418. The 2027 trading calendar marks only 2027, and the monthly
review checks for the 2028 operator publication.

### 2010

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2010-01-01 | closed | `Closed` | `NQ-HOL-2010` | T1 | event date 2010-01-01; the sheet prints no session for it |
| 2010-01-18 | closed | `Closed` | `NQ-HOL-2010` | T1 | event date 2010-01-18; the sheet prints no session for it |
| 2010-02-15 | closed | `Closed` | `NQ-HOL-2010` | T1 | event date 2010-02-15; the sheet prints no session for it |
| 2010-04-02 | closed | `Closed` | `NQ-HOL-2010` | T1 | event date 2010-04-02; the sheet prints no session for it |
| 2010-05-31 | closed | `Closed` | `NQ-HOL-2010` | T1 | event date 2010-05-31; the sheet prints no session for it |
| 2010-07-05 | closed | `Closed` | `NQ-HOL-2010` | T1 | event date 2010-07-05; the sheet prints no session for it |
| 2010-09-06 | closed | `Closed` | `NQ-HOL-2010` | T1 | event date 2010-09-06; the sheet prints no session for it |
| 2010-11-25 | closed | `Closed` | `NQ-HOL-2010` | T1 | event date 2010-11-25; the sheet prints no session for it |
| 2010-11-26 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2010-73` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2010-12-24 | closed | `Closed` | `NQ-HOL-2010` | T1 | event date 2010-12-24; the sheet prints no session for it |

### 2011

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2011-01-17 | closed | `Closed` | `NQ-HOL-2011` | T1 | event date 2011-01-17; the sheet prints no session for it |
| 2011-02-21 | closed | `Closed` | `NQ-HOL-2011` | T1 | event date 2011-02-21; the sheet prints no session for it |
| 2011-04-22 | closed | `Closed` | `NQ-HOL-2011` | T1 | event date 2011-04-22; the sheet prints no session for it |
| 2011-05-30 | closed | `Closed` | `NQ-HOL-2011` | T1 | event date 2011-05-30; the sheet prints no session for it |
| 2011-07-04 | closed | `Closed` | `NQ-HOL-2011` | T1 | event date 2011-07-04; the sheet prints no session for it |
| 2011-09-05 | closed | `Closed` | `NQ-HOL-2011` | T1 | event date 2011-09-05; the sheet prints no session for it |
| 2011-11-24 | closed | `Closed` | `NQ-HOL-2011` | T1 | event date 2011-11-24; the sheet prints no session for it |
| 2011-11-25 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2011-54` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2011-12-26 | closed | `Closed` | `NQ-HOL-2011` | T1 | event date 2011-12-26; the sheet prints no session for it |

### 2012

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2012-01-02 | closed | `Closed` | `NQ-HOL-2011` | T1 | event date 2012-01-02; the sheet prints no session for it |
| 2012-01-16 | closed | `Closed` | `NQ-HOL-2011` | T1 | event date 2012-01-16; the sheet prints no session for it |
| 2012-02-20 | closed | `Closed` | `NQ-HOL-2011` | T1 | event date 2012-02-20; the sheet prints no session for it |
| 2012-04-06 | closed | `Closed` | `NQ-HOL-2011` | T1 | event date 2012-04-06; the sheet prints no session for it |
| 2012-05-28 | closed | `Closed` | `NQ-HOL-2011` | T1 | event date 2012-05-28; the sheet prints no session for it |
| 2012-07-03 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-DTN-2012-20` | T1 | Nasdaq’s dated trading session schedule |
| 2012-07-04 | closed | `Closed` | `NQ-HOL-2012` | T1 | event date 2012-07-04; the sheet prints no session for it |
| 2012-09-03 | closed | `Closed` | `NQ-HOL-2012` | T1 | event date 2012-09-03; the sheet prints no session for it |
| 2012-10-29 | closed | `Closed` | `NQ-SANDY-2012` | T1 | event date 2012-10-29; the alert states the closure unconditionally |
| 2012-10-30 | closed | `NASDAQ OMX has made the decision to close all of its U.S. equity and derivatives exchanges, as well as the NASDAQ/FINRA TRF, on Tuesday, October 30th, due to Hurricane Sandy` | `NQ-ETA-2012-45` | T1 | event date 2012-10-30; the operator's own alert states the Tuesday closure unconditionally |
| 2012-11-22 | closed | `Closed` | `NQ-HOL-2012` | T1 | event date 2012-11-22; the sheet prints no session for it |
| 2012-11-23 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-DTN-2012-34` | T1 | Nasdaq’s dated trading session schedule |
| 2012-12-24 | early close | `Early Close - U.S. 1:00 p.m.` | `NQ-HOL-2012` | T1 | event date 2012-12-24; the sheet prints the 1:00 p.m. close and nothing after it |
| 2012-12-25 | closed | `Closed` | `NQ-HOL-2012` | T1 | event date 2012-12-25; the sheet prints no session for it |

### 2013

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2013-01-01 | closed | `Closed` | `NQ-HOL-2013` | T1 | event date 2013-01-01; the sheet prints no session for it |
| 2013-01-21 | closed | `Closed` | `NQ-HOL-2013` | T1 | event date 2013-01-21; the sheet prints no session for it |
| 2013-02-18 | closed | `Closed` | `NQ-HOL-2013` | T1 | event date 2013-02-18; the sheet prints no session for it |
| 2013-03-29 | closed | `Closed` | `NQ-HOL-2013` | T1 | event date 2013-03-29; the sheet prints no session for it |
| 2013-05-27 | closed | `Closed` | `NQ-HOL-2013` | T1 | event date 2013-05-27; the sheet prints no session for it |
| 2013-07-03 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2013-63` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2013-07-04 | closed | `Closed` | `NQ-HOL-2013` | T1 | event date 2013-07-04; the sheet prints no session for it |
| 2013-09-02 | closed | `Closed` | `NQ-HOL-2013` | T1 | event date 2013-09-02; the sheet prints no session for it |
| 2013-11-28 | closed | `Closed` | `NQ-HOL-2013` | T1 | event date 2013-11-28; the sheet prints no session for it |
| 2013-11-29 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-DTN-2013-51` | T1 | Nasdaq’s dated trading session schedule |
| 2013-12-24 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2013-119` | T1 | Nasdaq’s dated day and extended trading rows |
| 2013-12-25 | closed | `Closed` | `NQ-HOL-2013` | T1 | event date 2013-12-25; the sheet prints no session for it |

### 2014

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2014-01-01 | closed | `Closed` | `NQ-HOL-2014` | T1 | event date 2014-01-01; the sheet prints no session for it |
| 2014-01-20 | closed | `Closed` | `NQ-HOL-2014` | T1 | event date 2014-01-20; the sheet prints no session for it |
| 2014-02-17 | closed | `Closed` | `NQ-HOL-2014` | T1 | event date 2014-02-17; the sheet prints no session for it |
| 2014-04-18 | closed | `Closed` | `NQ-HOL-2014` | T1 | event date 2014-04-18; the sheet prints no session for it |
| 2014-05-26 | closed | `Closed` | `NQ-HOL-2014` | T1 | event date 2014-05-26; the sheet prints no session for it |
| 2014-07-03 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2014-43` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2014-07-04 | closed | `Closed` | `NQ-HOL-2014` | T1 | event date 2014-07-04; the sheet prints no session for it |
| 2014-09-01 | closed | `Closed` | `NQ-HOL-2014` | T1 | event date 2014-09-01; the sheet prints no session for it |
| 2014-11-27 | closed | `Closed` | `NQ-HOL-2014` | T1 | event date 2014-11-27; the sheet prints no session for it |
| 2014-11-28 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-DTN-2014-39` | T1 | Nasdaq’s dated trading session schedule |
| 2014-12-24 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2014-127` | T1 | Nasdaq’s dated day and extended trading rows |
| 2014-12-25 | closed | `Closed` | `NQ-HOL-2014` | T1 | event date 2014-12-25; the sheet prints no session for it |

### 2015

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2015-01-01 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2015-01-01; the sheet prints no session for it |
| 2015-01-19 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2015-01-19; the sheet prints no session for it |
| 2015-02-16 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2015-02-16; the sheet prints no session for it |
| 2015-04-03 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2015-04-03; the sheet prints no session for it |
| 2015-05-25 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2015-05-25; the sheet prints no session for it |
| 2015-07-03 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2015-07-03; the sheet prints no session for it |
| 2015-09-07 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2015-09-07; the sheet prints no session for it |
| 2015-11-26 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2015-11-26; the sheet prints no session for it |
| 2015-11-27 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2015-182` | T1 | Nasdaq’s dated trading session schedule |
| 2015-12-24 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-UTP-2015-21` | T1 | Nasdaq’s dated trading session schedule |
| 2015-12-25 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2015-12-25; the sheet prints no session for it |

### 2016

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2016-01-01 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2016-01-01; the sheet prints no session for it |
| 2016-01-18 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2016-01-18; the sheet prints no session for it |
| 2016-02-15 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2016-02-15; the sheet prints no session for it |
| 2016-03-25 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2016-03-25; the sheet prints no session for it |
| 2016-05-30 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2016-05-30; the sheet prints no session for it |
| 2016-07-04 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2016-07-04; the sheet prints no session for it |
| 2016-09-05 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2016-09-05; the sheet prints no session for it |
| 2016-11-24 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2016-11-24; the sheet prints no session for it |
| 2016-11-25 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2016-292` | T1 | Nasdaq’s dated trading session schedule |
| 2016-12-26 | closed | `Closed` | `NQ-HOL-2015` | T1 | event date 2016-12-26; the sheet prints no session for it |

### 2017

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2017-01-02 | closed | `Closed` | `NQ-HOL-2017` | T1 | event date 2017-01-02; the sheet prints no session for it |
| 2017-01-16 | closed | `Closed` | `NQ-HOL-2017` | T1 | event date 2017-01-16; the sheet prints no session for it |
| 2017-02-20 | closed | `Closed` | `NQ-HOL-2017` | T1 | event date 2017-02-20; the sheet prints no session for it |
| 2017-04-14 | closed | `Closed` | `NQ-HOL-2017` | T1 | event date 2017-04-14; the sheet prints no session for it |
| 2017-05-29 | closed | `Closed` | `NQ-HOL-2017` | T1 | event date 2017-05-29; the sheet prints no session for it |
| 2017-07-03 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2017-140` | T1 | Nasdaq’s dated trading session schedule |
| 2017-07-04 | closed | `Closed` | `NQ-HOL-2017` | T1 | event date 2017-07-04; the sheet prints no session for it |
| 2017-09-04 | closed | `Closed` | `NQ-HOL-2017` | T1 | event date 2017-09-04; the sheet prints no session for it |
| 2017-11-23 | closed | `Closed` | `NQ-HOL-2017` | T1 | event date 2017-11-23; the sheet prints no session for it |
| 2017-11-24 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-UTP-2017-13` | T1 | Nasdaq’s dated trading session schedule |
| 2017-12-25 | closed | `Closed` | `NQ-HOL-2017` | T1 | event date 2017-12-25; the sheet prints no session for it |

### 2018

The annual sheet predates the National Day of Mourning. Nasdaq’s later alert
states that “Nasdaq U.S. equities and options markets will be closed on
Wednesday, December 5, 2018”. The capture is in
`reviews/2026-12-27-sweep/us_equities/ETA2018-98.html`.

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2018-01-01 | closed | `Closed` | `NQ-HOL-2018` | T1 | event date 2018-01-01; the sheet prints no session for it |
| 2018-01-15 | closed | `Closed` | `NQ-HOL-2018` | T1 | event date 2018-01-15; the sheet prints no session for it |
| 2018-02-19 | closed | `Closed` | `NQ-HOL-2018` | T1 | event date 2018-02-19; the sheet prints no session for it |
| 2018-03-30 | closed | `Closed` | `NQ-HOL-2018` | T1 | event date 2018-03-30; the sheet prints no session for it |
| 2018-05-28 | closed | `Closed` | `NQ-HOL-2018` | T1 | event date 2018-05-28; the sheet prints no session for it |
| 2018-07-03 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2018-49` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2018-07-04 | closed | `Closed` | `NQ-HOL-2018` | T1 | event date 2018-07-04; the sheet prints no session for it |
| 2018-09-03 | closed | `Closed` | `NQ-HOL-2018` | T1 | event date 2018-09-03; the sheet prints no session for it |
| 2018-11-22 | closed | `Closed` | `NQ-HOL-2018` | T1 | event date 2018-11-22; the sheet prints no session for it |
| 2018-11-23 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2018-92` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2018-12-05 | closed | `Closed` | `NQ-ETA-2018-98` | T1 | National Day of Mourning |
| 2018-12-24 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-UTP-2018-17` | T1 | Nasdaq’s dated trading session schedule |
| 2018-12-25 | closed | `Closed` | `NQ-HOL-2018` | T1 | event date 2018-12-25; the sheet prints no session for it |

### 2019

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2019-01-01 | closed | `Closed` | `NQ-HOL-2019` | T1 | event date 2019-01-01; the sheet prints no session for it |
| 2019-01-21 | closed | `Closed` | `NQ-HOL-2019` | T1 | event date 2019-01-21; the sheet prints no session for it |
| 2019-02-18 | closed | `Closed` | `NQ-HOL-2019` | T1 | event date 2019-02-18; the sheet prints no session for it |
| 2019-04-19 | closed | `Closed` | `NQ-HOL-2019` | T1 | event date 2019-04-19; the sheet prints no session for it |
| 2019-05-27 | closed | `Closed` | `NQ-HOL-2019` | T1 | event date 2019-05-27; the sheet prints no session for it |
| 2019-07-03 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2019-50` | T1 | Nasdaq’s dated trading session schedule |
| 2019-07-04 | closed | `Closed` | `NQ-HOL-2019` | T1 | event date 2019-07-04; the sheet prints no session for it |
| 2019-09-02 | closed | `Closed` | `NQ-HOL-2019` | T1 | event date 2019-09-02; the sheet prints no session for it |
| 2019-11-28 | closed | `Closed` | `NQ-HOL-2019` | T1 | event date 2019-11-28; the sheet prints no session for it |
| 2019-11-29 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2019-87` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2019-12-24 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2019-93` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2019-12-25 | closed | `Closed` | `NQ-HOL-2019` | T1 | event date 2019-12-25; the sheet prints no session for it |

### 2020

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2020-01-01 | closed | `Closed` | `NQ-HOL-2020` | T1 | event date 2020-01-01; the sheet prints no session for it |
| 2020-01-20 | closed | `Closed` | `NQ-HOL-2020` | T1 | event date 2020-01-20; the sheet prints no session for it |
| 2020-02-17 | closed | `Closed` | `NQ-HOL-2020` | T1 | event date 2020-02-17; the sheet prints no session for it |
| 2020-04-10 | closed | `Closed` | `NQ-HOL-2020` | T1 | event date 2020-04-10; the sheet prints no session for it |
| 2020-05-25 | closed | `Closed` | `NQ-HOL-2020` | T1 | event date 2020-05-25; the sheet prints no session for it |
| 2020-07-03 | closed | `Closed` | `NQ-HOL-2020` | T1 | event date 2020-07-03; the sheet prints no session for it |
| 2020-09-07 | closed | `Closed` | `NQ-HOL-2020` | T1 | event date 2020-09-07; the sheet prints no session for it |
| 2020-11-26 | closed | `Closed` | `NQ-HOL-2020` | T1 | event date 2020-11-26; the sheet prints no session for it |
| 2020-11-27 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2020-76` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2020-12-24 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2020-85` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2020-12-25 | closed | `Closed` | `NQ-HOL-2020` | T1 | event date 2020-12-25; the sheet prints no session for it |

### 2021

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2021-01-01 | closed | `Closed` | `NQ-HOL-2021` | T1 | event date 2021-01-01; the sheet prints no session for it |
| 2021-01-18 | closed | `Closed` | `NQ-HOL-2021` | T1 | event date 2021-01-18; the sheet prints no session for it |
| 2021-02-15 | closed | `Closed` | `NQ-HOL-2021` | T1 | event date 2021-02-15; the sheet prints no session for it |
| 2021-04-02 | closed | `Closed` | `NQ-HOL-2021` | T1 | event date 2021-04-02; the sheet prints no session for it |
| 2021-05-31 | closed | `Closed` | `NQ-HOL-2021` | T1 | event date 2021-05-31; the sheet prints no session for it |
| 2021-07-05 | closed | `Closed` | `NQ-HOL-2021` | T1 | event date 2021-07-05; the sheet prints no session for it |
| 2021-09-06 | closed | `Closed` | `NQ-HOL-2021` | T1 | event date 2021-09-06; the sheet prints no session for it |
| 2021-11-25 | closed | `Closed` | `NQ-HOL-2021` | T1 | event date 2021-11-25; the sheet prints no session for it |
| 2021-11-26 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-UTP-2021-15` | T1 | Nasdaq’s dated trading session schedule |
| 2021-12-24 | closed | `Closed` | `NQ-HOL-2021` | T1 | event date 2021-12-24; the sheet prints no session for it |

### 2022

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2022-01-17 | closed | `Closed` | `NQ-HOL-2022` | T1 | event date 2022-01-17; the sheet prints no session for it |
| 2022-02-21 | closed | `Closed` | `NQ-HOL-2022` | T1 | event date 2022-02-21; the sheet prints no session for it |
| 2022-04-15 | closed | `Closed` | `NQ-HOL-2022` | T1 | event date 2022-04-15; the sheet prints no session for it |
| 2022-05-30 | closed | `Closed` | `NQ-HOL-2022` | T1 | event date 2022-05-30; the sheet prints no session for it |
| 2022-06-20 | closed | `Closed` | `NQ-HOL-2022` | T1 | event date 2022-06-20; the sheet prints no session for it |
| 2022-07-04 | closed | `Closed` | `NQ-HOL-2022` | T1 | event date 2022-07-04; the sheet prints no session for it |
| 2022-09-05 | closed | `Closed` | `NQ-HOL-2022` | T1 | event date 2022-09-05; the sheet prints no session for it |
| 2022-11-24 | closed | `Closed` | `NQ-HOL-2022` | T1 | event date 2022-11-24; the sheet prints no session for it |
| 2022-11-25 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2022-99` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2022-12-26 | closed | `Closed` | `NQ-HOL-2022` | T1 | event date 2022-12-26; the sheet prints no session for it |

### 2023

Nasdaq Equity Trader Alert 2023-26 confirms the Monday, July 3 early
close. The trading session table in UTP 2023-11 specifies “9:30 a.m. to
1:00 p.m.” and “1:00 p.m. to 5:00 p.m.” for regular and extended trading.
The separate transmission schedule does not determine the session close.
Both notices are archived in `reviews/2026-12-27-sweep/us_equities/`.

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2023-01-02 | closed | `Closed` | `NQ-HOL-2023` | T1 | event date 2023-01-02; the sheet prints no session for it |
| 2023-01-16 | closed | `Closed` | `NQ-HOL-2023` | T1 | event date 2023-01-16; the sheet prints no session for it |
| 2023-02-20 | closed | `Closed` | `NQ-HOL-2023` | T1 | event date 2023-02-20; the sheet prints no session for it |
| 2023-04-07 | closed | `Closed` | `NQ-HOL-2023` | T1 | event date 2023-04-07; the sheet prints no session for it |
| 2023-05-29 | closed | `Closed` | `NQ-HOL-2023` | T1 | event date 2023-05-29; the sheet prints no session for it |
| 2023-06-19 | closed | `Closed` | `NQ-HOL-2023` | T1 | event date 2023-06-19; the sheet prints no session for it |
| 2023-07-03 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-UTP-2023-11` | T1 | Nasdaq trading session table, confirmed by `NQ-ETA-2023-26` |
| 2023-07-04 | closed | `Closed` | `NQ-HOL-2023` | T1 | event date 2023-07-04; the sheet prints no session for it |
| 2023-09-04 | closed | `Closed` | `NQ-HOL-2023` | T1 | event date 2023-09-04; the sheet prints no session for it |
| 2023-11-23 | closed | `Closed` | `NQ-HOL-2023` | T1 | event date 2023-11-23; the sheet prints no session for it |
| 2023-11-24 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2023-61` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2023-12-25 | closed | `Closed` | `NQ-HOL-2023` | T1 | event date 2023-12-25; the sheet prints no session for it |

### 2024

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2024-01-01 | closed | `Closed` | `NQ-HOL-2024` | T1 | event date 2024-01-01; the sheet prints no session for it |
| 2024-01-15 | closed | `Closed` | `NQ-HOL-2024` | T1 | event date 2024-01-15; the sheet prints no session for it |
| 2024-02-19 | closed | `Closed` | `NQ-HOL-2024` | T1 | event date 2024-02-19; the sheet prints no session for it |
| 2024-03-29 | closed | `Closed` | `NQ-HOL-2024` | T1 | event date 2024-03-29; the sheet prints no session for it |
| 2024-05-27 | closed | `Closed` | `NQ-HOL-2024` | T1 | event date 2024-05-27; the sheet prints no session for it |
| 2024-06-19 | closed | `Closed` | `NQ-HOL-2024` | T1 | event date 2024-06-19; the sheet prints no session for it |
| 2024-07-03 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-UTP-2024-09` | T1 | Nasdaq’s dated trading session schedule |
| 2024-07-04 | closed | `Closed` | `NQ-HOL-2024` | T1 | event date 2024-07-04; the sheet prints no session for it |
| 2024-09-02 | closed | `Closed` | `NQ-HOL-2024` | T1 | event date 2024-09-02; the sheet prints no session for it |
| 2024-11-28 | closed | `Closed` | `NQ-HOL-2024` | T1 | event date 2024-11-28; the sheet prints no session for it |
| 2024-11-29 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2024-77` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2024-12-24 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2024-84` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2024-12-25 | closed | `Closed` | `NQ-HOL-2024` | T1 | event date 2024-12-25; the sheet prints no session for it |

### 2025

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2025-01-01 | closed | `Closed` | `NQ-HOL-2025` | T1 | event date 2025-01-01; the sheet prints no session for it |
| 2025-01-09 | closed | `As announced in Equity Trader Alert #2024-86, Nasdaq U.S. equities markets, options markets, and the FINRA/Nasdaq TRFs will be closed on Thursday, January 9, 2025, in observance of the passing of President Jimmy Carter` | `NQ-ETA-2025-1` | T1 | event date 2025-01-09; the operator's own alert states the closure in session language (Markets Impacted: The Nasdaq Stock Market) |
| 2025-01-20 | closed | `Closed` | `NQ-HOL-2025` | T1 | event date 2025-01-20; the sheet prints no session for it |
| 2025-02-17 | closed | `Closed` | `NQ-HOL-2025` | T1 | event date 2025-02-17; the sheet prints no session for it |
| 2025-04-18 | closed | `Closed` | `NQ-HOL-2025` | T1 | event date 2025-04-18; the sheet prints no session for it |
| 2025-05-26 | closed | `Closed` | `NQ-HOL-2025` | T1 | event date 2025-05-26; the sheet prints no session for it |
| 2025-06-19 | closed | `Closed` | `NQ-HOL-2025` | T1 | event date 2025-06-19; the sheet prints no session for it |
| 2025-07-03 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-UTP-2025-14` | T1 | Nasdaq’s dated trading session schedule |
| 2025-07-04 | closed | `Closed` | `NQ-HOL-2025` | T1 | event date 2025-07-04; the sheet prints no session for it |
| 2025-09-01 | closed | `Closed` | `NQ-HOL-2025` | T1 | event date 2025-09-01; the sheet prints no session for it |
| 2025-11-27 | closed | `Closed` | `NQ-HOL-2025` | T1 | event date 2025-11-27; the sheet prints no session for it |
| 2025-11-28 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2025-92` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2025-12-24 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2025-99` | T1 | Nasdaq’s dated trading session schedule |
| 2025-12-25 | closed | `Closed` | `NQ-HOL-2025` | T1 | event date 2025-12-25; the sheet prints no session for it |

### 2026

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2026-01-01 | closed | `Closed` | `NQ-HOL-2026` | T1 | event date 2026-01-01; the sheet prints no session for it |
| 2026-01-19 | closed | `Closed` | `NQ-HOL-2026` | T1 | event date 2026-01-19; the sheet prints no session for it |
| 2026-02-16 | closed | `Closed` | `NQ-HOL-2026` | T1 | event date 2026-02-16; the sheet prints no session for it |
| 2026-04-03 | closed | `Closed` | `NQ-HOL-2026` | T1 | event date 2026-04-03; the sheet prints no session for it |
| 2026-05-25 | closed | `Closed` | `NQ-HOL-2026` | T1 | event date 2026-05-25; the sheet prints no session for it |
| 2026-06-19 | closed | `Closed` | `NQ-HOL-2026` | T1 | event date 2026-06-19; the sheet prints no session for it |
| 2026-07-03 | closed | `Closed` | `NQ-HOL-2026` | T1 | event date 2026-07-03; the sheet prints no session for it |
| 2026-09-07 | closed | `Closed` | `NQ-HOL-2026` | T1 | event date 2026-09-07; the sheet prints no session for it |
| 2026-11-26 | closed | `Closed` | `NQ-HOL-2026` | T1 | event date 2026-11-26; the sheet prints no session for it |
| 2026-11-27 | replacement blocks | regular close 13:00 ET and extended close 17:00 ET | `NQ-ETA-2026-69` | T1 | Nasdaq day and extended session rows in the dated operator alert |
| 2026-12-24 | replacement blocks | preceding night 21:00–03:55 ET; regular close 13:00 ET; extended close 17:00 ET | `NQ-HOL-2026` | T1 | Annual designation, SR-NASDAQ-2022-069 standing close, and production Night Session rules |
| 2026-12-25 | closed | `Closed` | `NQ-HOL-2026` | T1 | event date 2026-12-25; the sheet prints no session for it |

### 2027

The PDF uses filled orange circles for exchange holidays and an outlined orange circle for the 13:00 ET market close. December 31 is an index-review marker outside the holidays legend.

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2027-01-01 | closed | exchange holiday | `NQ-HOL-2027` | T1 | filled orange exchange-holiday marker |
| 2027-01-18 | closed | exchange holiday | `NQ-HOL-2027` | T1 | filled orange exchange-holiday marker |
| 2027-02-15 | closed | exchange holiday | `NQ-HOL-2027` | T1 | filled orange exchange-holiday marker |
| 2027-03-26 | closed | exchange holiday | `NQ-HOL-2027` | T1 | filled orange exchange-holiday marker |
| 2027-05-31 | closed | exchange holiday | `NQ-HOL-2027` | T1 | filled orange exchange-holiday marker |
| 2027-06-18 | closed | exchange holiday | `NQ-HOL-2027` | T1 | filled orange exchange-holiday marker |
| 2027-07-05 | closed | exchange holiday | `NQ-HOL-2027` | T1 | filled orange exchange-holiday marker |
| 2027-09-06 | closed | exchange holiday | `NQ-HOL-2027` | T1 | filled orange exchange-holiday marker |
| 2027-11-25 | closed | exchange holiday | `NQ-HOL-2027` | T1 | filled orange exchange-holiday marker |
| 2027-11-26 | replacement blocks | preceding night 21:00–03:55 ET; regular close 13:00 ET; extended close 17:00 ET | `NQ-HOL-2027` | T1 | Annual designation, SR-NASDAQ-2022-069 standing close, and production Night Session rules |
| 2027-12-24 | closed | exchange holiday | `NQ-HOL-2027` | T1 | filled orange exchange-holiday marker |

### Documents

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `ETA2026-79` | 2026-12-24..2027-01-03 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2026-79> | retrieved 2026-12-19 UTC (`reviews/2026-12-19-sweep/us_equities/ETA2026-79.html`) | T1 | `8ad96c276b05a6a2e09ad66472b50bff12d74c5519b48cb965de28dcb75e87b4` |
| `NQ-HOL-2010` | 2010-01-01 .. 2010-12-31 | <https://web.archive.org/web/20101005102049id_/https://nasdaqtrader.com/Trader.aspx?id=Calendar> | captured 2010-10-05, retrieved 2026-09-27 | T1 | `1b2ff2f4bcc789aff160c74d1d0562bc2006e6feb3f303aa851c1a9ebdda064a` |
| `NQ-HOL-2011` | 2011-01-01 .. 2012-12-31 | <https://web.archive.org/web/20111219004705id_/https://www.nasdaqtrader.com/Trader.aspx?id=Calendar> | captured 2011-12-19, retrieved 2026-09-27 | T1 | `4b09e9145e119ac20f3b81621035c9047f69951578811198ca9ffd0fde197864` |
| `NQ-HOL-2012` | 2012-01-01 .. 2012-12-31 | <https://web.archive.org/web/20121224035751id_/https://www.nasdaqtrader.com/Trader.aspx?id=Calendar> | captured 2012-12-24, retrieved 2026-09-27 | T1 | `3e1c9fe3fa051591bcb88378aa456ca2a2a5597b80aa30d2e1bbb215579a6080` |
| `NQ-HOL-2013` | 2013-01-01 .. 2013-12-31 | <https://web.archive.org/web/20131115174606id_/https://www.nasdaqtrader.com/Trader.aspx?id=Calendar> | captured 2013-11-15, retrieved 2026-09-27 | T1 | `2806df949fc5391a488c735956143d0e23fefa8406bbfba53cc01e0b06a50546` |
| `NQ-HOL-2014` | 2014-01-01 .. 2014-12-31 | <https://web.archive.org/web/20141230075257id_/https://www.nasdaqtrader.com/Trader.aspx?id=Calendar> | captured 2014-12-30, retrieved 2026-09-27 | T1 | `86a492fc29e1332fdd91860b5823ded5becd9965d239e21ff9554fafb23f188c` |
| `NQ-HOL-2015` | 2015-01-01 .. 2016-12-31 | <https://web.archive.org/web/20151231131937id_/https://www.nasdaqtrader.com/Trader.aspx?id=Calendar> | captured 2015-12-31, retrieved 2026-09-27 | T1 | `91edeba7820084a4b4b1bf687110fb6c1485d4e0b72454f35a38b6d9b16c5999` |
| `NQ-HOL-2017` | 2016-12-26 .. 2017-12-31 | <https://web.archive.org/web/20161221145852id_/https://www.nasdaqtrader.com/Trader.aspx?id=Calendar> | captured 2016-12-21, retrieved 2026-09-27 | T1 | `643f0d373e405990d80865b4d6122ed2ae3901be2e296777007b57e10faa9dfe` |
| `NQ-HOL-2018` | 2017-12-25 .. 2018-12-31 | <https://web.archive.org/web/20171226142407id_/https://www.nasdaqtrader.com/Trader.aspx?id=Calendar> | captured 2017-12-26, retrieved 2026-09-27 | T1 | `002fbc7f18fd55d49839f99cc6a8f961c5bfd8df500e26c1f55e6d76766893da` |
| `NQ-HOL-2019` | 2018-12-24 .. 2019-12-31 | <https://web.archive.org/web/20181226231700id_/https://www.nasdaqtrader.com/Trader.aspx?id=Calendar> | captured 2018-12-26, retrieved 2026-09-27 | T1 | `e52f480be17e8f305ec1fbadb19d62c4b8a0ee80d4ff13872e76b4651b1350cd` |
| `NQ-HOL-2020` | 2020-01-01 .. 2020-12-31 | <https://web.archive.org/web/20200704055213id_/https://www.nasdaqtrader.com/trader.aspx?id=calendar> | captured 2020-07-04, retrieved 2026-09-27 | T1 | `92b78f1c9027361c652a6d9d8683a32a5f9d48f4afdffdda866a85a2c616f3e7` |
| `NQ-HOL-2021` | 2020-12-24 .. 2021-12-31 | <https://web.archive.org/web/20201224000133id_/https://www.nasdaqtrader.com/Trader.aspx?id=Calendar> | captured 2020-12-24, retrieved 2026-09-27 | T1 | `2481d7f5acef0d8e19a92c80e4439e9cd4a69ae40312f97f8a4433f53bd49f22` |
| `NQ-HOL-2022` | 2021-12-24 .. 2022-12-31 | <https://web.archive.org/web/20211230181846id_/https://www.nasdaqtrader.com/Trader.aspx?id=Calendar> | captured 2021-12-30, retrieved 2026-09-27 | T1 | `9c7620406827968ec7953aa095e8d042a60b8e5b6c5571aa571f06c103ed2656` |
| `NQ-ETA-2023-26` | 2023-07-03..2023-07-04 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2023-26> | retrieved 2026-12-27 UTC | T1 | `28776ddb31c8ffe37625c2d6138a3357a9c53d6056b8fe53e8a1b5aedf8b7d4b` |
| `NQ-UTP-2023-11` | 2023-07-03..2023-07-04 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=UTP2023-11> | retrieved 2026-12-27 UTC | T1 | `6d363df6f2f19fb2abf73038be18a92f78c573fd71ad4df1db3ffc23a0afdca6` |
| `NQ-HOL-2023` | 2022-11-25 .. 2023-12-31 | <https://web.archive.org/web/20221231173848id_/https://www.nasdaqtrader.com/Trader.aspx?id=Calendar> | captured 2022-12-31, retrieved 2026-09-27 | T1 | `5c8d7a83c46515bdc8e4a9cda722917973ec4c5d5a728fcf8b406a5e89945c07` |
| `NQ-HOL-2024` | 2023-12-25 .. 2024-12-31 | <https://web.archive.org/web/20231225031448id_/https://www.nasdaqtrader.com/Trader.aspx?id=Calendar> | captured 2023-12-25, retrieved 2026-09-27 | T1 | `0c82875d72990b681343f55a3ca594a648bc42332ad22e528838bd0c820d1bc0` |
| `NQ-HOL-2025` | 2024-12-29 .. 2025-12-31 | <https://web.archive.org/web/20241229150248id_/https://www.nasdaqtrader.com/Trader.aspx?id=Calendar> | captured 2024-12-29, retrieved 2026-09-27 | T1 | `8b57f45eb7cc7e6aa373591d48be9b2e77ff3319500c107a0caebff9d2f32db9` |
| `NQ-HOL-2026` | 2026-01-01 .. 2026-12-31 | <https://www.nasdaqtrader.com/trader.aspx?id=calendar> | retrieved 2026-09-27 | T1 | `47db9c37c67e3bd095a5e596b02bf61b3ca3d49de48f45a9d4c7e3de5745270a` |
| `NQ-HOL-2027` | 2027-01-01 .. 2027-12-31 | <https://www.nasdaq.com/docs/2027-trading-calendar> | retrieved 2026-11-27 | T1 | `9f751f5b9fdacebffbeab1c87b03d368cf92659c1fc7df2a28b3b72614a3a57b` |
| `NQ-ETA-2013-63` | 2013-07-03 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2013-63> | retrieved 2026-12-10 23:42 UTC | T1 | `d782fcd54a661ee3ba1b9741b789eab6558029c3b4561c1bf7e8223ccaaa6e25` |
| `NQ-ETA-2014-43` | 2014-07-03 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2014-43> | retrieved 2026-12-10 23:42 UTC | T1 | `6746024a01b63eb0695bdf6c4f99ee14181f9272d5acf080d23e095e75aadb0a` |
| `NQ-ETA-2018-49` | 2018-07-03 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2018-49> | retrieved 2026-12-10 23:42 UTC | T1 | `a763629f9ea32ceab5cafa2481f446acdd42efabb9bfa7e5deb3c7b9b644aada` |
| `NQ-ETA-2018-92` | 2018-11-23 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2018-92> | retrieved 2026-12-10 23:42 UTC | T1 | `c3446f84fd0ceadc81db279cf9687a750788148591dde2bc29afe171280d5a48` |
| `NQ-ETA-2019-87` | 2019-11-29 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2019-87> | retrieved 2026-12-10 23:42 UTC | T1 | `dbe342d55349670201667d2eaeda6d9d6043f31046cd6fbdf7d8f70cba8eb0b8` |
| `NQ-ETA-2019-93` | 2019-12-24 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2019-93> | retrieved 2026-12-10 23:42 UTC | T1 | `af918865a7b59805c62a2913a593bbd419d2fe07e54926170d2d5e62a2c96c99` |
| `NQ-ETA-2020-76` | 2020-11-27 | <https://classic.nasdaqtrader.com/TraderNews.aspx?id=ETA+2020-76> | retrieved 2026-12-10 23:42 UTC | T1 | `9efcfd28429c8cdc5aa4c53a79e0d739c7b5841f01437007018cd1ea94cbac11` |
| `NQ-ETA-2020-85` | 2020-12-24 | <https://classic.nasdaqtrader.com/TraderNews.aspx?id=ETA2020-85> | retrieved 2026-12-10 23:42 UTC | T1 | `11b14dd9f8e8013750ff074659bd38f37689d6441719e455ddf2079fabd4e8af` |
| `NQ-ETA-2022-99` | 2022-11-25 | <https://classic.nasdaqtrader.com/TraderNews.aspx?id=ETA2022-99> | retrieved 2026-12-10 23:42 UTC | T1 | `6521d5237c1747f5094932463be167480c9f1cc6556de6e413c7a516e54cecd6` |
| `NQ-ETA-2023-61` | 2023-11-24 | <https://classic.nasdaqtrader.com/TraderNews.aspx?id=ETA2023-61> | retrieved 2026-12-10 23:42 UTC | T1 | `f9918fa9b1b97d735f34438d9dff587b180f67020448bf377a2bce393a522165` |
| `NQ-ETA-2024-77` | 2024-11-29 | <https://classic.nasdaqtrader.com/TraderNews.aspx?id=ETA2024-77> | retrieved 2026-12-10 23:42 UTC | T1 | `07354c88b6223b633dd5980287b1aaa5077a7135e686a434b3f930b79f81528b` |
| `NQ-ETA-2024-84` | 2024-12-24 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2024-84> | retrieved 2026-12-10 23:42 UTC | T1 | `5837612a54189a2430e334ef79d539884fe0b0789ed8717775d609a7a7ad7c7e` |
| `NQ-ETA-2025-92` | 2025-11-28 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2025-92> | retrieved 2026-12-10 23:42 UTC | T1 | `a98532472718683dc33e25a84935c831442fee6ff3acc8e6ad0f15b7e50b39ce` |
| `NQ-ETA-2026-69` | 2026-11-27 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2026-69> | retrieved 2026-11-27 | T1 | `5bb15073c78682748be94ba222fb26570821e75b6a928ebb5a39df2ac9d4953e` |
| `NQ-SANDY-2012` | 2012-10-29 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2012-44> | captured 2012-10-29, retrieved 2026-09-27 | T1 | `04ff48074681a33f0a14e59411c75ffd34604b806955bdcaa60bad4f0f2a33cc` |
| `NQ-ETA-2010-73` | 2010-11-26 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2010-73> (Equity Trader Alert 2010-73) | retrieved 2026-10-09 21:51:36 UTC | T1 | `6ac1373ee80378093980bb7055da31b2cadccba8fc0b0a7ce1fb34fa6d09c067` |
| `NQ-ETA-2011-54` | 2011-11-25 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2011-54> (Equity Trader Alert 2011-54) | retrieved 2026-10-09 21:52:22 UTC | T1 | `114764e42c4f2836bf778f97110cc6d4af3cdd6d21afa864c0d85fb65df1beaa` |
| `NQ-ETA-2012-45` | 2012-10-30 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2012-45> (Equity Trader Alert 2012-45) | retrieved 2026-10-09 21:54:29 UTC | T1 | `fe72697caf66eabbca2588e53ed964518556c23b14a86f214a059f5948bdf73b` |
| `NQ-ETA-2025-1` | 2025-01-09 | <https://web.archive.org/web/20250122151135id_/https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2025-1> (Equity Trader Alert 2025-1) | Wayback `id_` replay of capture `20250122151135`, retrieved 2026-10-09 UTC | T1 | `215ac9d1476fad2cd32318868bfc840904dfc2d9d5dd5f18d02dea80b33ca992` |
| `NQ-NW-2010-008` | 2010-01-15 .. 2013-03-17 (the in-force rulebook text the filing quotes; Normal-week envelope rows) | <https://www.federalregister.gov/documents/full_text/text/2010/02/23/2010-3394.txt> | retrieved 2026-09-30 | T1 | `8773a28b348bfcca3730a4229fba69516f937ae0a4da5dc6357a6636cfbcfe12` |
| `NQ-NW-2012-1285` | 2012-01-24 .. 2013-03-17 (the Rule 4120(b)(4) footnote; Normal-week rows) | <https://www.federalregister.gov/documents/full_text/text/2012/01/24/2012-1285.txt> | retrieved 2026-09-30 | T1 | `c986d71f5581694b153d114ba7687086414485006cd3b3735dccf4b6f850c6b6` |
| `NQ-NW-2012-5367` | 2012-03-06 .. 2013-03-17 (the Rule 4120(b)(4) footnote; Normal-week corroboration) | <https://www.federalregister.gov/documents/full_text/text/2012/03/06/2012-5367.txt> | retrieved 2026-09-30 | T1 | `72e8461f11b44c14e999e51f177e27c3a563b3cbcba2b3423f8058daa2ab6c76` |
| `NQ-NW-2012-21815` | 2012-09-05 .. 2013-03-17 (the Rule 4120(b)(4) footnote; Normal-week corroboration) | <https://www.federalregister.gov/documents/full_text/text/2012/09/05/2012-21815.txt> | retrieved 2026-09-30 | T1 | `dc16205617f178dd2ea1f56d8ced9489acb86d9ea2cacce3bb5c4b9f28935829` |
| `NQ-NW-2012-26253` | 2012-10-25 .. 2013-03-17 (the Rule 4120(b)(4) footnote; Normal-week corroboration) | <https://www.federalregister.gov/documents/full_text/text/2012/10/25/2012-26253.txt> | retrieved 2026-09-30 | T1 | `67bac20d532718052b3b5a79d23e2b04812ec46a4e9a5690349fa74d4fb8d5fa` |
| `NQ-NW-2012-PAGE-20120325` | 2012-03-25 .. 2013-03-17 (the pre-2013 Trading Hours page; Normal-week rows) | <https://web.archive.org/web/20120325161230id_/http://www.nasdaqomx.com/trading/marketplaces/tradinghours/> | Wayback `id_` replay of capture `20120325161230`, retrieved 2026-09-30 | T1 | `a79bb35c8fd5dd04a1dc450297df8f89afc00da17bc8c0035306539f70b77d10` |
| `NQ-NW-2012-PAGE-20120506` | 2012-05-06 .. 2013-03-17 (the pre-2013 Trading Hours page; Normal-week corroboration) | <https://web.archive.org/web/20120506131531id_/http://www.nasdaqomx.com/trading/marketplaces/tradinghours/> | Wayback `id_` replay of capture `20120506131531`, retrieved 2026-09-30 | T1 | `a1b8c6dc6ef6f8976cbbc6fb8815b216c27eba146a76ef26095d3ad4d684d6ae` |
| `NQ-NW-2012-PAGE-20120922` | 2012-09-22 .. 2013-03-17 (the pre-2013 Trading Hours page; Normal-week corroboration) | <https://web.archive.org/web/20120922200838id_/http://www.nasdaqomx.com/trading/marketplaces/tradinghours/> | Wayback `id_` replay of capture `20120922200838`, retrieved 2026-09-30 | T1 | `aea6d39bf6d8ef5f86adca4e75310cbe53200d5e10d67b07c3f611302bc6eaf3` |
| `NQ-NW-2012-PAGE-20120924` | 2012-09-24 .. 2013-03-17 (the pre-2013 Trading Hours page; Normal-week corroboration) | <https://web.archive.org/web/20120924001331id_/http://www.nasdaqomx.com/trading/marketplaces/tradinghours/> | Wayback `id_` replay of capture `20120924001331`, retrieved 2026-09-30 | T1 | `5b8b945d0f280e9a7e78261f9e31893b48d547d490e93a2f4bb20679453afb4c` |
| `NQ-NW-2012-PAGE-20121005` | 2012-10-05 .. 2013-03-17 (the pre-2013 Trading Hours page; Normal-week corroboration) | <https://web.archive.org/web/20121005120912id_/http://www.nasdaqomx.com/trading/marketplaces/tradinghours/> | Wayback `id_` replay of capture `20121005120912`, retrieved 2026-09-30 | T1 | `a0edbe4d3d3b57a9deddf466c7197224337cf355e83cb546be4b517998eb14c6` |
| `NQ-NW-2013-04614` | 2013-02-28 .. 2013-03-17 (the Rule 4120(b)(4) footnote; Normal-week corroboration) | <https://www.federalregister.gov/documents/full_text/text/2013/02/28/2013-04614.txt> | retrieved 2026-09-30 | T1 | `3bcf140b8fff571c2bd18ec77286cd244e8328f3f81650540629f36155093ef5` |
| `NQ-NW-2013-033-NOTICE` | 2013-03-05 .. 2013-03-17 (the outgoing three-session statement; Normal-week rows) | <https://www.federalregister.gov/documents/full_text/text/2013/03/21/2013-06479.txt> | retrieved 2026-09-30 | T1 | `41d83bdf0e3ad7c70efc66a9de79877b64632487709d142126eb6b3221f94c72` |
| `NQ-NW-2013-033-FILING` | 2013-03-05 .. 2013-03-17 (the marked Rule 4120(b)(4)(B) text and the implementation day; Normal-week rows) | <https://web.archive.org/web/20210115152527id_/https://listingcenter.nasdaq.com/assets/rulebook/nasdaq/filings/SR-NASDAQ-2013-033.pdf> | Wayback `id_` replay of capture `20210115152527`, retrieved 2026-09-30 | T1 | `fe71e4f64fff33fbe6d4fb54619b60a261570b4ccf209f15eef3825c570cafc8` |
| `NQ-NW-2013-13998` | no rows keyed (the conforming filing to "the 4 a.m. Filing"; rule 4120(c)(7)(B) "7 a.m." to "4:00 a.m."; Normal-week bounded-search record) | <https://www.federalregister.gov/documents/full_text/text/2013/06/13/2013-13998.txt> | retrieved 2026-09-30 | T1 | `db82e74989cc1950a094ef217b751b3f1cd0a0d4b5735cbeabfa612f20f06e90` |
| `NASDAQ-SYS-2010-A` | no rows keyed (the 2010 systems-hours inventory; Normal-week bounded-search record) | <https://web.archive.org/web/20100101193510id_/http://nasdaqtrader.com/content/TechnicalSupport/nasdaq_sys_hours.pdf> | Wayback `id_` replay of capture `20100101193510`, retrieved 2026-09-30 04:52 UTC | T1 | `57a5d35d99f03690814c2c74157fc5a2b2417b964e03cd3a1adae2803f4d8c81` |
| `NASDAQ-SYS-2010-B` | no rows keyed (the December 2010 edition, doc code Q10-0079; Normal-week bounded-search record) | <https://web.archive.org/web/20101230180554id_/http://ftp.nasdaqtrader.com/content/TechnicalSupport/nasdaq_sys_hours.pdf> | Wayback `id_` replay of capture `20101230180554`, retrieved 2026-09-30 04:52 UTC | T1 | `062e5fda19370bdf65abc22f2de32147df8b68566c4888355fcfa10cd5d80799` |
| `NQ-NIGHT-ETA2026-64` | no rows keyed (October production announcement for the December 6 expansion) | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2026-64> | retrieved 2026-11-14 07:12 UTC | T1 | `4ad899e0b4b13627027ccc7cada889abb23c66baca9933bda15ca67324668714` |
| `NQ-NIGHT-ETA2026-72` | 2026-12-06 (production matching and connectivity hours) | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2026-72> | retrieved 2026-12-10 | T1 | `15424724b39448af17d380e0697045684f2781af716aa66269ae3b8fcded9cb3` |
| `NQ-NIGHT-ETA2026-77` | 2026-12-06 (production launch reminder) | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2026-77> | retrieved 2026-12-10 | T1 | `d3f70f575501b633469426ff81cd36d2ceccc96eba145575cbed4a88907c6de0` |
| `NQ-NIGHT-SEC-34-107074` | 2026-12-06 (readiness filing and operative date) | <https://www.sec.gov/files/rules/sro/nasdaq/2026/34-107074.pdf> | retrieved 2026-12-10 | T1 | `3f036f54661423c2923757f04dcc7b33fedb611e63d0d032fc433a72177e406e` |
| `NQ-NIGHT-FR-2026-24965` | 2026-12-06 (Federal Register publication of the operative filing) | <https://www.govinfo.gov/content/pkg/FR-2026-12-09/pdf/2026-24965.pdf> | retrieved 2026-12-10 | T1 | `c80e2d3af2225f815240e28b33ae6be15b5da7f8a6b9f0790f31a0fae058c98d` |
| `NQ-NIGHT-HUB-2026-12-10` | 2026-12-06 (operator’s post-launch confirmation) | <https://www.nasdaq.com/23-5-trading> | retrieved 2026-12-10 | T1 | `f2f3b776fbafe94fe727211c1331b40414780aaf80eb65acc1db903aa9b59f17` |
| `NQ-NIGHT-ETA2026-66` | no rows keyed (Global Trading Hours pre-production availability; the 3:55 a.m. test end is expressly revisable) | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2026-66> | retrieved 2026-11-14 07:12 UTC | T1 | `1f8486e5d014a9b6986c65bb690e55f194d41b5cc400bb8428e6b7c141892175` |
| `NQ-NIGHT-UTP2026-33` | no rows keyed (the UTP SIP Extended Trading Hours schedule, effective 2026-12-06) | <https://www.nasdaqtrader.com/TraderNews.aspx?id=UTP2026-33> | retrieved 2026-11-14 07:12 UTC | T1 | `e744283cf6e21d220b9c6ef0dad33edbbbe0ad8de9e4417259d1033e2c17c797` |
| `NQ-NIGHT-ETA2026-39` | no rows keyed (the FINRA/Nasdaq TRF and WorkX hours alignment, effective 2026-12-06) | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2026-39> | retrieved 2026-11-14 07:12 UTC | T1 | `4b61ede2a57af6ca7687cce395ba716a45dba2f5da22155496953657a82d344f` |
| `NQ-DTN-2012-20` | 2012-07-03 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=dtn2012-20> | retrieved 2026-12-11 UTC | T1 | `886f0ac65116633fe3d6fe7293634a14600e91e255893077d568acf78ea63cf6` |
| `NQ-DTN-2012-34` | 2012-11-23 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=dtn2012-34> | retrieved 2026-12-11 UTC | T1 | `dab5af802e3b20d2ac8013ce855d5e7e404db257357133007ab70ecb01e006ec` |
| `NQ-DTN-2013-51` | 2013-11-29 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=dtn2013-51> | retrieved 2026-12-11 UTC | T1 | `609710897c1f76558156a71f9b47bf401638f1fe26beaaa4eeac7b3e1997fdea` |
| `NQ-DTN-2014-39` | 2014-11-28 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=dtn2014-39> | retrieved 2026-12-11 UTC | T1 | `a62fe67b379f94c1306281ab74b300a624977dffe7b7e75a11b86761acb589bb` |
| `NQ-ETA-2015-182` | 2015-11-27 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2015-182> | retrieved 2026-12-11 UTC | T1 | `4473e2620988b50e01a92d31e7d540d3e83f6fc169e0359459d4bce983c6de00` |
| `NQ-UTP-2015-21` | 2015-12-24 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=utp2015-21> | retrieved 2026-12-11 UTC | T1 | `eb29b942d09cf9e0de380f2d5310d8bbafc69c2f1ca2fd1cef575142d70d5fb4` |
| `NQ-ETA-2016-292` | 2016-11-25 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2016-292> | retrieved 2026-12-11 UTC | T1 | `d041468234a0a983630e3f5ea07c455c47ba968c19fa5c84b884babaa7535c98` |
| `NQ-ETA-2017-140` | 2017-07-03 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2017-140> | retrieved 2026-12-11 UTC | T1 | `1d9d678e27698ebccf2f462e11424549db0bcbff5a6864fe4230a850fbbb7174` |
| `NQ-UTP-2017-13` | 2017-11-24 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=UTP2017-13> | retrieved 2026-12-11 UTC | T1 | `ddce12960d1348949574b05615d2c7dfe09ddb87285d5d59ae49090f973cd4ee` |
| `NQ-ETA-2018-98` | 2018-12-05 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2018-98> | retrieved 2026-12-27 UTC | T1 | `47f30ec404a768056f5523abd518fd555e69538e87f27e05cd19c80aaa9d7d1e` |
| `NQ-UTP-2018-17` | 2018-12-24 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=UTP2018-17> | retrieved 2026-12-11 UTC | T1 | `6b542316016aec9a28c2aaaafc04b5889c37dc388f9580f91d348e255bc5fedc` |
| `NQ-ETA-2019-50` | 2019-07-03 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=2019-50> | retrieved 2026-12-11 UTC | T1 | `49307302e9d0ad1c759ccf9a2b66103e6feff726f931ceaba1bd42ec3719b87a` |
| `NQ-UTP-2021-15` | 2021-11-26 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=UTP2021-15> | retrieved 2026-12-11 UTC | T1 | `97a3425b847cb5ad2b3d122622681e9840cc353512a87568123c0e1df5204bff` |
| `NQ-UTP-2024-09` | 2024-07-03 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=UTP2024-09> | retrieved 2026-12-11 UTC | T1 | `4b03256d738c2f1e5f26cb3da25cf789a23abd0d1cff2f6258d1478423fa1ee1` |
| `NQ-UTP-2025-14` | 2025-07-03 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=UTP2025-14> | retrieved 2026-12-11 UTC | T1 | `17fc596f3141c2475d77628f6c4ecb19c515969d8989fea202391eb4eb79091e` |
| `NQ-ETA-2025-99` | 2025-12-24 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2025-99> | retrieved 2026-12-11 UTC | T1 | `78a3e2169567a72f3b84f59464d40e3a582591a7dc34fa0ff216fd43588f93d4` |
| `NQ-ETA-2013-119` | 2013-12-24 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2013-119> | retrieved 2026-12-11 UTC | T1 | `d33c92441f7423f509f72b45e62fbfa09f2fcfae76f2367e85fd4a93e41e9a2c` |
| `NQ-ETA-2014-127` | 2014-12-24 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2014-127> | retrieved 2026-12-11 UTC | T1 | `984800c4ba39d924ca56010ecefac38ccb9926de15d343142dd2fef18c6209c4` |
| `NQ-UTP-2014-10` | 2014-12-24 | <https://www.nasdaqtrader.com/TraderNews.aspx?id=UTP2014-10> | retrieved 2026-12-11 UTC | T1 | `d2c6a1dafd59f869726651e0103930f23ad2fc3beac8e5058c2557e03b4bb1c5` |
| `NQ-EARLY-CLOSE-2022-069` | 2026-12-24 and 2027-11-26 | <https://www.govinfo.gov/content/pkg/FR-2022-12-12/pdf/2022-26865.pdf> | retrieved 2026-12-11 UTC | T1 | `15f1d1a50cc41694db7d1cf085b207a6af68287525df7db5b88b2b7e279743d5` |
| `NQ-NIGHT-2025-109-AMENDMENT-2` | continuation of 17:00 Scheduled Early Close | <https://www.sec.gov/comments/sr-nasdaq-2025-109/srnasdaq2025109-730247-2275014.pdf> | retained under `normal-weeks/nasdaq-night-session-2026-11-15/` | T1 | `8f3cdd993d875ceab8b4bc14633445c6ea9d88f6211acc3a1c099a5e24a0613b` |
| `NQ-NIGHT-EQ1-RULEBOOK-2026-11-15` | no rows keyed (live Nasdaq Equity 1; §1(a)(19) names the Night Session Proposed Rule Change gate, §1(a)(9) System Hours, §1(a)(17)-(23) the session definitions) | <https://listingcenter.nasdaq.com/rulebook/nasdaq/rules/Nasdaq%20Equity%201> | retrieved 2026-11-15 01:04 UTC | T1 | `9f1d836f4666a77718c58a2a8d68df1df22950f2ba0e3b57a46ee9f9d252fc08` |
| `NQ-NIGHT-EQ4-RULEBOOK-2026-11-15` | no rows keyed (live Nasdaq Equity 4; Rule 4120(b)(1)(B)(v) the Night Session trades throughout, the 8 p.m. halt/9 p.m. resume and order cancellations; Rule 4756 entry hours) | <https://listingcenter.nasdaq.com/rulebook/nasdaq/rules/Nasdaq%20Equity%204> | retrieved 2026-11-15 01:05 UTC | T1 | `31df3e32782f204e639fd9130df506a56bd25bd4c1d660b743128586891e622a` |
| `NQ-NIGHT-34-105199` | no rows keyed (SEC approval order for SR-NASDAQ-2025-109, 2026-04-10; the 19(b) gate sentence at 91 FR 20233; "All NMS Stocks would be eligible to trade" at 20224; holiday closure/reopen shapes) | <https://listingcenter.nasdaq.com/assets/rulebook/nasdaq/filings/SR-NASDAQ-2025-109_Approval.pdf> | retrieved 2026-11-15 01:05 UTC | T1 | `7abf8ed33f22c6426fa23fb6b5f3242afdab6457f0c0cde67eea14b5f3a8b172` |
| `NQ-NIGHT-CTA-CQ-APPROVAL` | no rows keyed (Release 34-105779, 2026-06-26; the Processor trade-date window "between 8:00 p.m. ET on the day before … and 8:00 p.m. ET on the same day") | <https://www.govinfo.gov/content/pkg/FR-2026-07-01/pdf/2026-13234.pdf> | retrieved 2026-11-15 01:11 UTC | T1 | `1b30551f7c61bbf44de4dd8bad3de9c6b8ff11421cd53d7da01f7ec3806bb910` |
| `NQ-NIGHT-UTP-APPROVAL` | no rows keyed (Release 34-105780, 2026-06-26; the identical trade-date definition at the UTP layer) | <https://www.govinfo.gov/content/pkg/FR-2026-07-01/pdf/2026-13212.pdf> | retrieved 2026-11-15 01:11 UTC | T1 | `e26190ad7f07bdead92ec1b90d4bcb69ee37b4c5a475983d1b44d757a9e713e6` |
| `NQ-NIGHT-24X-RELIEF` | no rows keyed (Release 34-106061, 2026-08-07; "the Equity Data Plans have not established readiness … by December 6, 2026, or a later date soon thereafter") | <https://www.govinfo.gov/content/pkg/FR-2026-08-14/pdf/2026-16572.pdf> | retrieved 2026-11-15 01:18 UTC | T1 | `e85f643300798ac9f29f62af12dc2e742e86b86c3712bd9b5ce08eeeef2ed028` |
| `NQ-NIGHT-GTH-FAQS` | no rows keyed (operator FAQ 1464-26: routable strategies 9 p.m.-4 a.m., all limit orders accepted but pegs/cross designations, 4 a.m. cancellation; trade-date reporting split at midnight) | <https://www.nasdaq.com/docs/nasdaq-global-trading-hours-faqs> | retrieved 2026-11-15 01:08 UTC | T1 | `67dcf8cbd75570496849b1e734b81dad75909e367ee6f50f0a706adb7da2a966` |
| `NQ-NIGHT-GTH-HUB` | no rows keyed (the operator's 23/5 hub: December 6 "pending SIP readiness as well as any applicable SEC rule changes"; the holiday-evening reopen statement) | <https://www.nasdaq.com/products/north-american-markets/market-structure-policy/24-hour-trading-hub> | retrieved 2026-11-15 01:07 UTC | T1 | `c4da333127db70726adffbd7d1ccf3912574e728d5cae1d462de80e886518757` |

## Sources

Row review: 2026-08-22 (UTC) is the date the ledger row was last reviewed as a
whole. Per-source retrieval dates were not recorded before the 2026-09-12
migration; where a later targeted review, capture or document date is recorded
beside a source below, that date governs for that source, and dates are added
as each source is re-verified.

- <https://www.nasdaqtrader.com/trader.aspx?id=calendar> — the operator's U.S. Equity and Options Markets Holiday Schedule (live, states 2026); the 2010-2025 editions are read through the web archive, one replay per schedule year (digests in the `### Documents` tables above).
- The operator's Equity Trader Alerts the holiday rows key or defer to (digests in the `### Documents` table): ETA 2010-73 and ETA 2011-54, the two Thanksgiving early closes whose schedules print the 1:00 p.m. Nasdaq close; ETA 2012-44 (the Sandy Monday) and ETA 2012-45 (the Sandy Tuesday closure); ETA 2025-1 (the National Day of Mourning closure, read through the Wayback `id_` replay). All but the replay still serve live from the operator's Trader News pages; retrieved 2026-10-09 UTC.
- <https://www.nasdaq.com/market-activity/stock-market-holiday-schedule> — the operator's consumer-facing holiday schedule and its PDF twin (live, states 2026).
- <https://listingcenter.nasdaq.com/rulebook/nasdaq/rules/Nasdaq%20Equity%202> — Nasdaq Equity 2, the rulebook provision behind the 04:00–20:00 System Hours.
- <https://www.nasdaqtrader.com/content/technicalsupport/nasdaq_sys_hours.pdf> — *Nasdaq Systems — Hours of Operation*, the operator's system inventory and phase table (2020 edition; read through the web archive, see the ledger's channel notes).
- <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2013-21> — Nasdaq Equity Trader Alert 2013-21, the 04:00 pre-market open effective Monday 2013-03-18.
- <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2026-46> — Nasdaq Equity Trader Alert 2026-46, the announced Night Session.
- <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2026-64> — Nasdaq Equity Trader Alert 2026-64 (`NQ-NIGHT-ETA2026-64`), the Expanded 23/5 production statement: system hours "extended to 9:00 p.m. ET Sunday through 8:00 p.m. ET Friday, with a daily one-hour pause from 8:00 p.m. to 9:00 p.m. ET Monday through Thursday (excluding holidays), effective December 6, 2026" — T1, banked 2026-11-14.
- <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2026-66> — Nasdaq Equity Trader Alert 2026-66 (`NQ-NIGHT-ETA2026-66`), Global Trading Hours pre-production availability and the revisable 3:55 a.m. test end — T1, banked 2026-11-14.
- <https://www.nasdaqtrader.com/TraderNews.aspx?id=UTP2026-33> — UTP notice 2026-33 (`NQ-NIGHT-UTP2026-33`), the UTP SIP Extended Trading Hours schedule effective 2026-12-06 — T1, banked 2026-11-14.
- <https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2026-39> — Nasdaq Equity Trader Alert 2026-39 (`NQ-NIGHT-ETA2026-39`), the FINRA/Nasdaq TRF and WorkX hours alignment effective 2026-12-06 — T1, banked 2026-11-14.
- <https://listingcenter.nasdaq.com/assets/rulebook/nasdaq/filings/SR-NASDAQ-2025-109_Approval.pdf> — the SEC approval order for the Night Session rule.
- The operator's `nasdaq_sys_hours.pdf` floor-era captures, 2010-01-01 and 2010-12-30 (Wayback replays, digests in the `### Documents` table) — the operator's systems-hours inventory of that era, whose Stock Market row prints Support Hours 07:00-20:00 and Market Hours 09:30-16:00; support hours are not a trading session (LAW-SESSION-NOT-EXPIRY), so they carry the record's negative rather than a row.
- The operator's SEC rule filings, read as Federal Register full texts (digests in the `### Documents` table): SR-NASDAQ-2010-008 (75 FR 8156) quoting the in-force rulebook text, the 2012-2013 filings printing the Rule 4120(b)(4) footnote (`2012-1285`, `2012-5367`, `2012-21815`, `2012-26253`, `2013-04614`), SR-NASDAQ-2013-033 (78 FR 17464) with its marked rule text and implementation day, and the conforming filing (2013-13998).
- The operator's own 19b-4 filing PDF for SR-NASDAQ-2013-033, served from `listingcenter.nasdaq.com/assets/rulebook/nasdaq/filings/` and read through the web archive (`NQ-NW-2013-033-FILING`).
- The operator's own pre-2013 Trading Hours page on `nasdaqomx.com`, one `id_` replay per surviving capture, 2012-03-25 through 2012-10-05 (`NQ-NW-2012-PAGE-*`).

## Gaps and residual risks

- **Horizon — discharged 2026-09-30 UTC.** The 07:00–20:00 grid below
  2013-03-18 was carried until the SEC-filing and archived-page sweep of
  2026-09-30 sourced it to the floor (see the Normal week section): the
  operator's own quoted in-force rulebook text at the floor
  (`NQ-NW-2010-008`), its Rule 4120(b)(4) statements through 2012-2013, its
  archived Trading Hours page, and SR-NASDAQ-2013-033's marked "[7:00]" rule
  text and named implementation day. The #231 horizon tracking for this scope
  is discharged; both of that tracker's scopes now stand discharged (`asx` on
  2026-09-30 — see that file). The residual is the floor-to-first-restatement
  sub-span stated in the Normal week section, not a carried interval: no date
  below the sourced horizon refuses.
- **Bounded search, 2026-09-30 UTC (PAGE channel — closed negative).** The
  floor-era channels that could state the 07:00 open on the operator's trader
  site were checked and close without an admissible artifact:
  nasdaqtrader's own `nasdaq_sys_hours.pdf` survives at captures
  `20100101193510` and `20101230180554` (`NASDAQ-SYS-2010-A`,
  `NASDAQ-SYS-2010-B`), but its Stock Market row reads "Support Hours: 7:00
  a.m. – 8:00 p.m.; Market Hours: 9:30 a.m. – 4:00 p.m." — the help desk's
  staffing window, not a trading session, so it states neither the pre-market
  open nor the post-market close in session language; the nasdaqtrader
  `TradingHours` page has no 2010-2013 capture; `TraderNews.aspx?id=ETA2013-21`
  has no capture at all, so the alert's publication day stays unrecorded. The
  two PDF captures are held in the store and cited below so the negative is
  checkable. The SEC/rulebook channel named as the closing condition then
  produced the floor record the same day (the Normal week section).
- **Bounded search, 2026-09-30 UTC (SEC and archive channels — completed).**
  The Federal Register full-text sweep 2010-01-01..2013-12-31 ("pre-market
  session", "post-market session", "extend the pre-market", "Rule 4120",
  "three trading sessions on the Exchange") returns the keyed statements and
  no other session-hour change language; the 4120(b)(4)-footnote practice
  begins 2012-01-24. EDGAR full-text search ("pre-market session", any form,
  2010-01-01..2013-06-30) returns zero hits, so the Nasdaq 10-K channel
  states no session text in the era. The operator's electronic manual
  (`nasdaqomx.cchwallstreet.com`, the manual the filings mark against) has
  asset-only captures. The sweep records and the unkeyed bycatch (the BX
  start-time filing `2011-7109`, which corroborates `nasdaq_bx`'s keyed row,
  and six Nasdaq LLC filings that state no session hour) are indexed in the
  store under `holidays/raw/nyse-nasdaq/nasdaq/normal-week/INDEX.md`.
- **Monitoring (2026-12-10 UTC).** Check the monthly operator review for
  a revised overnight cut-off and confirm published abbreviated-day schedules.

## Module narrative (moved from src/calendar/schedules/equities/us/equities.rs on 2026-09-12 UTC)

Nasdaq used a 04:00–20:00 grid between the 2013 and 2026 revisions. MEMX
and MIAX Pearl have separate operator notices and evidence files.

Nasdaq operated 07:00–20:00 ET before moving its pre-market open to 04:00
effective 2013-03-18; the pre-2013 grid is sourced to the floor by the
operator's own SEC filings and its archived Trading Hours page (see the
Normal week section).
https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2013-21

Nasdaq BX, renamed Nasdaq Texas by the operator. This is not the unrelated
NYSE Texas venue, whose profile lives in `nyse.rs`. The stable public
identity here remains `nasdaq_bx`. The venue publishes 07:00–19:00 ET system
hours around the 09:30–16:00 core session.
An official 2009 circular proves an 08:00–19:00 January-2010 baseline, and
SR-BX-2011-016 proves the later 08:00→07:00 system-hours change, and Equity
Trader Alert 2011-20 makes its production date Monday 2011-04-18. A
March-2014 Nasdaq data notice independently confirms the 07:00 platform open.
https://www.nasdaqtrader.com/content/technicalsupport/nasdaq_sys_hours.pdf
https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2009-003
https://www.sec.gov/rules/sro/bx/2011/34-64105.pdf
https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2011-20
https://www.nasdaqtrader.com/TraderNews.aspx?id=dtn2014-08

Nasdaq PSX currently publishes 08:00–17:00 ET system hours. PSX launched
with a 09:00 ET start and kept the same 17:00 close before the 2010-12-13
expansion.
https://listingcenter.nasdaq.com/rulebook/phlx/rules/phlx-psx-legacy-3000
https://www.sec.gov/files/rules/sro/phlx/2010/34-63492.pdf

MEMX shortened its executable Post-Market Session from 20:00 to 17:00 ET
effective 2020-10-05, then restored the 20:00 close on 2023-02-01.
https://info.memxtrading.com/trader-alert-20-06-memx-market-hours-change/
https://info.memxtrading.com/trader-alert-23-04-memx-trading-hours-change/

## Module narrative (moved from src/calendar/schedules/equities/us/history.rs on 2026-09-12 UTC)

Nasdaq Equity Trader Alert 2013-21 moved the pre-market open from 07:00 to
04:00 ET effective Monday 2013-03-18. The operator's own SR-NASDAQ-2013-033
filing marks Rule 4120(b)(4)(B)'s in-force "[7:00]" text and states the same
implementation day. Future Night Session announcements are
monitored in the schedule update guide but are not selected until Nasdaq's
required readiness filing supplies an unconditional effective day.
https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2013-21
https://listingcenter.nasdaq.com/assets/rulebook/nasdaq/filings/SR-NASDAQ-2013-033.pdf

Nasdaq Equity Trader Alert 2011-20 states that BX began accepting and
executing orders at 07:00 ET on Monday 2011-04-18. The official launch alert
supplies the 08:00 ET predecessor open and unchanged 19:00 close.
https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2009-003
https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2011-20

Nasdaq's launch alert dates PSX production to 2010-10-08. The initial rules
operated 09:00–17:00 ET; SR-Phlx-2010-172 explicitly identifies 2010-12-13
as the implementation date for the 08:00 ET opening.
Row evidence:
  2010-10-08 "Nasdaq Equity Trader Alert 2010-56"
    https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2010-56
  2010-12-13 "SEC SR-Phlx-2010-172"
    https://www.sec.gov/files/rules/sro/phlx/2010/34-63492.pdf

MEMX began live trading on 2020-09-21. It shortened the Post-Market Session
from 20:00 to 17:00 ET on 2020-10-05 and restored the 20:00 close on
2023-02-01. Its own 2025-06-06 retrospective identifies 2025-05-19 as the
actual launch of its 04:00 ET pre-market. The earlier rule filing proposed a
March date, so the exchange's stated production launch is the operative
boundary.
https://memx.com/insights/day-1
https://info.memxtrading.com/trader-alert-20-06-memx-market-hours-change/
https://www.sec.gov/files/rules/sro/memx/2023/34-96773.pdf
https://info.memxtrading.com/trader-alert-23-04-memx-trading-hours-change/
https://memx.com/insights/pre-market-share-gains-and-new-options-active-risk-feature
Row evidence:
  2020-09-21 "MEMX Day 1 retrospective"
    https://memx.com/insights/day-1
  2020-10-05 "MEMX trader alert 20-06"
    https://info.memxtrading.com/trader-alert-20-06-memx-market-hours-change/
  2023-02-01 "MEMX trader alert 23-04"
    https://info.memxtrading.com/trader-alert-23-04-memx-trading-hours-change/
    https://www.sec.gov/files/rules/sro/memx/2023/34-96773.pdf
  2025-05-19 "MEMX retrospective 2025-06-06"
    https://memx.com/insights/pre-market-share-gains-and-new-options-active-risk-feature

MIAX Pearl Equities launched on 2020-09-29. Regulatory Circular 2025-02
later made the Early Trading Session (04:00–09:30 ET) and Late Trading
Session (16:00–20:00 ET) available beginning 2025-02-20. Before that
amendment the exchange-level profile contains Regular Trading Hours only.
https://www.miaxglobal.com/company/markets/us-equities
https://www.miaxglobal.com/sites/default/files/circular-files/MIAX_Pearl_Equities_RC_2025_02_0.pdf
Row evidence:
  2020-09-29 "MIAX Pearl Equities launch notice"
    https://www.miaxglobal.com/company/markets/us-equities
  2025-02-20 "MIAX Pearl Regulatory Circular 2025-02"
    https://www.miaxglobal.com/sites/default/files/circular-files/MIAX_Pearl_Equities_RC_2025_02_0.pdf
