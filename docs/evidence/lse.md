<!-- SPDX-License-Identifier: MIT-0 -->

# `lse` — evidence

- **Kind:** `Exchange`
- **Owner module:** [`lse.rs`](../../src/calendar/schedules/equities/europe/lse.rs)
- **Source sets:** [`EU-LSE`](../schedules/sources.md#eu-lse), [`EU-FESE-SECONDARY`](../schedules/sources.md#eu-fese-secondary)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-09-12 UTC)

SETS January-2010 baseline, the 2012-04-30 CPX launch, and the 2016-03-21 randomized midday auction and its 2020-09-21 withdrawal are primary-sourced with conservative latest uncross edges.

## Revision rows

- 2012-04-30 — T1 — LSE MIT201 document history — Closing Price Crossing session added, closing envelope extended to 16:40.
- 2016-03-21 — T1 — LSE notice N01/16 — SETS intraday auction at 12:00 with its two-minute run and 30-second random end.
- 2020-09-21 — T1 — LSE notice N15/20 — daily SETS noon auction ends.

## Sources

Row review: 2026-08-22 (UTC) is the date the ledger row was last reviewed as a
whole. Per-source retrieval dates were not recorded before the 2026-09-12
migration; where a later targeted review, capture or document date is recorded
beside a source below, that date governs for that source, and dates are added
as each source is re-verified.

- <https://docs.londonstockexchange.com/sites/default/files/documents/compliance_update_mar_09.pdf> — LSE compliance update, March 2009: the 2009 compliance parameters behind the January-2010 SETS baseline.
- <https://docs.londonstockexchange.com/sites/default/files/documents/live-001-300910-appendix-a.pdf> — LSE Millennium Exchange rehearsal timetable, September 2010, appendix A: pre-trading 07:00, opening call 07:50, randomized 08:00 uncross, closing call 16:30 to its latest 16:35:30 edge.
- <https://docs.londonstockexchange.com/sites/default/files/documents/mit201-guide-to-the-trading-system-15-6-20240429.pdf> — LSE MIT201, Guide to the Trading System: section 4.4 lists pre-trading as a scheduled session preceding the opening auction call; section 4.5 calls CPX "a short, modified regular trading session"; its operator-maintained document history records the 2012-04-30 production functional release.
- <https://docs.londonstockexchange.com/sites/default/files/documents/n1512_attach1.pdf> — LSE notice N15/12, official attachment: the closing-auction uncross starts at 16:35 and CPX is the up-to-five-minute executable session immediately following it.
- <https://docs.londonstockexchange.com/sites/default/files/documents/mit501.pdf> — LSE MIT501: CPX introduced in April 2012 with a default five-minute duration.
- <https://docs.londonstockexchange.com/sites/default/files/documents/servicetechnicaldescriptionintroductionofnewtradingcurrencies.pdf> — LSE service technical description: CPX scheduled grid 16:35:01–16:40:00.
- <https://docs.londonstockexchange.com/sites/default/files/documents/n0116.pdf> — LSE notice N01/16: SETS intraday auction effective 2016-03-21, starting at 12:00, running two minutes, with a random end of up to 30 seconds.
- <https://docs.londonstockexchange.com/resources/lse-notices/2020/09/14/n1520.pdf> — LSE notice N15/20, paragraphs 1 and 5, withdraws the daily noon auction at SETS and IOB “with effect from Monday 21 September 2020.” The notice retains the separate third-Friday EDSP expiry mechanism, which is outside the ordinary weekly schedule.
- <https://www.londonstockexchange.com/resources/equities-trading-resources?tab=technical-library> — LSE equities technical library, including the production Trading Cycles workbook that shows uninterrupted SETS-L1 regular trading and closing-price crossing to 16:40.
- <https://www.londonstockexchange.com/equities-trading/asset-classes/shares-trading/sets> — LSE SETS product page, the source set's current entry point.
- <https://docs.londonstockexchange.com/sites/default/files/documents/international-order-book-introduction-sheet.pdf> — LSE SETS-aligned trading-day timetable.
- <https://www.fese.eu/app/uploads/2024/07/trading-hours-2025-1.pdf> — FESE 2025 trading-hours table, `EU-FESE-SECONDARY`: corroboration only, never an effective date.

The ordinary SETS profile returns to one continuous regular segment on 2020-09-21.
The production workbook's SETS-L1 standard-day C/D columns corroborate the later
arrangement and list the closing call at 16:30, randomized uncross from 16:35, and
crossing to 16:40. The operator's current guide and reject codes distinguish
post-close cancellation and reporting from order acceptance or matching.

MIT201 §7.2 separates order collection during a call from the uncross.
The 2010 rehearsal and the SETS-L1 standard-day timetable give the
scheduled opening and closing calls. The profile classifies
07:50–08:00 and 16:30–16:35 London time as order entry. Each possible
uncross starts at the nominal end of its call, within the existing
30-second randomization envelope. CPX keeps its existing boundary.

## Holidays

**Coverage:** 2010-01-01..2029-01-01 (inclusive trade dates in `Europe/London`; tier T1
throughout).

LSE's holiday statement is the operator's own holiday table, which has shipped under four
site generations: "The Public and Bank Holidays in England & Wales" on the `.htm` Business
days page (`about-the-exchange/company-overview/business-days/business-days.htm`, 2010-2014),
the same page on the operator group's own site
(`lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days`,
captured continuously 2013-10..2020-07 — `lseg.com/businessdays` 301s there, and the
operator's own December 2015 service announcement `live001-03122015` cites
`www.lseg.com/businessdays` as where "Full details of London Stock Exchange trading and EUI
settlement days can be found"), the server-rendered "Bank holidays and their impact on our
trading services" table of the 2020 SPA page (`trade/trading-access/business-days`,
2020-2022), and the same table delivered by the content API behind `londonstockexchange.com`
(`api.londonstockexchange.com/api/v1/pages?path=equities-trading/business-days`, 2023-2026).
The table is **rolling** at every generation — it lists business days from the present forward
to the next New Year — so each audited year is pinned by captures taken inside it or just
before it; the archived states 2010-2026 are the rows of the `### Documents`
table, and each year section below names its capture and its corroboration. The 2010-2012
generation states the December half days in page-level words — `all Exchange markets will
close from 12:30 London time onwards` — naming the dates in the sentence; the 2013 onward
generations carry the same statement per row. LSE runs no overnight session, so an event date
and its trade date are one civil day and the conversion is the identity.

**Five 2025 closures recovered 2026-10-11 UTC.** PDF page 14 of the
University of Rijeka Ekoninfochecker report preserves a screenshot of the
operator's English Business Days table, with its source URL printed beneath
it. This is the operator table itself, rather than the surrounding author's
Croatian interpretation. Its header `On Exchange Trading Services`, row
labels, `NON-trading day.` wording and EUI settlement note match the
operator's captured Business Days tables. The nine visible rows run from
18 April through 31 December 2025; the last four independently agree with
`LSE-BUSDAYS-2025-12-18`, including both 12:30 half days. The screenshot
states all five formerly withheld spring/summer dates as `NON-trading day.`.
Under LAW-PRIMARY-SOURCES and LAW-PUBLIC-SOURCES, that verbatim public mirror
is T1. PDF metadata reports creation on 2025-07-02; the dated rows establish
the event year themselves, and the metadata is not an exchange effective day.
The original PDF is saved at
`holidays/raw/lse-public-mirror-2026-10-11/Karla-Mijic-1.pdf` in the evidence
store. Text extraction omits the screenshot: verify its page pixels.
The archived-channel negative searches remain history below; this additional
channel closes their five date-level gaps.

**2028-2029 window extension, encoded 2026-10-14 UTC.** The operator's rolling
table had already grown past the 2027 year-end before any 2028 row was worked
up: the 2026-06-17 capture's print runs to 2029-01-01 and the live retrieval
of 2026-09-28 (`LSE-BUSDAYS-LIVE-2026-09-28`) carried the same rows, and the
2026-10-13 forward-monitoring sweep re-read the live API **byte-identically**
(sha256 `4f9f6f3aef9ab02874112c05c0c07ac4529e6c38e7ad74d0aa41735853a87a7f`,
store `holidays/raw/europe-forward-2026-10-13/lse/lse_business_days_api.live-20261013T232722Z.html`,
retrieved 2026-10-13 23:27 UTC; 27 rows, 2026-08-31 through 2029-01-01), so the
2028 arrangements are the operator's standing publication and not a slipped or
cancelled change. Every 2026 and 2027 cell of that capture matches the shipped
rows byte for byte. The eleven new dates encode in the same session language:
2028-01-03 closed (the New-Year-Day substitute; the final row the 2025-12-18
capture's table already printed), 2028-04-14, 2028-04-17, 2028-05-01,
2028-05-29, 2028-08-28, 2028-12-25 and 2028-12-26 closed, 2028-12-22 and
2028-12-29 half days (`Markets closing process commences from 12:30 London
time.`), and 2029-01-01 closed. The ten rows from 2028-04-14 through
2029-01-01 key to `LSE-BUSDAYS-2026-06-17`, the earliest artifact that prints
them; 2028-12-26 encodes the trading arrangement the sheet prints —
`NON-trading day.` — while its separate OTC/SI service-availability cell reads
`To be confirmed`; that column is service availability, not the trading
arrangement, so it does not withhold the closure (re-confirm the cell at the
next review).

### 2010

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2010-01-01 | closed | `New Year` — `Friday 1 January` | ``LSE-BUSDAYS-2010-01-30`` | T1 | the operator's own printed date; the `*` marks OTC-reporting availability, not trading |
| 2010-04-02 | closed | `Easter` — `Friday 2 April` | ``LSE-BUSDAYS-2010-01-30`` | T1 | the operator's own printed date |
| 2010-04-05 | closed | `Easter` — `Monday 5 April` | ``LSE-BUSDAYS-2010-01-30`` | T1 | the operator's own printed date |
| 2010-05-03 | closed | `May` — `Monday 3 May*` | ``LSE-BUSDAYS-2010-01-30`` | T1 | the operator's own printed date |
| 2010-05-31 | closed | `Spring` — `Monday 31 May*` | ``LSE-BUSDAYS-2010-01-30`` | T1 | the operator's own printed date |
| 2010-08-30 | closed | `Summer` — `Monday 30 August*` | ``LSE-BUSDAYS-2010-01-30`` | T1 | the operator's own printed date |
| 2010-12-24 | early close | `On 24 December and 31 December 2010 all Exchange markets will close from 12:30 London time onwards.` | ``LSE-BUSDAYS-2010-01-30`` | T1 | the printed event date; the 12:30 closing-process start is the day's final close |
| 2010-12-27 | closed | `Christmas` — `Monday 27 December*` | ``LSE-BUSDAYS-2010-01-30`` | T1 | the operator's own substitute-day print (25/26 December fell at the weekend) |
| 2010-12-28 | closed | `Christmas` — `Tuesday 28 December*` | ``LSE-BUSDAYS-2010-01-30`` | T1 | the operator's own substitute-day print |
| 2010-12-31 | early close | `On 24 December and 31 December 2010 all Exchange markets will close from 12:30 London time onwards.` | ``LSE-BUSDAYS-2010-01-30`` | T1 | the printed event date; the 12:30 closing-process start is the day's final close |

### 2011

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2011-01-03 | closed | `New Year` — `Monday 3 January*` | ``LSE-BUSDAYS-2010-10-07`` | T1 | the operator's own substitute-day print |
| 2011-04-22 | closed | `Easter` — `Friday 22 April` | ``LSE-BUSDAYS-2010-10-07`` | T1 | the operator's own printed date |
| 2011-04-25 | closed | `Easter` — `Monday 25 April` | ``LSE-BUSDAYS-2010-10-07`` | T1 | the operator's own printed date |
| 2011-04-29 | closed | `Royal Wedding` — `Friday 29 April*` | ``LSE-BUSDAYS-2010-12-03`` | T1 | first stated by the 2010-12-03 capture (the wedding was announced 2010-11-16); corroborated by the 2011-02-01 capture |
| 2011-05-02 | closed | `May` — `Monday 2 May*` | ``LSE-BUSDAYS-2010-10-07`` | T1 | the operator's own printed date |
| 2011-05-30 | closed | `Spring` — `Monday 30 May*` | ``LSE-BUSDAYS-2010-10-07`` | T1 | the operator's own printed date |
| 2011-08-29 | closed | `Summer` — `Monday 29 August*` | ``LSE-BUSDAYS-2010-10-07`` | T1 | the operator's own printed date |
| 2011-12-23 | early close | `On Friday 23 December and Friday 30 December 2011 all Exchange markets will close from 12:30 London time onwards.` | ``LSE-BUSDAYS-2010-10-07`` | T1 | the printed event date; 24/31 December fell at the weekend so the half days are the printed Fridays |
| 2011-12-26 | closed | `Christmas` — `Monday 26 December` | ``LSE-BUSDAYS-2010-10-07`` | T1 | the operator's own printed date |
| 2011-12-27 | closed | `Christmas` — `Tuesday 27 December*` | ``LSE-BUSDAYS-2010-10-07`` | T1 | the operator's own substitute-day print |
| 2011-12-30 | early close | `On Friday 23 December and Friday 30 December 2011 all Exchange markets will close from 12:30 London time onwards.` | ``LSE-BUSDAYS-2010-10-07`` | T1 | the printed event date |

### 2012

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2012-01-02 | closed | `New Year` — `Monday 2 January*` | ``LSE-BUSDAYS-2011-12-27`` | T1 | the operator's own substitute-day print; corroborated by the 2012-01-17 capture |
| 2012-04-06 | closed | `Good Friday` — `Friday 6 April` | ``LSE-BUSDAYS-2011-12-27`` | T1 | the operator's own printed date |
| 2012-04-09 | closed | `Easter Monday` — `Monday 9 April` | ``LSE-BUSDAYS-2011-12-27`` | T1 | the operator's own printed date |
| 2012-05-07 | closed | `Early May` — `Monday 7 May*` | ``LSE-BUSDAYS-2011-12-27`` | T1 | the operator's own printed date |
| 2012-06-04 | closed | `Spring` — `Monday 4 June*` | ``LSE-BUSDAYS-2011-12-27`` | T1 | the operator's own printed date (moved for the Diamond Jubilee) |
| 2012-06-05 | closed | `Queen's Diamond Jubilee` — `Tuesday 5 June*` | ``LSE-BUSDAYS-2011-12-27`` | T1 | the operator's own printed date |
| 2012-08-27 | closed | `Summer` — `Monday 27 August*` | ``LSE-BUSDAYS-2011-12-27`` | T1 | the operator's own printed date |
| 2012-12-24 | early close | `On Monday 24 December and Monday 31 December 2012 all Exchange markets will close from 12.30 London time onwards.` | ``LSE-BUSDAYS-2011-12-27`` | T1 | the printed event date; restated by the 2013-01-01 capture's own per-row wording |
| 2012-12-25 | closed | `Christmas Day` — `Tuesday 25 December` | ``LSE-BUSDAYS-2011-12-27`` | T1 | the operator's own printed date; corroborated by the 2013-01-01 capture |
| 2012-12-26 | closed | `Boxing Day` — `Wednesday 26 December*` | ``LSE-BUSDAYS-2011-12-27`` | T1 | the operator's own printed date; corroborated by the 2013-01-01 capture |
| 2012-12-31 | early close | `On Monday 24 December and Monday 31 December 2012 all Exchange markets will close from 12.30 London time onwards.` | ``LSE-BUSDAYS-2011-12-27`` | T1 | the printed event date; corroborated by the 2013-01-01 capture |

### 2013

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2013-01-01 | closed | `New Year's Day` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2013-01-01`` | T1 | the operator's own printed date |
| 2013-03-29 | closed | `Good Friday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2013-01-01`` | T1 | the operator's own printed date |
| 2013-04-01 | closed | `Easter Monday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2013-01-01`` | T1 | the operator's own printed date |
| 2013-05-06 | closed | `Early May Bank Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2013-01-01`` | T1 | the operator's own printed date |
| 2013-05-27 | closed | `Spring Bank Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2013-01-01`` | T1 | the operator's own printed date |
| 2013-08-26 | closed | `Summer Bank Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2013-01-01`` | T1 | the operator's own printed date |
| 2013-12-24 | early close | `Christmas Eve` — `Markets closing process commences from 12:30 London time.` | ``LSE-BUSDAYS-2013-01-01`` | T1 | the printed event date; the 12:30 closing-process start is the day's final close |
| 2013-12-25 | closed | `Christmas Day` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2013-01-01`` | T1 | the operator's own printed date; corroborated by the 2014-01-15 capture |
| 2013-12-26 | closed | `Boxing Day` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2013-01-01`` | T1 | the operator's own printed date; corroborated by the 2014-01-15 capture |
| 2013-12-31 | early close | `New Years Eve` — `Markets closing process commences from 12:30 London time.` | ``LSE-BUSDAYS-2013-01-01`` | T1 | the printed event date; corroborated by the 2014-01-15 capture |

### 2014

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2014-01-01 | closed | `New Year's Day` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2014-01-15`` | T1 | the operator's own printed date |
| 2014-04-18 | closed | `Good Friday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2014-01-15`` | T1 | the operator's own printed date |
| 2014-04-21 | closed | `Easter Monday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2014-01-15`` | T1 | the operator's own printed date |
| 2014-05-05 | closed | `Early May Bank Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2014-01-15`` | T1 | the operator's own printed date |
| 2014-05-26 | closed | `Spring Bank Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2014-01-15`` | T1 | the operator's own printed date |
| 2014-08-25 | closed | `Summer Bank Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2014-01-15`` | T1 | the operator's own printed date |
| 2014-12-24 | early close | `Christmas Eve` — `Markets closing process commences from 12:30 London time. Standard settlement day` | ``LSE-BUSDAYS-2014-01-15`` | T1 | the printed event date |
| 2014-12-25 | closed | `Christmas Day` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2014-01-15`` | T1 | the operator's own printed date |
| 2014-12-26 | closed | `Boxing Day` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2014-01-15`` | T1 | the operator's own printed date |
| 2014-12-31 | early close | `New Year's` — `Markets closing process commences from 12:30 London time. Standard settlement day` | ``LSE-BUSDAYS-2014-01-15`` | T1 | the printed event date |

### 2015

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2015-01-01 | closed | `New Year's Day` — `NON-trading day & NON-settlement day in EUI` | ``LSE-BUSDAYS-2014-01-15`` | T1 | the operator's own printed date; corroborated by the 2015-01-03 capture of the lseg.com channel |
| 2015-04-03 | closed | `Good Friday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2015-01-03`` | T1 | the operator's own printed date; corroborated by the 2015-04-05 capture |
| 2015-04-06 | closed | `Easter Monday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2015-01-03`` | T1 | the operator's own printed date; corroborated by the 2015-04-05 capture |
| 2015-05-04 | closed | `Early May Bank Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2015-01-03`` | T1 | the operator's own printed date; corroborated by the 2015-04-05 capture |
| 2015-05-25 | closed | `Spring Bank Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2015-01-03`` | T1 | the operator's own printed date; corroborated by the 2015-04-05 capture |
| 2015-08-31 | closed | `Summer Bank holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2015-01-03`` | T1 | the operator's own printed date; corroborated by the 2015-04-05 capture |
| 2015-12-24 | replacement blocks | Christmas Eve SETS half-day | `LSE-MIT-PARAMETERS-2015-07` | T1 | `LSE-NOTICE-2015-12-03` names both dates and applies the workbook's shortened Trading Cycles tab |
| 2015-12-25 | closed | `Christmas Day` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2015-01-03`` | T1 | the operator's own printed date; corroborated by the 2015-04-05 and 2015-12-21 captures |
| 2015-12-28 | closed | `Boxing Day (holiday)` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2015-01-03`` | T1 | the operator's own substitute-day print (25 December fell on Friday); corroborated by the 2015-04-05 and 2015-12-21 captures |
| 2015-12-31 | replacement blocks | New Year's Eve SETS half-day | `LSE-MIT-PARAMETERS-2015-07` | T1 | `LSE-NOTICE-2015-12-03` names both dates and applies the workbook's shortened Trading Cycles tab |

The December 2015 Service Announcement applies the July production workbook's
SETS shortened-cycle columns to both dates. Its phases, in London time, are
order entry 07:50–08:00, opening uncross 08:00–08:00:30, regular trading
08:00:30–12:30, closing call 12:30–12:35, closing uncross 12:35–12:35:30,
order entry during Closing Price Publication 12:35:30–12:35:31, and
Closing Price Crossing 12:35:31–12:40. This applies the deterministic latest
uncross convention to the workbook's 30-second random window. Orders
accepted during Closing Price Publication are parked until crossing starts
(`LSE-MIT201-12.4+`).
The workbook labels 12:40 onward Post Close.

### 2016

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2016-01-01 | closed | `New Year's Day` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2015-12-21`` | T1 | the operator's own printed date; corroborated by the 2015-01-03 capture |
| 2016-03-25 | closed | `Good Friday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2015-12-21`` | T1 | the operator's own printed date; corroborated by the 2016-01-18 and 2016-04-17 captures |
| 2016-03-28 | closed | `Easter Monday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2015-12-21`` | T1 | the operator's own printed date; corroborated by the 2016-01-18 and 2016-04-17 captures |
| 2016-05-02 | closed | `Early May Bank Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2015-12-21`` | T1 | the operator's own printed date; corroborated by the 2016-01-18 and 2016-04-17 captures |
| 2016-05-30 | closed | `Spring Bank Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2015-12-21`` | T1 | the operator's own printed date; corroborated by the 2016-01-18 and 2016-04-17 captures |
| 2016-08-29 | closed | `Summer Bank Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2015-12-21`` | T1 | the operator's own printed date; corroborated by the 2016-01-18 and 2016-04-17 captures |
| 2016-12-23 | unsourced | `Christmas` — `Markets closing process commences from 12:30 London time. Standard settlement day` | ``LSE-LSEGBUSDAYS-2015-12-21`` | T1 | The calendar gives the start of the closing process. N18/19 confirms that the normal noon auction does not apply. The full half-day phases are unavailable (#421). |
| 2016-12-26 | closed | `Boxing Day` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2015-12-21`` | T1 | the operator's own printed date; corroborated by the 2016-01-18, 2016-04-17 and 2016-11-22 captures |
| 2016-12-27 | closed | `Christmas Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2015-12-21`` | T1 | the operator's own substitute-day print; corroborated by the 2016-01-18, 2016-04-17 and 2016-11-22 captures |
| 2016-12-30 | unsourced | `New Year` — `Markets closing process commences from 12:30 London time. Standard settlement day` | ``LSE-LSEGBUSDAYS-2015-12-21`` | T1 | The calendar gives the start of the closing process. N18/19 confirms that the normal noon auction does not apply. The full half-day phases are unavailable (#421). |

### 2017

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2017-01-02 | closed | `New Year Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2016-11-22`` | T1 | the operator's own substitute-day print; corroborated by the 2017-02-04 and 2017-05-05 captures |
| 2017-04-14 | closed | `Good Friday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2016-11-22`` | T1 | the operator's own printed date; corroborated by the 2017-02-04 and 2017-05-05 captures |
| 2017-04-17 | closed | `Easter Monday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2016-11-22`` | T1 | the operator's own printed date; corroborated by the 2017-02-04 and 2017-05-05 captures |
| 2017-05-01 | closed | `Early May Bank Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2016-11-22`` | T1 | the operator's own printed date; corroborated by the 2017-02-04 and 2017-05-05 captures |
| 2017-05-29 | closed | `Spring Bank Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2016-11-22`` | T1 | the operator's own printed date; corroborated by the 2017-02-04 and 2017-05-05 captures |
| 2017-08-28 | closed | `Summer Bank Holiday` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2016-11-22`` | T1 | the operator's own printed date; corroborated by the 2017-02-04 and 2017-05-05 captures |
| 2017-12-22 | unsourced | `Christmas` — `Markets closing process commences from 12:30 London time. Standard settlement day` | ``LSE-LSEGBUSDAYS-2016-11-22`` | T1 | The calendar gives the start of the closing process. N18/19 confirms that the normal noon auction does not apply. The full half-day phases are unavailable (#421). |
| 2017-12-25 | closed | `Christmas Day` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2016-11-22`` | T1 | the operator's own printed date; corroborated by the 2017-02-04, 2017-05-05 and 2017-12-02 captures |
| 2017-12-26 | closed | `Boxing Day` — `NON-trading day & NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2016-11-22`` | T1 | the operator's own printed date; corroborated by the 2017-02-04, 2017-05-05 and 2017-12-02 captures |
| 2017-12-29 | unsourced | `New Year` — `Markets closing process commences from 12:30 London time. Standard settlement day` | ``LSE-LSEGBUSDAYS-2016-11-22`` | T1 | The calendar gives the start of the closing process. N18/19 confirms that the normal noon auction does not apply. The full half-day phases are unavailable (#421). |

### 2018

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2018-01-01 | closed | `New Year's Day` — `NON-trading day. Also NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2017-12-02`` | T1 | the operator's own printed date; corroborated by the 2017-02-04 and 2018-02-03 captures |
| 2018-03-30 | closed | `Good Friday` — `NON-trading day. Also NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2017-12-02`` | T1 | the operator's own printed date; corroborated by the 2018-02-03 and 2018-05-03 captures |
| 2018-04-02 | closed | `Easter Monday` — `NON-trading day. Also NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2017-12-02`` | T1 | the operator's own printed date; corroborated by the 2018-02-03 and 2018-05-03 captures |
| 2018-05-07 | closed | `Early May Bank Holiday` — `NON-trading day. Also NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2017-12-02`` | T1 | the operator's own printed date; corroborated by the 2018-02-03 and 2018-05-03 captures |
| 2018-05-28 | closed | `Spring Bank Holiday` — `NON-trading day. Also NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2017-12-02`` | T1 | the operator's own printed date; corroborated by the 2018-02-03 and 2018-05-03 captures |
| 2018-08-27 | closed | `Summer bank Holiday` — `NON-trading day. Also NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2017-12-02`` | T1 | the operator's own printed date; corroborated by the 2018-02-03, 2018-05-03 and 2018-10-01 captures |
| 2018-12-24 | unsourced | `Christmas Eve` — `Markets closing process commences from 12:30 London time. Standard settlement day` | ``LSE-LSEGBUSDAYS-2017-12-02`` | T1 | The calendar gives the start of the closing process. N18/19 confirms that the normal noon auction does not apply. The full half-day phases are unavailable (#421). |
| 2018-12-25 | closed | `Christmas Day` — `NON-trading day. Also NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2017-12-02`` | T1 | the operator's own printed date; corroborated by the 2018-02-03, 2018-05-03 and 2018-10-01 captures |
| 2018-12-26 | closed | `Boxing Day` — `NON-trading day. Also NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2017-12-02`` | T1 | the operator's own printed date; corroborated by the 2018-02-03, 2018-05-03 and 2018-10-01 captures |
| 2018-12-31 | unsourced | `New Year's Eve` — `Markets closing process commences from 12:30 London time. Standard settlement day` | ``LSE-LSEGBUSDAYS-2017-12-02`` | T1 | The calendar gives the start of the closing process. N18/19 confirms that the normal noon auction does not apply. The full half-day phases are unavailable (#421). |

### 2019

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2019-01-01 | closed | `New Year's Day` — `NON-trading day. Also NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2017-12-02`` | T1 | the operator's own printed date; corroborated by the 2018-02-03, 2018-05-03 and 2018-10-01 captures |
| 2019-04-19 | closed | `Good Friday` — `NON-trading day. Also NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2018-10-01`` | T1 | the operator's own printed date; corroborated by the 2019-03-26 capture |
| 2019-04-22 | closed | `Easter Monday` — `NON-trading day. Also NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2018-10-01`` | T1 | the operator's own printed date; corroborated by the 2019-03-26 capture |
| 2019-05-06 | closed | `Early May Bank Holiday` — `NON-trading day. Also NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2018-10-01`` | T1 | the operator's own printed date; corroborated by the 2019-03-26 capture |
| 2019-05-27 | closed | `Spring Bank Holiday` — `NON-trading day. Also NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2018-10-01`` | T1 | the operator's own printed date; corroborated by the 2019-03-26 and 2019-06-14 captures |
| 2019-08-26 | closed | `Summer Bank Holiday` — `NON-trading day. Also GBX/ GBP NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2019-03-26`` | T1 | the operator's own printed date; corroborated by the 2019-06-14 capture |
| 2019-12-24 | unsourced | `Christmas Eve` — `Markets closing process commences from 12:30 London time. Standard settlement day` | ``LSE-LSEGBUSDAYS-2019-03-26`` | T1 | The calendar gives the start of the closing process. N18/19 confirms that the normal noon auction does not apply. The full half-day phases are unavailable (#421). |
| 2019-12-25 | closed | `Christmas Day` — `NON-trading day. Also GBX/ GBP NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2019-03-26`` | T1 | the operator's own printed date; corroborated by the 2019-06-14, 2019-12-19 and 2020-03-17 captures |
| 2019-12-26 | closed | `Boxing Day` — `NON-trading day, Also GBX/ GBP NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2019-03-26`` | T1 | the operator's own printed date; corroborated by the 2019-06-14, 2019-12-19 and 2020-03-17 captures |
| 2019-12-31 | unsourced | `New Year's Eve` — `Markets closing process commences from 12:30 London time. Standard settlement day` | ``LSE-LSEGBUSDAYS-2019-03-26`` | T1 | The calendar gives the start of the closing process. N18/19 confirms that the normal noon auction does not apply. The full half-day phases are unavailable (#421). |

### 2020

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2020-01-01 | closed | `New Year's Day` — `NON-trading day. Also GBX / GBP NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2019-03-26`` | T1 | the operator's own printed date; corroborated by the 2019-06-14, 2019-12-19 and 2020-03-17 captures |
| 2020-04-10 | closed | `Good Friday` — `NON-trading day. Also GBX/ GBP NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2019-06-14`` | T1 | the operator's own printed date; corroborated by the 2019-12-19 and 2020-03-17 captures |
| 2020-04-13 | closed | `Easter Monday` — `NON-trading day. Also GBX/ GBP NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2019-06-14`` | T1 | the operator's own printed date; corroborated by the 2019-12-19 and 2020-03-17 captures |
| 2020-05-08 | closed | `Early May Bank Holiday (VE Day)` — `NON-trading day. Also GBX/ GBP NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2019-06-14`` | T1 | the operator's own printed date — the Early May holiday moved from Monday 4 May for the 75th anniversary; corroborated by the 2019-12-19 and 2020-03-17 captures |
| 2020-05-25 | closed | `Spring Bank Holiday` — `NON-trading day. Also GBX/ GBP NON-settlement day in EUI` | ``LSE-LSEGBUSDAYS-2019-06-14`` | T1 | the operator's own printed date; corroborated by the 2019-12-19, 2020-03-17 and 2020-05-11 captures |
| 2020-08-31 | closed | `Summer Bank Holiday` — `NON-trading day.` | ``LSE-LSEGBUSDAYS-2019-12-19`` | T1 | the operator's own printed date; corroborated by the 2020-03-17, 2020-05-11 and 2020-07-31 captures |
| 2020-12-24 | early close | `Christmas Eve` — `Markets closing process commences from 12:30 London time. Standard settlement day.` | ``LSE-LSEGBUSDAYS-2019-12-19`` | T1 | the printed event date; corroborated by the 2020-03-17, 2020-05-11, 2020-07-31 and 2020-12-21 captures |
| 2020-12-25 | closed | `Christmas Day` — `NON-trading day.` | ``LSE-LSEGBUSDAYS-2019-12-19`` | T1 | the operator's own printed date; corroborated by the 2020-03-17, 2020-05-11, 2020-07-31 and 2020-12-21 captures |
| 2020-12-28 | closed | `Boxing Day (substitute)` — `NON-trading day.` | ``LSE-LSEGBUSDAYS-2019-12-19`` | T1 | the operator's own substitute-day print; corroborated by the 2020-03-17, 2020-05-11, 2020-07-31 and 2020-12-21 captures |
| 2020-12-31 | early close | `New Year's Eve` — `Markets closing process commences from 12:30 London time. Standard settlement day.` | ``LSE-LSEGBUSDAYS-2019-12-19`` | T1 | the printed event date; corroborated by the 2020-03-17, 2020-05-11, 2020-07-31 and 2020-12-21 captures |

### 2021

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2021-01-01 | closed | `New Year's Day` — `NON-trading day.` | ``LSE-LSEGBUSDAYS-2019-12-19`` | T1 | the operator's own printed date; corroborated by the 2020-07-31, 2020-12-21 and 2021-01-21 captures |
| 2021-04-02 | closed | `Good Friday` — `NON-trading day.` | ``LSE-BUSDAYS-2020-12-21`` | T1 | the operator's own printed date; corroborated by the 2021-01-21 capture |
| 2021-04-05 | closed | `Easter Monday` — `NON-trading day.` | ``LSE-BUSDAYS-2020-12-21`` | T1 | the operator's own printed date; corroborated by the 2021-01-21 capture |
| 2021-05-03 | closed | `Early May Bank Holiday` — `NON-trading day.` | ``LSE-BUSDAYS-2020-12-21`` | T1 | the operator's own printed date; corroborated by the 2021-01-21 capture |
| 2021-05-31 | closed | `Spring Bank Holiday` — `NON-trading day.` | ``LSE-BUSDAYS-2020-12-21`` | T1 | the operator's own printed date; corroborated by the 2021-01-21 capture |
| 2021-08-30 | closed | `Summer Bank Holiday` — `NON-trading day.` | ``LSE-BUSDAYS-2020-12-21`` | T1 | the operator's own printed date; corroborated by the 2021-01-21 capture |
| 2021-12-24 | early close | `Christmas Eve` — `Markets closing process commences from 12:30 London time. Standard settlement day.` | ``LSE-BUSDAYS-2020-12-21`` | T1 | the printed event date; corroborated by the 2021-01-21 capture |
| 2021-12-27 | closed | `Christmas Day (substitute)` — `NON-trading day.` | ``LSE-BUSDAYS-2020-12-21`` | T1 | the operator's own substitute-day print; corroborated by the 2021-01-21 capture |
| 2021-12-28 | closed | `Boxing Day (Substitute)` — `NON-trading day.` | ``LSE-BUSDAYS-2020-12-21`` | T1 | the operator's own substitute-day print; corroborated by the 2021-01-21 capture |
| 2021-12-31 | early close | `New Year's Eve` — `Markets closing process commences from 12:30 London time. Standard settlement day.` | ``LSE-BUSDAYS-2020-12-21`` | T1 | the printed event date; corroborated by the 2021-01-21 capture |

### 2022

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2022-01-03 | closed | `New Year's Day (substitute)` — `NON-trading day.` | ``LSE-BUSDAYS-2022-01-24`` | T1 | the operator's own substitute-day print |
| 2022-04-15 | closed | `Good Friday` — `NON-trading day.` | ``LSE-BUSDAYS-2022-01-24`` | T1 | the operator's own printed date; corroborated by the 2022-07-07 capture |
| 2022-04-18 | closed | `Easter Monday` — `NON-trading day.` | ``LSE-BUSDAYS-2022-01-24`` | T1 | the operator's own printed date; corroborated by the 2022-07-07 capture |
| 2022-05-02 | closed | `Early May Bank Holiday` — `NON-trading day.` | ``LSE-BUSDAYS-2022-01-24`` | T1 | the operator's own printed date |
| 2022-06-02 | closed | `Spring Bank Holiday` — `NON-trading day.` | ``LSE-BUSDAYS-2022-01-24`` | T1 | the operator's own printed date (moved for the Platinum Jubilee) |
| 2022-06-03 | closed | `Platinum Jubilee Bank Holiday` — `NON-trading day.` | ``LSE-BUSDAYS-2022-01-24`` | T1 | the operator's own printed date; corroborated by the 2022-07-07 capture |
| 2022-08-29 | closed | `Summer Bank Holiday` — `NON-trading day.` | ``LSE-BUSDAYS-2022-01-24`` | T1 | the operator's own printed date; corroborated by the 2022-07-07 capture |
| 2022-12-23 | early close | `Christmas Holiday half day` — `Markets closing process commences from 12:30 London time. Standard settlement day.` | ``LSE-BUSDAYS-2022-01-24`` | T1 | the printed event date; corroborated by the 2022-07-07 capture |
| 2022-12-26 | closed | `Boxing Day` — `NON-trading day.` | ``LSE-BUSDAYS-2022-01-24`` | T1 | the operator's own printed date; corroborated by the 2022-07-07 capture |
| 2022-12-27 | closed | `Christmas Day (substitute day)` — `NON-trading day.` | ``LSE-BUSDAYS-2022-01-24`` | T1 | the operator's own substitute-day print; corroborated by the 2022-07-07 capture |
| 2022-12-30 | early close | `New Year Holiday half day` — `Markets closing process commences from 12:30 London time. Standard settlement day.` | ``LSE-BUSDAYS-2022-01-24`` | T1 | the printed event date; corroborated by the 2022-07-07 capture |

### 2023

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2023-01-02 | closed | `New Year Day (substitute day)` — `NON-trading day.` | ``LSE-BUSDAYS-2022-01-24`` | T1 | the operator's own substitute-day print |
| 2023-04-07 | closed | `Good Friday` — `NON-trading day.` | ``LSE-BUSDAYS-API-2023-04-10`` | T1 | the operator's own printed date; corroborated by the 2022-07-07 capture |
| 2023-04-10 | closed | `Easter Monday` — `NON-trading day.` | ``LSE-BUSDAYS-API-2023-04-10`` | T1 | the operator's own printed date; corroborated by the 2022-07-07 capture |
| 2023-05-01 | closed | `Early May Bank Holiday` — `NON-trading day.` | ``LSE-BUSDAYS-API-2023-04-10`` | T1 | the operator's own printed date |
| 2023-05-08 | closed | `Bank Holiday for the coronation of King Charles III` — `NON-trading day.` | ``LSE-BUSDAYS-API-2023-04-10`` | T1 | the operator's own printed date |
| 2023-05-29 | closed | `Spring Bank Holiday` — `NON-trading day.` | ``LSE-BUSDAYS-API-2023-04-10`` | T1 | the operator's own printed date |
| 2023-08-28 | closed | `Summer Bank Holiday` — `NON-trading day.` | ``LSE-BUSDAYS-API-2023-04-10`` | T1 | the operator's own printed date; corroborated by the 2022-07-07 capture |
| 2023-12-22 | early close | `Christmas Holiday half day` — `Markets closing process commences from 12:30 London time. Standard settlement day.` | ``LSE-BUSDAYS-API-2023-04-10`` | T1 | the printed event date |
| 2023-12-25 | closed | `Christmas Day` — `NON-trading day.` | ``LSE-BUSDAYS-API-2023-04-10`` | T1 | the operator's own printed date |
| 2023-12-26 | closed | `Boxing Day` — `NON-trading day.` | ``LSE-BUSDAYS-API-2023-04-10`` | T1 | the operator's own printed date |
| 2023-12-29 | early close | `New Year Holiday half day` — `Markets closing process commences from 12:30 London time. Standard settlement day.` | ``LSE-BUSDAYS-API-2023-04-10`` | T1 | the printed event date |

### 2024

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2024-01-01 | closed | `New Year Day` — `NON-trading day.` | ``LSE-BUSDAYS-API-2023-04-10`` | T1 | the operator's own printed date |
| 2024-03-29 | closed | `Good Friday` — `NON-trading day.` | ``LSE-BUSDAYS-2024-02-07`` | T1 | the operator's own printed date; corroborated by the 2024-03-08 capture |
| 2024-04-01 | closed | `Easter Monday` — `NON-trading day.` | ``LSE-BUSDAYS-2024-02-07`` | T1 | the operator's own printed date; corroborated by the 2024-03-08 capture |
| 2024-05-06 | closed | `Early May Bank Holiday` — `NON-trading day.` | ``LSE-BUSDAYS-2024-02-07`` | T1 | the operator's own printed date; corroborated by the 2024-03-08 capture |
| 2024-05-27 | closed | `Spring Bank Holiday` — `NON-trading day.` | ``LSE-BUSDAYS-2024-02-07`` | T1 | the operator's own printed date; corroborated by the 2024-03-08 capture |
| 2024-08-26 | closed | `Summer Bank Holiday` — `NON-trading day.` | ``LSE-BUSDAYS-2024-02-07`` | T1 | the operator's own printed date; corroborated by the 2024-03-08 capture |
| 2024-12-24 | early close | `Christmas Holiday half day` — `Markets closing process commences from 12:30 London time. Standard settlement day.` | ``LSE-BUSDAYS-2024-02-07`` | T1 | the printed event date; corroborated by the 2024-03-08 capture |
| 2024-12-25 | closed | `Christmas Day` — `NON-trading day.` | ``LSE-BUSDAYS-2024-02-07`` | T1 | the operator's own printed date; corroborated by the 2024-03-08 capture |
| 2024-12-26 | closed | `Boxing Day` — `NON-trading day.` | ``LSE-BUSDAYS-2024-02-07`` | T1 | the operator's own printed date; corroborated by the 2024-03-08 capture |
| 2024-12-31 | early close | `New Year Holiday half day` — `Markets closing process commences from 12:30 London time. Standard settlement day.` | ``LSE-BUSDAYS-2024-02-07`` | T1 | the printed event date; corroborated by the 2024-03-08 capture |

### 2025

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2025-01-01 | closed | `New Year Day` — `Wednesday 1 January 2025` — `NON-trading day.` | `LSE-BUSDAYS-2024-02-07` | T1 | the operator's own event date; no overnight session, so the trade date is the same civil day |
| 2025-04-18 | closed | `Friday 18 April 2025` — `NON-trading day.` | `LSE-BUSDAYS-2025-PUBLIC-MIRROR` | T1 | operator table screenshot, PDF page 14; event date equals trade date |
| 2025-04-21 | closed | `Monday 21 April 2025` — `NON-trading day.` | `LSE-BUSDAYS-2025-PUBLIC-MIRROR` | T1 | operator table screenshot, PDF page 14; event date equals trade date |
| 2025-05-05 | closed | `Monday 5 May 2025` — `NON-trading day.` | `LSE-BUSDAYS-2025-PUBLIC-MIRROR` | T1 | operator table screenshot, PDF page 14; event date equals trade date |
| 2025-05-26 | closed | `Monday 26 May 2025` — `NON-trading day.` | `LSE-BUSDAYS-2025-PUBLIC-MIRROR` | T1 | operator table screenshot, PDF page 14; event date equals trade date |
| 2025-08-25 | closed | `Monday 25 August 2025` — `NON-trading day.` | `LSE-BUSDAYS-2025-PUBLIC-MIRROR` | T1 | operator table screenshot, PDF page 14; event date equals trade date |
| 2025-12-24 | early close | `Christmas Holiday half day` — `Markets closing process commences from 12:30 London time.` | `LSE-BUSDAYS-2025-12-18` | T1 | the printed event date 24 December 2025; the day's final close is the printed 12:30 London time |
| 2025-12-25 | closed | `Christmas Day` — `Thursday 25 December 2025` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own event date; trade date is the same civil day |
| 2025-12-26 | closed | `Boxing Day` — `Friday 26 December 2025` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own event date; trade date is the same civil day |
| 2025-12-31 | early close | `New Year's Holiday half day` — `Markets closing process commences from 12:30 London time.` | `LSE-BUSDAYS-2025-12-18` | T1 | the printed event date 31 December 2025; the day's final close is the printed 12:30 London time |

### 2026

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2026-01-01 | closed | `New Year's Day` — `Thursday 1 January 2026` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own event date; trade date is the same civil day |
| 2026-04-03 | closed | `Good Friday` — `Friday 3 April 2026` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own event date; trade date is the same civil day |
| 2026-04-06 | closed | `Easter Monday` — `Monday 6 April 2026` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own event date; trade date is the same civil day |
| 2026-05-04 | closed | `Early May Bank Holiday` — `Monday 4 May 2026` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own event date; corroborated by the 2026-06-17 capture |
| 2026-05-25 | closed | `Spring Bank Holiday` — `Monday 25 May 2026` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own event date; corroborated by the 2026-06-17 capture |
| 2026-08-31 | closed | `Summer Bank Holiday` — `Monday 31 August 2026` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own event date; corroborated by the live table |
| 2026-12-24 | replacement blocks | Opening call 07:50, randomized uncross from 08:00, regular trading to 12:30, closing call until randomized uncross from 12:35, and crossing to 12:40 London time | `LSE-SETS-L1-2026-11-27` | T1 | The Business Days calendar (`LSE-BUSDAYS-2025-12-18`) names the date. The SETS-L1 early-close column supplies the full schedule. |
| 2026-12-25 | closed | `Christmas Day` — `Friday 25 December 2026` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own event date; corroborated by the live table |
| 2026-12-28 | closed | `Boxing Day (substitute)` — `Monday 28 December 2026` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own substitute-day print; trade date is the same civil day |
| 2026-12-31 | replacement blocks | Opening call 07:50, randomized uncross from 08:00, regular trading to 12:30, closing call until randomized uncross from 12:35, and crossing to 12:40 London time | `LSE-SETS-L1-2026-11-27` | T1 | The Business Days calendar (`LSE-BUSDAYS-2025-12-18`) names the date. The SETS-L1 early-close column supplies the full schedule. |

### 2027

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2027-01-01 | closed | `New Year's Day` — `Friday 1 January 2027` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own event date; corroborated by the live table |
| 2027-03-26 | closed | `Good Friday` — `Friday 26 March 2027` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own event date; corroborated by the live table |
| 2027-03-29 | closed | `Easter Monday` — `Monday 29 March 2027` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own event date; corroborated by the live table |
| 2027-05-03 | closed | `Early May Bank Holiday` — `Monday 3 May 2027` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own event date; corroborated by the live table |
| 2027-05-31 | closed | `Spring Bank Holiday` — `Monday 31 May 2027` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own event date; corroborated by the live table |
| 2027-08-30 | closed | `Summer Bank Holiday` — `Monday 30 August 2027` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own event date; corroborated by the live table |
| 2027-12-24 | replacement blocks | Opening call 07:50, randomized uncross from 08:00, regular trading to 12:30, closing call until randomized uncross from 12:35, and crossing to 12:40 London time | `LSE-SETS-L1-2026-11-27` | T1 | The Business Days calendar (`LSE-BUSDAYS-2025-12-18`) names the date. The SETS-L1 early-close column supplies the full schedule. |
| 2027-12-27 | closed | `Christmas Day (substitute)` — `Monday 27 December 2027` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own substitute-day print; corroborated by the live table |
| 2027-12-28 | closed | `Boxing Day (substitute)` — `Tuesday 28 December 2027` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own substitute-day print; corroborated by the live table |
| 2027-12-31 | replacement blocks | Opening call 07:50, randomized uncross from 08:00, regular trading to 12:30, closing call until randomized uncross from 12:35, and crossing to 12:40 London time | `LSE-SETS-L1-2026-11-27` | T1 | The Business Days calendar (`LSE-BUSDAYS-2025-12-18`) names the date. The SETS-L1 early-close column supplies the full schedule. |

### 2028

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2028-01-03 | closed | `New Year's Day (substitute)` — `Monday 3 January 2028` — `NON-trading day.` | `LSE-BUSDAYS-2025-12-18` | T1 | the operator's own substitute-day print (1 January 2028 is a Sunday); the final row the 2025-12-18 capture's table prints, keyed to its earliest print; corroborated by the 2026-06-17 capture and the live table |
| 2028-04-14 | closed | `Good Friday` — `Friday 14 April 2028` — `NON-trading day.` | `LSE-BUSDAYS-2026-06-17` | T1 | the operator's own event date; corroborated by the live table re-read byte-identically 2026-10-13 |
| 2028-04-17 | closed | `Easter Monday` — `Monday 17 April 2028` — `NON-trading day.` | `LSE-BUSDAYS-2026-06-17` | T1 | the operator's own event date; corroborated by the live table re-read byte-identically 2026-10-13 |
| 2028-05-01 | closed | `Early May Bank Holiday` — `Monday 1 May 2028` — `NON-trading day.` | `LSE-BUSDAYS-2026-06-17` | T1 | the operator's own event date; corroborated by the live table re-read byte-identically 2026-10-13 |
| 2028-05-29 | closed | `Spring Bank Holiday` — `Monday 29 May 2028` — `NON-trading day.` | `LSE-BUSDAYS-2026-06-17` | T1 | the operator's own event date; corroborated by the live table re-read byte-identically 2026-10-13 |
| 2028-08-28 | closed | `Summer Bank Holiday` — `Monday 28 August 2028` — `NON-trading day.` | `LSE-BUSDAYS-2026-06-17` | T1 | the operator's own event date; corroborated by the live table re-read byte-identically 2026-10-13 |
| 2028-12-22 | replacement blocks | Opening call 07:50, randomized uncross from 08:00, regular trading to 12:30, closing call until randomized uncross from 12:35, and crossing to 12:40 London time | `LSE-SETS-L1-2026-11-27` | T1 | The Business Days calendar (`LSE-BUSDAYS-2026-06-17`) names the date. The SETS-L1 early-close column supplies the full schedule. |
| 2028-12-25 | closed | `Christmas Day` — `Monday 25 December 2028` — `NON-trading day.` | `LSE-BUSDAYS-2026-06-17` | T1 | the operator's own event date; corroborated by the live table re-read byte-identically 2026-10-13 |
| 2028-12-26 | closed | `Boxing Day` — `Tuesday 26 December 2028` — `NON-trading day.` | `LSE-BUSDAYS-2026-06-17` | T1 | the operator's own event date; the trading arrangement prints `NON-trading day.` while the OTC/SI service-availability cell reads `To be confirmed` — that column is not the trading column; corroborated by the live table re-read byte-identically 2026-10-13 |
| 2028-12-29 | replacement blocks | Opening call 07:50, randomized uncross from 08:00, regular trading to 12:30, closing call until randomized uncross from 12:35, and crossing to 12:40 London time | `LSE-SETS-L1-2026-11-27` | T1 | The Business Days calendar (`LSE-BUSDAYS-2026-06-17`) names the date. The SETS-L1 early-close column supplies the full schedule. |

### 2029

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2029-01-01 | closed | `New Year's Day` — `Monday 1 January 2029` — `NON-trading day.` | `LSE-BUSDAYS-2026-06-17` | T1 | the operator's own event date; the last date the rolling table prints; corroborated by the live table re-read byte-identically 2026-10-13 |

**Future SETS half days, reviewed 2026-11-27 UTC.** The Business Days calendar names
the six December half days in 2026 through 2028 and identifies 12:30 as the start of
the closing process. The production workbook's `Trading Cycles` sheet, SETS-L1 rows
18–27, uses columns F/G for the final trading day before Christmas and the final
trading day of each year. It gives a 07:50 opening call, a randomized uncross from
08:00, continuous trading through 12:30, a closing call through the randomized
uncross from 12:35, then Auction Volume Discovery and Closing Price Crossing until
the scheduled 12:40 boundary. There is no noon auction in the half-day columns.
The earlier notice N18/19 attachment, Topic 3, expressly excluded these half days
from the old noon auction.

The Trading Cycles legend allows 30 seconds of randomization. The replacement
classifies each scheduled call before its nominal uncross as order entry, with
the possible uncross period in extended hours. The latest unextended edges,
08:00:30 and 12:35:30, separate the opening uncross from regular trading and the
closing uncross from the crossing session. MIT201 Issue 15.9 §§4.5, 5.4 and 7.2
explain order entry in auction calls, crossing-price executions and the price-
or market-order extensions that can delay these events. The calendar describes
the scheduled market-wide envelope. Instrument-specific extensions, an uncross
that produces no executions and the resulting absence of crossing in that
instrument depend on the live book.

The workbook labels 05:05–07:50 as Pre-Trading. MIT801 Issue 22.1, Codes and Reasons,
lists matching-engine reject 9014 for the pre-trading state and reject 9011 for
the post-close state. The operator's SETS-aligned International Order Book guide
describes off-book reporting before the opening call, order entry during the call,
and deletion and reporting during post-close. The replacement begins accepting
orders at 07:50 and ends the executable envelope at 12:40. It excludes the
post-close state through 13:15. Issue [#421](https://github.com/SharurTrading/exchange-hours-rs/issues/421) tracks the ordinary pre-trading history. The five operator artifacts are saved under
`holidays/raw/lse-sets-half-days-2026-11-27/` in the research store.

The eight 2016–2019 year-end half days are withheld. Outside that span, the
other earlier audited half days retain the scalar 12:30 close from their own
calendar captures.

### Documents

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `LSE-TIS105-INDEX` | January 2010 edition identification | <https://web.archive.org/web/20100913071303id_/http://www.londonstockexchange.com:80/products-and-services/technical-library/technical-specifications/technical-specifications.htm> | Wayback capture 2010-09-13 07:13:03 UTC, `id_` replay retrieved 2026-12-11 UTC | T1 | `7a3de5e42186bdb3b39da31bb7c3fc102bc25b694716fb623344727e32dcb5ab` |
| `LSE-TIS105-JAN-2010` | TradElect SETS schedule and new-order eligibility | <https://web.archive.org/web/20101007112905id_/http://www.londonstockexchange.com/products-and-services/technical-library/technical-specifications/mifidoctmarketconfigmatrix.xls> | Wayback capture 2010-10-07 11:29:05 UTC, `id_` replay retrieved 2026-12-11 UTC | T1 | `9d72699d5371c5046fcbf403a0b05e16ee496298a3416914319a72741d3c6c54` |
| `LSE-MIT201-12.4+` | July 2015 Closing Price Publication order handling | <https://web.archive.org/web/20150905112609id_/http://www.londonstockexchange.com/products-and-services/technical-library/millennium-exchange-technical-specifications/mit201010715.doc> | Wayback capture 2015-09-05 11:26:09 UTC, `id_` replay retrieved 2026-12-11 UTC | T1 | `102b939eb742f32ecf405e82db3315f238e53841d79a40cefc423d8c70b71aeb` |
| `LSE-MIT201-7.1` | Early Millennium trading phases | <https://web.archive.org/web/20110201193513id_/http://www.londonstockexchange.com/products-and-services/millennium-exchange/millennium-exchange-migration/mit201v71.pdf> | Wayback capture 2011-02-01 19:35:13 UTC, `id_` replay retrieved 2026-12-11 UTC | T1 | `65439b43f4a252d534203b1c71c2ddee0d1fd33d39b42a8470424ff4dd3f3c91` |
| `LSE-MIT203-7` | Early Millennium order management | <https://web.archive.org/web/20110201193516id_/http://www.londonstockexchange.com/products-and-services/millennium-exchange/millennium-exchange-migration/mit203v7.pdf> | Wayback capture 2011-02-01 19:35:16 UTC, `id_` replay retrieved 2026-12-11 UTC | T1 | `93c62ade7b9654900bd495c12c8cdb4924ed15907c20715dcb587c6f33ea2654` |
| `LSE-MIT-PARAMETERS-V3` | Millennium launch SETS cycle | <https://web.archive.org/web/20110201193500id_/http://www.londonstockexchange.com/products-and-services/millennium-exchange/millennium-exchange-migration/mitparametersversion3.xls> | Wayback capture 2011-02-01 19:35:00 UTC, `id_` replay retrieved 2026-12-11 UTC | T1 | `4c70fdb9f5cc4aac9e5740213d9e8a52bd7bd5c5a0ced1e4842d30fd067a80c0` |
| `LSE-MIT-PARAMETERS-2011-06` | Millennium SETS phase corroboration | <https://web.archive.org/web/20110626103604id_/http://www.londonstockexchange.com:80/products-and-services/trading-services/millennium-exchange-business-parameters.xls> | Wayback capture 2011-06-26 10:36:04 UTC, `id_` replay retrieved 2026-12-11 UTC | T1 | `14c3a688cd64dd92a0c201cdcafb2a1a7f88ca48f123ddc0df4fa9316adb0bb0` |
| `LSE-MIT801-11` | 2015 matching-engine rejection table | <https://web.archive.org/web/20150905112448id_/http://www.londonstockexchange.com/products-and-services/technical-library/millennium-exchange-technical-specifications/mit801160615.xls> | Wayback capture 2015-09-05 11:24:48 UTC, `id_` replay retrieved 2026-12-11 UTC | T1 | `14ef69f466e4385db6e948aae48f990081078b631393f50ad62255f8c553f793` |
| `LSE-MIT-PARAMETERS-2015-07` | 2015 SETS ordinary and shortened phase template | <https://web.archive.org/web/20150905123552id_/http://www.londonstockexchange.com/products-and-services/technical-library/millennium-exchange-technical-specifications/mitparam010715.xls> | Wayback capture 2015-09-05 12:35:52 UTC, `id_` replay retrieved 2026-12-11 UTC | T1 | `18d31f8eaa2478a6f2965924c4d13474e57db2cdfeaa13256a7f1e57dde62bda` |
| `LSE-MIT-PARAMETERS-DRAFT-6.8` | Shortened phase corroboration only, draft | <https://web.archive.org/web/20191118054343id_/https://www.londonstockexchange.com/products-and-services/technical-library/millennium-exchange-technical-specifications/draftmifidiimillenniumexchangetradechobusinessparameters68.xls> | Wayback capture 2019-11-18 05:43:43 UTC, `id_` replay retrieved 2026-12-11 UTC | T1 | `81338189142034d98a678eb898b74ce1999fdd484939575c45aab495790e76e2` |
| `LSE notice N15/20` | 2020-09-21 onward | <https://docs.londonstockexchange.com/resources/lse-notices/2020/09/14/n1520.pdf> | retrieved 2026-11-27 06:37:30 UTC | T1 | `86dc935dec6067c9f36d01df1a91f904eea809e9d42c58ee319c26a549dee180` |
| `LSE-SETS-L1-2026-11-27` | 2026-12-24 .. 2028-12-29 | <https://www.londonstockexchange.com/content/dam/lse/en_us/documents/technical-library/millennium-exchange-and-tradecho-business-parameters.xlsx> | retrieved 2026-11-27 06:31:11 UTC | T1 | `c6779adfc40993c0f4e882957612c860aa6a35d70e804852eb20c460474952d2` |
| `LSE-MIT201-15.9` | current phase definitions | <https://www.londonstockexchange.com/content/dam/lse/en_us/documents/technical-library/mit201-guide-to-the-trading-system-issue-15-9.pdf> | retrieved 2026-11-27 06:32:14 UTC | T1 | `84217c4e36553b3a55b9a54eab3bc1fed10b2e8a5c2282dcdbbbef1886e465ab` |
| `LSE-MIT801-22.1` | current matching-engine reject codes | <https://www.londonstockexchange.com/content/dam/lse/en_us/documents/technical-library/mit801-reject-codes-issue-22-1.xlsx> | retrieved 2026-11-27 06:34:20 UTC | T1 | `9246905a658da06f102d62070c182a14f25f6263ed76ff7127d55cc5968a33eb` |
| `LSE-IOB-INTRO-2026-11-27` | SETS-aligned phase descriptions | <https://www.londonstockexchange.com/content/dam/lse/en_us/documents/order-book/lse-international-order-book-introduction-sheet.pdf> | retrieved 2026-11-27 06:36:14 UTC | T1 | `1a25decc36eb8c3e0f0235dc1286e80fe01f9ccd10c2391cb65a617dc7310ed3` |
| `LSE-N18-19-ATTACH1` | 2019 half-day noon-auction exception | <https://docs.londonstockexchange.com/resources/lse-notices/2019/12/10/n1819_attach1.pdf> | retrieved 2026-11-27 06:37:39 UTC | T1 | `e3aed1ab62d6b9df0ab4a1db7f95fa2abad40a3aea8592a129173698934ffe3d` |
| `LSE-BUSDAYS-2010-01-30` | 2010-01-01 .. 2011-01-03 | <https://web.archive.org/web/20100130065529id_/http://www.londonstockexchange.com/about-the-exchange/company-overview/business-days/business-days.htm> | Wayback `id_` replay of capture `20100130065529`, retrieved 2026-09-29 05:30 UTC | T1 | `f1d64609b54a52ed2496fd105819c055789bb583e7d5c7577f1351691ab2a25e` |
| `LSE-BUSDAYS-2010-10-07` | 2010-01-01 .. 2011-12-30 | <https://web.archive.org/web/20101007091122id_/http://www.londonstockexchange.com/about-the-exchange/company-overview/business-days/business-days.htm> | Wayback `id_` replay of capture `20101007091122`, retrieved 2026-09-29 05:30 UTC | T1 | `ac99b16b81d82eba2c0557e727077f071fa477140293fe24ff1a2e434b886974` |
| `LSE-BUSDAYS-2010-12-03` | 2010-12-27 .. 2011-12-30 | <https://web.archive.org/web/20101203104856id_/http://www.londonstockexchange.com/about-the-exchange/company-overview/business-days/business-days.htm> | Wayback `id_` replay of capture `20101203104856`, retrieved 2026-09-29 05:30 UTC | T1 | `4416ea2bc9604d2370b35c8f1ae83221391b8087e5eba97734c7ea9f0eaef53f` |
| `LSE-BUSDAYS-2011-02-01` | 2011-01-03 .. 2011-12-30 | <https://web.archive.org/web/20110201180705id_/http://www.londonstockexchange.com/about-the-exchange/company-overview/business-days/business-days.htm> | Wayback `id_` replay of capture `20110201180705`, retrieved 2026-09-29 05:30 UTC | T1 | `2eb6f1af8aafb912d2096264b91c3ff8e09ebd44df1e8baf01825cd5b92bafbb` |
| `LSE-BUSDAYS-2011-12-27` | 2011-12-26 .. 2012-12-31 | <https://web.archive.org/web/20111227075826id_/http://www.londonstockexchange.com/about-the-exchange/company-overview/business-days/business-days.htm> | Wayback `id_` replay of capture `20111227075826`, retrieved 2026-09-29 05:30 UTC | T1 | `2ca2bf1e08277cb0314229ea354f1532261e9dcba60eccb50c63c5632af36316` |
| `LSE-BUSDAYS-2012-01-17` | 2012-01-02 .. 2012-12-31 | <https://web.archive.org/web/20120117133012id_/http://www.londonstockexchange.com/about-the-exchange/company-overview/business-days/business-days.htm> | Wayback `id_` replay of capture `20120117133012`, retrieved 2026-09-29 05:30 UTC | T1 | `9884a611e2743bc80ac54f98cf893647740613dda6b040118a921b6c741233b7` |
| `LSE-BUSDAYS-2013-01-01` | 2012-12-24 .. 2013-12-31 | <https://web.archive.org/web/20130101122127id_/http://www.londonstockexchange.com/about-the-exchange/company-overview/business-days/business-days.htm> | Wayback `id_` replay of capture `20130101122127`, retrieved 2026-09-29 05:30 UTC | T1 | `9defbe1e5f0ac1a1e4d4c2aa36b1c24bfdbde0da21e75be6afbba6da505eb5ba` |
| `LSE-BUSDAYS-2014-01-15` | 2013-12-24 .. 2015-01-01 | <https://web.archive.org/web/20140115110512id_/http://www.londonstockexchange.com/about-the-exchange/company-overview/business-days/business-days.htm> | Wayback `id_` replay of capture `20140115110512`, retrieved 2026-09-29 05:30 UTC | T1 | `14cfffbe01cc2d618aa9c0df5b04dd8f0b9e4ac781944e3b3389bf443ec50931` |
| `LSE-LSEGBUSDAYS-2015-01-03` | 2014-12-24 .. 2016-01-01 | <https://web.archive.org/web/20150103045430id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20150103045430`, retrieved 2026-10-02 UTC | T1 | `ce4ae71a9f28650fd18be394c52a8aa8d79b052038aadeebf82c94a9cc42ec6d` |
| `LSE-LSEGBUSDAYS-2015-04-05` | 2014-12-24 .. 2016-01-01 | <https://web.archive.org/web/20150405132414id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20150405132414`, retrieved 2026-10-02 UTC | T1 | `f176db644e228dc3abda9b35ffffd9e0f2af3c9c74a6c9a8010ef80d7769f4ea` |
| `LSE-LSEGBUSDAYS-2015-12-21` | 2015-12-24 .. 2017-01-02 | <https://web.archive.org/web/20151221080205id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20151221080205`, retrieved 2026-10-02 UTC | T1 | `b9a2f41338f4218302c8eed80d830ab9b78ff3eb296bc088bdf7a40a4688cb68` |
| `LSE-LSEGBUSDAYS-2016-01-18` | 2016-03-25 .. 2017-01-02 | <https://web.archive.org/web/20160118223452id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20160118223452`, retrieved 2026-10-02 UTC | T1 | `cd6a561ecaaba90eeb6ed4d72037fa74cc9aa258ff5320aa138b56bf3f9495db` |
| `LSE-LSEGBUSDAYS-2016-04-17` | 2016-03-25 .. 2017-01-02 | <https://web.archive.org/web/20160417162806id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20160417162806`, retrieved 2026-10-02 UTC | T1 | `12742854a82949f8fc1d20828676fc4dbbd27bf1cf8d60da9ba31a8549039566` |
| `LSE-LSEGBUSDAYS-2016-11-22` | 2016-12-23 .. 2018-01-01 | <https://web.archive.org/web/20161122160354id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20161122160354`, retrieved 2026-10-02 UTC | T1 | `28d39168f2563b922e08b814ae3d22a7e999cdc29eba01278059561395c8ffff` |
| `LSE-LSEGBUSDAYS-2017-02-04` | 2016-12-23 .. 2018-01-01 | <https://web.archive.org/web/20170204222808id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20170204222808`, retrieved 2026-10-02 UTC | T1 | `0ddf56559725a9e92bd9dad1a7f226b76fa52c867af536ba045a099e83328560` |
| `LSE-LSEGBUSDAYS-2017-05-05` | 2016-12-23 .. 2018-01-01 | <https://web.archive.org/web/20170505203121id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20170505203121`, retrieved 2026-10-02 UTC | T1 | `aa2945fcc327ad31ab3fc4e498a11d485bb4fbaab0dd334b27f9d14e7fb3dd5a` |
| `LSE-LSEGBUSDAYS-2017-12-02` | 2017-12-22 .. 2019-01-01 | <https://web.archive.org/web/20171202110229id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20171202110229`, retrieved 2026-10-02 UTC | T1 | `bf71ef582ca25a3f8ff0e2930d863d5acb67317762795b707372bceb07c0cb0c` |
| `LSE-LSEGBUSDAYS-2018-02-03` | 2017-12-22 .. 2019-01-01 | <https://web.archive.org/web/20180203095647id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20180203095647`, retrieved 2026-10-02 UTC | T1 | `16413c9465bf8d3bd909b8b67c1b7b87cfdfa8ee5ed560e5145098bd6c077a35` |
| `LSE-LSEGBUSDAYS-2018-05-03` | 2018-03-30 .. 2019-01-01 | <https://web.archive.org/web/20180503121105id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20180503121105`, retrieved 2026-10-02 UTC | T1 | `12a39452aef92b53044e4bdce9fe186cbfdd23839137944ce91194abd87b1bdd` |
| `LSE-LSEGBUSDAYS-2018-10-01` | 2018-08-27 .. 2019-05-27 | <https://web.archive.org/web/20181001173859id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20181001173859`, retrieved 2026-10-02 UTC | T1 | `ec2fd1ace6e7747a965c74c7fe23b3b9f872303c51bec85cc04b63b586b20c08` |
| `LSE-LSEGBUSDAYS-2019-03-26` | 2019-04-19 .. 2020-01-01 | <https://web.archive.org/web/20190326054958id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20190326054958`, retrieved 2026-10-02 UTC | T1 | `e8ef57a5bee4b009da09ea3772e6b49be73198b52b9fdad4f263a0af5e8f8632` |
| `LSE-LSEGBUSDAYS-2019-06-14` | 2019-08-26 .. 2020-05-25 | <https://web.archive.org/web/20190614074153id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20190614074153`, retrieved 2026-10-02 UTC | T1 | `a7745f884c79ab3683a219645f306950a782fb07d8f26e4fe9bb102eb6d99a09` |
| `LSE-LSEGBUSDAYS-2019-12-19` | 2019-12-24 .. 2021-01-01 | <https://web.archive.org/web/20191219013737id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20191219013737`, retrieved 2026-10-02 UTC | T1 | `d86ab5d9ce39a8d552e9f2a7a70d93c159ebc8fd4871729294b0e5135bd9a0d4` |
| `LSE-LSEGBUSDAYS-2020-03-17` | 2020-04-10 .. 2020-12-31 | <https://web.archive.org/web/20200317072237id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20200317072237` (gzip response decoded), retrieved 2026-10-02 UTC | T1 | `5e8911451971b371d7d70dc556ca8887feba8dd8c15c5eb101b6ea2dde314ed1` |
| `LSE-LSEGBUSDAYS-2020-05-11` | 2020-04-10 .. 2020-12-31 | <https://web.archive.org/web/20200511062750id_/http://www.lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days> | Wayback `id_` replay of capture `20200511062750` (gzip response decoded), retrieved 2026-10-02 UTC | T1 | `2bab0d7d84bed7347e17bbd3e880045f09877f0a00c1f2a8f9127ab818307310` |
| `LSE-NOTICE-2015-12-03` | 2015-12-24 .. 2015-12-31 | <https://web.archive.org/web/20170916002832id_/http://www.londonstockexchange.com/products-and-services/technical-library/service-announcements/2015/live-001-03122015.doc> | Wayback `id_` replay of capture `20170916002832`, retrieved 2026-10-02 UTC | T1 | `52044cc2fac37dbc3de24dac2c1a863a59cd09df4dd9b37f1b4b99ca594323a8` |
| `LSE-BUSDAYS-2020-07-31` | 2020-08-31 .. 2021-05-31 | <https://web.archive.org/web/20200731082235id_/https://www.londonstockexchange.com/trade/trading-access/business-days> | Wayback `id_` replay of capture `20200731082235`, retrieved 2026-09-29 05:31 UTC | T1 | `005b59af3fc83bcbfac0d96bb1cefaf9036134feeaf5fa0c58201a17841f240e` |
| `LSE-BUSDAYS-2020-12-21` | 2020-12-24 .. 2022-01-03 | <https://web.archive.org/web/20201221145636id_/https://www.londonstockexchange.com/trade/trading-access/business-days> | Wayback `id_` replay of capture `20201221145636`, retrieved 2026-09-29 05:31 UTC | T1 | `d1bf0e7da56dbd525afa6d28f2ec2306e2864902aaa26bd820cf4b727a14ba19` |
| `LSE-BUSDAYS-2021-01-21` | 2021-04-02 .. 2022-01-03 | <https://web.archive.org/web/20210121011235id_/https://www.londonstockexchange.com/trade/trading-access/business-days> | Wayback `id_` replay of capture `20210121011235`, retrieved 2026-09-29 05:31 UTC | T1 | `1ea15180a8868d07efe5a4b9a44e69429dbd5d1031cd6cccafffd118fc3fc962` |
| `LSE-BUSDAYS-2022-01-24` | 2021-08-30 .. 2023-01-02 | <https://web.archive.org/web/20220124140748id_/https://www.londonstockexchange.com/trade/trading-access/business-days> | Wayback `id_` replay of capture `20220124140748`, retrieved 2026-09-29 05:31 UTC | T1 | `d50c450a10954da7f44639241f215d3bc1ff9dafcff970eb7eb24409795f83b2` |
| `LSE-BUSDAYS-2022-07-07` | 2022-06-02 .. 2023-08-28 | <https://web.archive.org/web/20220707035146id_/https://www.londonstockexchange.com/trade/trading-access/business-days> | Wayback `id_` replay of capture `20220707035146`, retrieved 2026-09-29 05:31 UTC | T1 | `1f0050b6d4bb11f1d173faeac44600df0ee178404a5b9dbfb3699d523049b620` |
| `LSE-BUSDAYS-API-2023-04-10` | 2023-04-07 .. 2024-01-01 | <https://web.archive.org/web/20230410163738id_/https://api.londonstockexchange.com/api/v1/pages?path=securities-trading%2Ftrading-access%2Fbusiness-days&parameters=> | Wayback `id_` replay of capture `20230410163738`, retrieved 2026-09-29 05:36 UTC | T1 | `e4db7c06f9263f60ededc8fea5fecd6b58269d38928a0567b5e6950292f856e5` |
| `LSE-BUSDAYS-2024-02-07` | 2024-03-29 .. 2025-01-01 | <https://web.archive.org/web/20240207115235id_/https://api.londonstockexchange.com/api/v1/pages?path=equities-trading/business-days&parameters=> | Wayback `id_` replay of capture `20240207115235`, retrieved 2026-09-28 01:28 UTC | T1 | `4730c509be75be779d106ccad036eae4f515bc6524613951126b33491b40a90b` |
| `LSE-BUSDAYS-2024-03-08` | 2024-03-29 .. 2025-01-01 | <https://web.archive.org/web/20240308200156id_/https://api.londonstockexchange.com/api/v1/pages?path=equities-trading/business-days&parameters=> | Wayback `id_` replay of capture `20240308200156`, retrieved 2026-09-28 01:36 UTC | T1 | `dbcdccd7ef5bae333856d86819ad9f1908df3b5bab4fa6354e891d3ce99300db` |
| `LSE-BUSDAYS-2025-PUBLIC-MIRROR` | 2025-04-18 .. 2025-12-31 | <https://ekoninfochecker.efri.uniri.hr/wp-content/uploads/2025/07/Karla-Mijic-1.pdf> | Verbatim screenshot of operator Business Days table, PDF page 14; retrieved 2026-10-11 UTC | T1 | `f1b0cb2dd0280e0c6e7c69f201558cc337c6aa6b12a93fb7a695abce5709434f` |
| `LSE-BUSDAYS-2025-12-18` | 2025-12-24 .. 2028-01-03 | <https://web.archive.org/web/20251218172240id_/https://api.londonstockexchange.com/api/v1/pages?path=equities-trading/business-days&parameters=> | Wayback `id_` replay of capture `20251218172240`, retrieved 2026-09-28 01:30 UTC | T1 | `e7d81b189bd75137b2e51136b2d6979d780dd3d50b95c111ef5acbdd38d49a11` |
| `LSE-BUSDAYS-2026-06-17` | 2026-05-04 .. 2029-01-01 | <https://web.archive.org/web/20260617134453id_/https://api.londonstockexchange.com/api/v1/pages?path=equities-trading/business-days&parameters=> | Wayback `id_` replay of capture `20260617134453`, retrieved 2026-09-28 01:30 UTC | T1 | `1759a375014f079d7725ac0c08293073d9d27c8d9a28e1999d7f611d7145270a` |
| `LSE-BUSDAYS-LIVE-2026-09-28` | 2026-08-31 .. 2029-01-01 | <https://api.londonstockexchange.com/api/v1/pages?path=equities-trading/business-days> | retrieved 2026-09-28 01:16 | T1 | `4f9f6f3aef9ab02874112c05c0c07ac4529e6c38e7ad74d0aa41735853a87a7f` |

`LSE-BUSDAYS-2010-12-03` and `LSE-BUSDAYS-2011-02-01` corroborate the 2010-10-07 capture on
every row they share and add the one row it lacks (the Royal Wedding). `LSE-BUSDAYS-2010-01-30`,
`LSE-BUSDAYS-2012-01-17` and `LSE-BUSDAYS-2013-01-01` are likewise full-state corroborations
beside the earliest artifact that prints each of their years. In the lseg.com generation the
2015-04-05, 2015-12-21, 2016-04-17, 2017-05-05, 2018-05-03 and 2020-05-11 captures
corroborate the December captures that first print each year, and the 2020-03-17 capture is
dated inside the former 2020-01-01..2020-05-25 window (it prints 2020-04-10..2020-12-31).
`LSE-NOTICE-2015-12-03` keys no row: it is the operator's own service announcement restating
the 2015 half days and pointing at `www.lseg.com/businessdays`, the pointer that led to the
lseg.com channel. `LSE-BUSDAYS-2021-01-21` and `LSE-BUSDAYS-2022-07-07` corroborate the
December captures before them. `LSE-BUSDAYS-2024-03-08`
keys no row: it confirms the February capture's 2025-01-01 endpoint and that no further 2025
rows were listed at that date. `LSE-BUSDAYS-2026-06-17` keys the ten rows its table first
prints, 2028-04-14 through 2029-01-01 — the operator extended the rolling table's horizon
past the 2027 year-end between the December 2025 and June 2026 captures, so the June
capture is the earliest artifact those dates answer from; the 2028-01-03 substitute row
is keyed one document earlier, to `LSE-BUSDAYS-2025-12-18`, whose own table ends with it.
`LSE-BUSDAYS-LIVE-2026-09-28` keys no row: it corroborates the two captures' rows on
every date they share — which is what lets one document id carry 2026 and 2027 — and the
2026-10-13 forward-monitoring sweep re-read the live API byte-identically (same sha256;
store `holidays/raw/europe-forward-2026-10-13/lse/lse_business_days_api.live-20261013T232722Z.html`,
retrieved 2026-10-13 23:27 UTC), the re-check that confirmed the 2028 arrangements
unchanged and moved the audited window to 2029-01-01. The store's
`holidays/raw/equities/lse/
2025-2027/` holds the 2025-2027 artifacts with its own index,
`holidays/raw/equities/lse/2010-2024/` holds the fourteen 2010-2024 `.htm`/SPA/API artifacts
above, and `holidays/raw/equities/lse/evidence-thread/` holds the lseg.com captures and the
2015 announcement (sha256s in `SHA256SUMS-lseg-2026-10-02.txt`, the hunt record in that
directory's `INDEX.md`).

## Gaps and residual risks

- **Ordinary SETS opening order admission.** The January 2010 TradElect
  configuration matrix TIS105, identified by the operator's technical
  index, assigns the exhibited SETS sectors an `OPEN` period from 07:00
  before the admission-enabled `PMMP` starts at 07:50 (sheet 5OM).
  Sheet 5PU disables participant entry in `OPEN`; 5HV rejects every
  validity type, including At the Open, and 5PM disallows all new
  order and quote entries while allowing some deletions. The operator's
  TradElect production workbook independently distinguishes 07:15 manual
  reporting from the 07:50 auction call. Neither cancellations nor
  trade reporting show a new-order queue.

  Millennium's February 2011 go-live notice and its February and June
  business parameters identify 07:50 as the opening call. The early
  MIT201 places order entry in the auction call. It distinguishes the
  preceding Start of Trading, where MIT203 documents a mass-cancellation
  rejection. MIT801 issue 11 (2015) carries matching-engine reject 009014
  for Pre-Trading. The production workbook of that era names 07:00–07:50
  Pre-Trading. The current production workbook starts that state at 05:05
  and still starts the order-admitting call at 07:50. Current MIT801
  documents the same pre-trading rejection. Existing GTD orders and their
  market-data dissemination do not show new member submissions.

  The normal week serves 07:50 as the common order-admitting boundary
  across the observed production states. This removes the unsupported
  earlier admission claim without adding a cutover date. The surviving
  early Millennium documents do not include an exhaustive pre-call
  validation matrix for every order type; #421 retains that residual.

- **2016–2019 shortened sessions.** The July 2015 published SETS workbook
  shows regular trading to 12:30, the closing call into its 12:35
  randomized uncross, one nominal second of Closing Price Publication,
  and crossing scheduled to 12:40. N01/16 explicitly exempts the Christmas
  and New Year half days from its new noon auction. A later production
  ICSD ETF description says its instruments follow the SETS cycle and
  shows the same nominal half-day phases. The archived v6.8 draft
  corroborates the 12:30, 12:35 and 12:40 boundaries but has a different
  presentation of Closing Price Publication. No production appendix
  from inside 2016–2019 has been recovered. The eight affected dates use
  `Unsourced` because a scalar at 12:30 would inherit the noon auction,
  explicitly excluded by N01/16 and N18/19. Closing condition for #421: a
  dated 2016–2019 production appendix or equivalent venue data establishing
  the shortened phase sequence, including Closing Price Publication and
  Crossing.

- **Interpretive step, randomized uncrosses.** The opening and closing uncrosses are randomized, as was the daily intraday auction while it ran. The deterministic profile holds the auction classification through the latest possible edge (08:00:30, 12:02:30, 16:35:30), so the calendar never reports continuous trading while an auction can still run. This is the crate's conservative-envelope convention, not an operator statement about any individual security.
- **Holiday coverage, five 2025 dates — closed as data 2026-10-11 UTC.** The public mirror described above closes this former gap; the following paragraph records the earlier searches. 2025-04-18, 2025-04-21, 2025-05-05, 2025-05-26 and 2025-08-25 are inside the audited window with `Unsourced` rows: the operator's rolling business-days table had moved past them before any surviving capture, and no archived or live artifact states them (checked 2026-09-28). The dates are Good Friday, Easter Monday and the three bank-holiday Mondays, so the crate claims nothing about them rather than an unaudited closure. Closing condition: a capture of the business-days API dated inside the 2025-01-02..2025-12-17 gap. Re-checked 2026-10-09 (UTC): the CDX query for the API URL across 2025-03..2025-12 returns exactly one capture, the 2025-12-18 one this file already reads, so no earlier 2025 capture exists to close the gap from the API side. The 2026-10-09 (UTC) Common Crawl sweep closed the second archive: the API has zero captures in the 2025 collections (store `holidays/raw/cc-sweeps-2026-10-09.txt`). A third channel closed negative on 2026-10-10 (UTC): the old `lseg.com` Business days page that tiled 2013-2020 answers **301** from 2021 onward, and its redirect target (`londonstockexchange.com/securities-trading/trading-access/business-days`) has exactly two 200 captures inside 2024-2025 — 2024-05-19 and 2025-08-07 — and both are client-side application shells whose bytes state no holiday and no date; the table loads from a runtime API the archive never captured, so no archived byte of the page lists any 2025 holiday (store `holidays/raw/lse-business-days-2024-2025-negatives/`).
- **Holiday coverage gap 2015-01-02..2019-12-31 and 2020-01-01..2020-05-25 — CLOSED as data (2026-10-02 UTC; [#218](https://github.com/SharurTrading/exchange-hours-rs/issues/218)).** The gap existed because the `.htm` Business days page died in February 2014 and the 2020 SPA page's first Wayback capture is 2020-07-31. The 2026-09-29 search covered both `.htm` URL forms, the `/trade/` prefix, `docs.londonstockexchange.com`, the business-days API URL and a domain-wide `lseg.com` sweep (5 000 collapsed url keys — a CDX truncation, as it turned out: the sweep's cap hid the exchange's own page on the group site). The close came through the operator's own pointer: the December 2015 service announcement `live001-03122015` (capture `20170916002832` — a class the earlier holiday/business-day URL-name greps could not see) cites `www.lseg.com/businessdays` for "Full details of London Stock Exchange trading and EUI settlement days"; that URL 301s (capture `20160423171007`) to `lseg.com/areas-expertise/our-markets/london-stock-exchange/equities-markets/trading-services/business-days`, whose the URL's 155 CDX rows (2013-10-04..2020-07-23) comprise 89 HTTP-200 captures — running continuously from 2013-10-04 to 2020-06-14 — plus 37 redirects and 29 revisits. Seventeen `id_` replays (sha256s in the store's `evidence-thread/SHA256SUMS-lseg-2026-10-02.txt`) tile both former gaps: the 2015-01-03 capture prints all 2015 rows, the 2015-12-21 capture all 2016 rows, the 2016-11-22 capture all 2017 rows, the 2017-12-02 capture all 2018 rows and 2019-01-01, the 2018-10-01 and 2019-03-26 captures the rest of 2019, the 2019-06-14 capture the moved 2020-05-08 VE Day holiday, and the 2019-12-19 capture the whole 2020 year — while the 2020-03-17 capture is dated inside 2020-01-01..2020-05-25 and prints 2020-04-10..2020-12-31, meeting the issue's second closing condition by the letter. The rows and their citations are above; the coverage verdict over 2015-2020 is now audited normal/closed exactly as printed. The five 2025 rolling-table dates were the remaining unaudited dates until the public mirror recovered them on 2026-10-11 UTC.
- **Holiday coverage gap, 2020-01-01..2020-08-30 (tracked as [#218](https://github.com/SharurTrading/exchange-hours-rs/issues/218)).** The first capture of the `/trade/trading-access/business-days` page is 2020-07-31 and its table starts at 2020-08-31, so New Year 2020, the Easter dates, the VE-Day-moved Early May holiday and Spring 2020 are stated by no surviving artifact (CDX checked 2026-09-29 UTC, including `?lang=` and `?mod=` variants). **Retried 2026-09-29 UTC with the CDX service back up:** the URL's full capture list (26 entries, 2020-07-31 through 2026-03-15) still opens at 2020-07-31, the `?lang=en` and `?mod=article_inline` variants are captured only from 2020-09-19 and 2020-12-21, and a Memento TimeTravel timemap query over both Business-days URLs returned no additional archive. Those channels did not establish coverage. The 2026-10-02 operator-group captures described above closed the historical gap (#218).

## Module narrative (moved from src/calendar/schedules/equities/europe/lse.rs on 2026-10-02 UTC)

MIT501 confirms that CPX was introduced in April
2012 with a default five-minute duration; the operator's service description
gives its scheduled 16:35:01-16:40:00 grid. MIT201's operator-maintained
document history records the production functional release on 2012-04-30.
https://docs.londonstockexchange.com/sites/default/files/documents/n1512_attach1.pdf
https://docs.londonstockexchange.com/sites/default/files/documents/mit501.pdf
https://docs.londonstockexchange.com/sites/default/files/documents/servicetechnicaldescriptionintroductionofnewtradingcurrencies.pdf
https://docs.londonstockexchange.com/sites/default/files/documents/mit201-guide-to-the-trading-system-15-6-20240429.pdf

## Holiday module narrative moved 2026-10-11 UTC

London Stock Exchange (SETS) holiday rows, 2010-2029 in one audited
window.

Keyed by the crate's own venue-local trade date in `Europe/London`. LSE runs
no overnight session, so an event date and its trade date are one civil day
and the conversion is the identity.

The whole block is **T1**: the operator's own holiday table. It has run on
four generations of the operator's own channels — "The Public and Bank
Holidays in England & Wales" on the `.htm` Business days page of 2010-2014;
the same page on the operator group's own site
(`lseg.com/areas-expertise/our-markets/london-stock-exchange/.../business-days`,
to which `lseg.com/businessdays` redirects and which the operator's own
service announcements cite, captured continuously 2013-10..2020-07 — the
operator's December 2015 announcement `live001-03122015` names it as the
place where "Full details of London Stock Exchange trading and EUI
settlement days can be found"); then the server-rendered "Bank holidays and
their impact on our trading services" table of the 2020 SPA page; then the
same table delivered by the content API behind `londonstockexchange.com`.
The table is **rolling** — it lists business days from the present forward
to the next New Year — so every audited year is pinned by captures taken
inside it or just before it; the thirty-six archived states are listed in
the evidence file's `### Documents` table. The 2015-2019 and January-August
2020 spans that the `.htm` captures miss are printed by the `lseg.com`
channel's captures (found 2026-10-02 UTC; the closing capture of the
2020-05-25 window is `20200317072237`), so coverage is one continuous
window.

The December half-day dates come from each year's operator calendar. The 2010–2025
rows carry the existing 12:30 scalar. The 2026–2028 half days carry the production
workbook's full session arrangement as recorded above.

Five 2025 dates — 2025-04-18, 2025-04-21, 2025-05-05, 2025-05-26 and
2025-08-25 — are inside the second window but **not audited**: the rolling
table had already moved past them when the first 2025-era capture was taken
(2025-12-18 starts at 2025-12-24) and the Wayback index holds no capture of
the gap, so the rows ship as `Unsourced` and claim no closure.

The final paragraph above records the former gap; the public mirror closes it.
