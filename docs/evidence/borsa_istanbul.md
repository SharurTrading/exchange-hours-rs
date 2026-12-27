<!-- SPDX-License-Identifier: MIT-0 -->

# `borsa_istanbul` — evidence

- **Kind:** `Exchange`
- **Owner module:** [`bist.rs`](../../src/calendar/schedules/equities/europe/bist.rs)
- **Source sets:** [`EU-BIST`](../schedules/sources.md#eu-bist)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-09-12 UTC)

Equity Market; all modeled post-2010 changes have dated official evidence.

## Revision rows

- 2012-03-02 — T1 — Borsa Istanbul closing_session — closing auction added: the afternoon continuous session ends at 17:17 and a 17:17–17:30 closing envelope follows.
- 2012-07-16 — T1 — Borsa Istanbul Genelge gn2012394 — afternoon session extended: continuous to 17:30 with a 17:30–17:40 closing envelope.
- 2013-04-05 — T1 — Borsa Istanbul Genelge gn2013421 — morning opening session moves to 09:15–09:45.
- 2013-06-10 — T1 — Borsa Istanbul Genelge gn2013430 — morning opening session shortens to 09:15–09:35.
- 2015-11-30 — T1 — Borsa Istanbul announcement 13472 — midday single-price call introduced at 12:30–13:30 and the afternoon continuous session starts at 13:30.
- 2016-03-28 — T1 — Borsa Istanbul announcement 13446 — midday call moves to 13:00–14:00, morning continuous trading runs to 13:00 and the afternoon session to 17:30.
- 2016-11-14 — T1 — Borsa Istanbul announcement 13376 — extended day: order collection 09:40–09:55, opening print to 10:00, continuous 10:00–13:00 and 14:00–18:00, closing envelope 18:00–18:10.
- 2019-10-04 — T1 — Borsa Istanbul duyuru 2019/56 — the midday single-price section is removed, leaving one continuous 10:00–18:00 session.

## Normal week

**The pre-2012 grid is the operator's own İşlem Saatleri page.** IMKB's
`Markets/StockMarket/TransactionHours.aspx` page as served 2010-03-25
(`IMKB-TH-2010-03-25`) prints, for Hisse Senetleri Piyasası (Ulusal Pazar,
Kurumsal Ürünler Pazarı, İkinci Ulusal Pazar, Yeni Ekonomi Pazarı ve Fon
Pazarı): 1. Seans 09:30-12:30 — Açılış Seansı 09:30-09:50, (i) Emir Toplama
09:30-09:45, (ii) Açılış Fiyatının Belirlenmesi ve Açılış İşlemleri 09:45-09:50,
Sürekli Müzayede Seansı 09:50-12:30 — and 2. Seans 14:00-17:30 — Açılış Seansı
14:00-14:20, (i) Emir Toplama, (ii) Açılış Fiyatının Belirlenmesi ve Açılış
İşlemleri, Sürekli Müzayede Seansı 14:20-17:30. That is exactly the baseline
profile the module encodes: opening calls 09:30-09:50 and 14:00-14:20,
continuous 09:50-12:30 and 14:20-17:30. The 2011-07-27 capture
(`IMKB-TH-2011-07-27`) prints the same session bounds with the auction methods
spelled out (Piyasa Yapıcılı SM, Tek Fiyat Yöntemi), so the grid is attested at
both ends of the carried era, and the 2012-03-02 revision row keys the era's
one dated change (the closing auction). Since the 2026-10-05 no-changes
verification — whose sweep found the operator's own timeline dating the era's
last hours changes to October and November 2009, both pre-floor (see the Gaps
section) — the ledger horizon is the 2010-01-01 floor.

**What the page states and what the module leaves whole.** The page's own
sub-phases split each call: Emir Toplama (order collection) then Açılış
Fiyatının Belirlenmesi ve Açılış İşlemleri (price determination and opening
trades), so the call prints its auction at its end. The baseline profile keeps
each whole call 09:30-09:50 / 14:00-14:20 in `extended` — the pre-existing
classification that carries no order-entry window for the eras whose sources do
not separate the collection leg (the interpretive step below) — and the
sourcing move changes the grid's attestation, not its phase split.

## Holidays

**Coverage:** 2012-03-02..2027-12-31 (inclusive trade dates; the window opens at the operator's own first sourced normal-week day). Tier: T1 throughout.

The Equity Market calendar contains 156 weekday closures and 34 half days.
The corporate `Resmi Tatil Günleri` year tabs (`BIST-RESMI-TATIL-GUNLERI`)
supply the 2012–2024 dates and identify the 2025–2026 half days. The annual
Equity Market annexes (`BIST-PP-TATIL-2025`, `BIST-PP-TATIL-2026` and
`BIST-PP-TATIL-2027`) give the 2025–2027 closures and half-day designations.
Saturday and Sunday holidays already fall outside the normal trading week.
The settlement columns describe clearing obligations only.

### Half-day schedules

On 2026-12-27 UTC, the review of #391 identified a scope difference.
The corporate holiday calendar prints `Saat 13:00'e kadar` for weekday half
days. The Equity Market's own session schedules below show trading at the
closing price ending at 12:40. Their market-specific timing supersedes the
general holiday bound. Applying a 13:00 cutoff to ordinary hours had removed
the closing session in 2012–2015 and extended continuous trading through
the closing auction and beyond the final trade from 2016 onward.

All times are Istanbul local time. The rows follow the continuous-trading
method. Order collection is order entry only. The nominal price determination
and matching periods and trading at the closing price are extended sessions.
Only continuous trading is regular. The blocks exclude transfers and margin
broadcasts. An instrument's randomized uncross can vary within the nominal
auction schedule.

- **2012.** The 2012-07-16 revision in `BIST-394`, PDF page 4, Ek-1/b,
  gives 09:30–09:45 collection, 09:45–09:50 opening transactions and
  09:50–12:30 continuous trading for the October 24 half day.
- **2013–2015.** Every affected date falls after the 2013-06-10 revision
  in `BIST-430` and before BISTECH launched. The half-day table on PDF
  page 4 gives 09:15–09:30 collection, 09:30–09:35 opening transactions
  and 09:35–12:30 continuous trading. Both circulars give 12:30–12:33
  order transfer, 12:33–12:36 collection, closing price determination
  from 12:36 and trading at that price from 12:38 to 12:40.
  `BIST-OPERATIONS` p. 34 separately excludes order entry during transfer.
- **2016.** `BIST-13472` confirms the 2015-11-30 BISTECH launch.
  `BISTECH-2015`, Ek-5 p. 6, `P_STANDRT_YG (ORDINARY HALF DAY)`,
  keeps the preceding morning phases and replaces the closing sequence.
  At 12:30 the exchange broadcasts margins, at 12:31 it collects orders,
  at 12:35 it uncrosses, at 12:37 it broadcasts again and at 12:38 it
  resumes trading at the closing price until 12:40. Both 2016 half days
  precede the November change. The March change to the ordinary midday
  session does not appear in the half-day sequence.
- **2017–2027.** Effective 2016-11-14, `BIST-13376` changes the opening
  on both full and half days and states, “For half working days, there
  will not be any changes at the end of the day.” The opening call runs
  09:40–09:55, the opening print occupies the nominal 09:55–10:00
  interval, and continuous trading runs 10:00–12:30. The BISTECH closing
  sequence continues. `BIST-GRID-2019` p. 3 and the 2026-12-18 procedure
  (`BIST-PP-56` pp. 155 and 164, `BIST-PP-ENG-21` pp. 161 and 173)
  reproduce that grid in the continuous trading and `P_STANDRT_YG` tables.

### 2012

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2012-04-23 | closed | `23 Nisan 2012, Pazartesi` — Ulusal Egemenlik ve Çocuk Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2012-04-23, a Monday |
| 2012-05-01 | closed | `1 Mayıs 2012, Salı` — Emek ve Dayanışma Günü — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2012-05-01, a Tuesday |
| 2012-08-20 | closed | `20 Ağustos 2012, Pazartesi` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2012-08-20, a Monday |
| 2012-08-21 | closed | `21 Ağustos 2012, Salı` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2012-08-21, a Tuesday |
| 2012-08-30 | closed | `30 Ağustos 2012, Perşembe` — Zafer Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2012-08-30, a Thursday |
| 2012-10-24 | replacement blocks | 09:30, 09:45, 09:50, 12:30, 12:33, 12:36, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-394`. |
| 2012-10-25 | closed | `25 Ekim 2012, Perşembe` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2012-10-25, a Thursday |
| 2012-10-26 | closed | `26 Ekim 2012, Cuma` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2012-10-26, a Friday |
| 2012-10-29 | closed | `29 Ekim 2012, Pazartesi` — Cumhuriyet Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2012-10-29, a Monday |

### 2013

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2013-01-01 | closed | `1 Ocak 2013, Salı` — Yeni Yıl Tatili — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2013-01-01, a Tuesday |
| 2013-04-23 | closed | `23 Nisan 2013, Salı` — Ulusal Egemenlik ve Çocuk Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2013-04-23, a Tuesday |
| 2013-05-01 | closed | `1 Mayıs 2013, Çarşamba` — Emek ve Dayanışma Günü — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2013-05-01, a Wednesday |
| 2013-08-07 | replacement blocks | 09:15, 09:30, 09:35, 12:30, 12:33, 12:36, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-430`. |
| 2013-08-08 | closed | `8 Ağustos 2013, Perşembe` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2013-08-08, a Thursday |
| 2013-08-09 | closed | `9 Ağustos 2013, Cuma` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2013-08-09, a Friday |
| 2013-08-30 | closed | `30 Ağustos 2013, Cuma` — Zafer Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2013-08-30, a Friday |
| 2013-10-14 | replacement blocks | 09:15, 09:30, 09:35, 12:30, 12:33, 12:36, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-430`. |
| 2013-10-15 | closed | `15 Ekim 2013, Salı` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2013-10-15, a Tuesday |
| 2013-10-16 | closed | `16 Ekim 2013, Çarşamba` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2013-10-16, a Wednesday |
| 2013-10-17 | closed | `17 Ekim 2013, Perşembe` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2013-10-17, a Thursday |
| 2013-10-18 | closed | `18 Ekim 2013, Cuma` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2013-10-18, a Friday |
| 2013-10-28 | replacement blocks | 09:15, 09:30, 09:35, 12:30, 12:33, 12:36, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-430`. |
| 2013-10-29 | closed | `29 Ekim 2013, Salı` — Cumhuriyet Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2013-10-29, a Tuesday |

### 2014

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2014-01-01 | closed | `1 Ocak 2014, Çarşamba` — Yeni Yıl Tatili — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2014-01-01, a Wednesday |
| 2014-04-23 | closed | `23 Nisan 2014, Çarşamba` — Ulusal Egemenlik ve Çocuk Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2014-04-23, a Wednesday |
| 2014-05-01 | closed | `1 Mayıs 2014, Perşembe` — Emek ve Dayanışma Günü — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2014-05-01, a Thursday |
| 2014-05-19 | closed | `19 Mayıs 2014, Pazartesi` — Atatürk'ü Anma, Gençlik ve Spor Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2014-05-19, a Monday |
| 2014-07-28 | closed | `28 Temmuz 2014, Pazartesi` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2014-07-28, a Monday |
| 2014-07-29 | closed | `29 Temmuz 2014, Salı` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2014-07-29, a Tuesday |
| 2014-07-30 | closed | `30 Temmuz 2014, Çarşamba` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2014-07-30, a Wednesday |
| 2014-10-03 | replacement blocks | 09:15, 09:30, 09:35, 12:30, 12:33, 12:36, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-430`. |
| 2014-10-06 | closed | `6 Ekim 2014, Pazartesi` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2014-10-06, a Monday |
| 2014-10-07 | closed | `7 Ekim 2014, Salı` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2014-10-07, a Tuesday |
| 2014-10-28 | replacement blocks | 09:15, 09:30, 09:35, 12:30, 12:33, 12:36, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-430`. |
| 2014-10-29 | closed | `29 Ekim 2014, Çarşamba` — Cumhuriyet Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2014-10-29, a Wednesday |

### 2015

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2015-01-01 | closed | `1 Ocak 2015, Perşembe` — Yeni Yıl Tatili — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2015-01-01, a Thursday |
| 2015-04-23 | closed | `23 Nisan 2015, Perşembe` — Ulusal Egemenlik ve Çocuk Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2015-04-23, a Thursday |
| 2015-05-01 | closed | `1 Mayıs 2015, Cuma` — Emek ve Dayanışma Günü — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2015-05-01, a Friday |
| 2015-05-19 | closed | `19 Mayıs 2015, Salı` — Atatürk'ü Anma, Gençlik ve Spor Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2015-05-19, a Tuesday |
| 2015-07-16 | replacement blocks | 09:15, 09:30, 09:35, 12:30, 12:33, 12:36, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-430`. |
| 2015-07-17 | closed | `17 Temmuz 2015, Cuma` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2015-07-17, a Friday |
| 2015-09-23 | replacement blocks | 09:15, 09:30, 09:35, 12:30, 12:33, 12:36, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-430`. |
| 2015-09-24 | closed | `24 Eylül 2015, Perşembe` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2015-09-24, a Thursday |
| 2015-09-25 | closed | `25 Eylül 2015, Cuma` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2015-09-25, a Friday |
| 2015-10-28 | replacement blocks | 09:15, 09:30, 09:35, 12:30, 12:33, 12:36, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-430`. |
| 2015-10-29 | closed | `29 Ekim 2015, Perşembe` — Cumhuriyet Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2015-10-29, a Thursday |

### 2016

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2016-01-01 | closed | `1 Ocak 2016, Cuma` — Yeni Yıl Tatili — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2016-01-01, a Friday |
| 2016-05-19 | closed | `19 Mayıs 2016, Perşembe` — Atatürk'ü Anma, Gençlik ve Spor Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2016-05-19, a Thursday |
| 2016-07-04 | replacement blocks | 09:15, 09:30, 09:35, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BISTECH-2015`. |
| 2016-07-05 | closed | `5 Temmuz 2016, Salı` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2016-07-05, a Tuesday |
| 2016-07-06 | closed | `6 Temmuz 2016, Çarşamba` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2016-07-06, a Wednesday |
| 2016-07-07 | closed | `7 Temmuz 2016, Perşembe` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2016-07-07, a Thursday |
| 2016-08-30 | closed | `30 Ağustos 2016, Salı` — Zafer Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2016-08-30, a Tuesday |
| 2016-09-12 | closed | `12 Eylül 2016, Pazartesi` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2016-09-12, a Monday |
| 2016-09-13 | closed | `13 Eylül 2016, Salı` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2016-09-13, a Tuesday |
| 2016-09-14 | closed | `14 Eylül 2016, Çarşamba` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2016-09-14, a Wednesday |
| 2016-09-15 | closed | `15 Eylül 2016, Perşembe` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2016-09-15, a Thursday |
| 2016-10-28 | replacement blocks | 09:15, 09:30, 09:35, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BISTECH-2015`. |

### 2017

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2017-05-01 | closed | `1 Mayıs 2017, Pazartesi` — Emek ve Dayanışma Günü — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2017-05-01, a Monday |
| 2017-05-19 | closed | `19 Mayıs 2017, Cuma` — Atatürk'ü Anma, Gençlik ve Spor Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2017-05-19, a Friday |
| 2017-06-26 | closed | `26 Haziran 2017, Pazartesi` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2017-06-26, a Monday |
| 2017-06-27 | closed | `27 Haziran 2017, Salı` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2017-06-27, a Tuesday |
| 2017-08-30 | closed | `30 Ağustos 2017, Çarşamba` — Zafer Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2017-08-30, a Wednesday |
| 2017-08-31 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-13376` and `BISTECH-2015`. |
| 2017-09-01 | closed | `1 Eylül 2017, Cuma` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2017-09-01, a Friday |
| 2017-09-04 | closed | `4 Eylül 2017, Pazartesi` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2017-09-04, a Monday |

### 2018

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2018-01-01 | closed | `1 Ocak 2018, Pazartesi` — Yeni Yıl Tatili — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2018-01-01, a Monday |
| 2018-04-23 | closed | `23 Nisan 2018, Pazartesi` — Ulusal Egemenlik ve Çocuk Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2018-04-23, a Monday |
| 2018-05-01 | closed | `1 Mayıs 2018, Salı` — Emek ve Dayanışma Günü — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2018-05-01, a Tuesday |
| 2018-06-14 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-13376` and `BISTECH-2015`. |
| 2018-06-15 | closed | `15 Haziran 2018, Cuma` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2018-06-15, a Friday |
| 2018-08-20 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-13376` and `BISTECH-2015`. |
| 2018-08-21 | closed | `21 Ağustos 2018, Salı` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2018-08-21, a Tuesday |
| 2018-08-22 | closed | `22 Ağustos 2018, Çarşamba` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2018-08-22, a Wednesday |
| 2018-08-23 | closed | `23 Ağustos 2018, Perşembe` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2018-08-23, a Thursday |
| 2018-08-24 | closed | `24 Ağustos 2018, Cuma` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2018-08-24, a Friday |
| 2018-08-30 | closed | `30 Ağustos 2018, Perşembe` — Zafer Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2018-08-30, a Thursday |
| 2018-10-29 | closed | `29 Ekim 2018, Pazartesi` — Cumhuriyet Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2018-10-29, a Monday |

### 2019

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2019-01-01 | closed | `1 Ocak 2019, Salı` — Yeni Yıl Tatili — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2019-01-01, a Tuesday |
| 2019-04-23 | closed | `23 Nisan 2019, Salı` — Ulusal Egemenlik ve Çocuk Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2019-04-23, a Tuesday |
| 2019-05-01 | closed | `1 Mayıs 2019, Çarşamba` — Emek ve Dayanışma Günü — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2019-05-01, a Wednesday |
| 2019-06-03 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-13376` and `BISTECH-2015`. |
| 2019-06-04 | closed | `4 Haziran 2019, Salı` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2019-06-04, a Tuesday |
| 2019-06-05 | closed | `5 Haziran 2019, Çarşamba` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2019-06-05, a Wednesday |
| 2019-06-06 | closed | `6 Haziran 2019, Perşembe` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2019-06-06, a Thursday |
| 2019-07-15 | closed | `15 Temmuz 2019, Pazartesi` — Demokrasi ve Milli Birlik Günü — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2019-07-15, a Monday |
| 2019-08-12 | closed | `12 Ağustos 2019, Pazartesi` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2019-08-12, a Monday |
| 2019-08-13 | closed | `13 Ağustos 2019, Salı` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2019-08-13, a Tuesday |
| 2019-08-14 | closed | `14 Ağustos 2019, Çarşamba` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2019-08-14, a Wednesday |
| 2019-08-30 | closed | `30 Ağustos 2019, Cuma` — Zafer Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2019-08-30, a Friday |
| 2019-10-28 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-13376` and `BISTECH-2015`. |
| 2019-10-29 | closed | `29 Ekim 2019, Salı` — Cumhuriyet Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2019-10-29, a Tuesday |

### 2020

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2020-01-01 | closed | `1 Ocak 2020, Çarşamba` — Yeni Yıl Tatili — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2020-01-01, a Wednesday |
| 2020-04-23 | closed | `23 Nisan 2020, Perşembe` — Ulusal Egemenlik ve Çocuk Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2020-04-23, a Thursday |
| 2020-05-01 | closed | `1 Mayıs 2020, Cuma` — Emek ve Dayanışma Günü — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2020-05-01, a Friday |
| 2020-05-19 | closed | `19 Mayıs 2020, Salı` — Atatürk'ü Anma, Gençlik ve Spor Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2020-05-19, a Tuesday |
| 2020-05-25 | closed | `25 Mayıs 2020, Pazartesi` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2020-05-25, a Monday |
| 2020-05-26 | closed | `26 Mayıs 2020, Salı` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2020-05-26, a Tuesday |
| 2020-07-15 | closed | `15 Temmuz 2020, Çarşamba` — Demokrasi ve Milli Birlik Günü — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2020-07-15, a Wednesday |
| 2020-07-30 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |
| 2020-07-31 | closed | `31 Temmuz 2020, Cuma` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2020-07-31, a Friday |
| 2020-08-03 | closed | `3 Ağustos 2020, Pazartesi` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2020-08-03, a Monday |
| 2020-10-28 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |
| 2020-10-29 | closed | `29 Ekim 2020, Perşembe` — Cumhuriyet Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2020-10-29, a Thursday |

### 2021

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2021-01-01 | closed | `1 Ocak 2021, Cuma` — Yeni Yıl Tatili — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2021-01-01, a Friday |
| 2021-04-23 | closed | `23 Nisan 2021, Cuma` — Ulusal Egemenlik ve Çocuk Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2021-04-23, a Friday |
| 2021-05-12 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |
| 2021-05-13 | closed | `13 Mayıs 2021, Perşembe` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2021-05-13, a Thursday |
| 2021-05-14 | closed | `14 Mayıs 2021, Cuma` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2021-05-14, a Friday |
| 2021-05-19 | closed | `19 Mayıs 2021, Çarşamba` — Atatürk'ü Anma, Gençlik ve Spor Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2021-05-19, a Wednesday |
| 2021-07-15 | closed | `15 Temmuz 2021, Perşembe` — Demokrasi ve Milli Birlik Günü — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2021-07-15, a Thursday |
| 2021-07-19 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |
| 2021-07-20 | closed | `20 Temmuz 2021, Salı` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2021-07-20, a Tuesday |
| 2021-07-21 | closed | `21 Temmuz 2021, Çarşamba` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2021-07-21, a Wednesday |
| 2021-07-22 | closed | `22 Temmuz 2021, Perşembe` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2021-07-22, a Thursday |
| 2021-07-23 | closed | `23 Temmuz 2021, Cuma` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2021-07-23, a Friday |
| 2021-08-30 | closed | `30 Ağustos 2021, Pazartesi` — Zafer Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2021-08-30, a Monday |
| 2021-10-28 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |
| 2021-10-29 | closed | `29 Ekim 2021, Cuma` — Cumhuriyet Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2021-10-29, a Friday |

### 2022

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2022-05-02 | closed | `2 Mayıs 2022, Pazartesi` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2022-05-02, a Monday |
| 2022-05-03 | closed | `3 Mayıs 2022, Salı` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2022-05-03, a Tuesday |
| 2022-05-04 | closed | `4 Mayıs 2022, Çarşamba` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2022-05-04, a Wednesday |
| 2022-05-19 | closed | `19 Mayıs 2022, Perşembe` — Atatürk'ü Anma, Gençlik ve Spor Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2022-05-19, a Thursday |
| 2022-07-08 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |
| 2022-07-11 | closed | `11 Temmuz 2022, Pazartesi` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2022-07-11, a Monday |
| 2022-07-12 | closed | `12 Temmuz 2022, Salı` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2022-07-12, a Tuesday |
| 2022-07-15 | closed | `15 Temmuz 2022, Cuma` — Demokrasi ve Milli Birlik Günü — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2022-07-15, a Friday |
| 2022-08-30 | closed | `30 Ağustos 2022, Salı` — Zafer Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2022-08-30, a Tuesday |
| 2022-10-28 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |

### 2023

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2023-04-20 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |
| 2023-04-21 | closed | `21 Nisan 2023, Cuma` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2023-04-21, a Friday |
| 2023-05-01 | closed | `1 Mayıs 2023, Pazartesi` — Emek ve Dayanışma Günü — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2023-05-01, a Monday |
| 2023-05-19 | closed | `19 Mayıs 2023, Cuma` — Atatürk'ü Anma, Gençlik ve Spor Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2023-05-19, a Friday |
| 2023-06-27 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |
| 2023-06-28 | closed | `28 Haziran 2023, Çarşamba` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2023-06-28, a Wednesday |
| 2023-06-29 | closed | `29 Haziran 2023, Perşembe` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2023-06-29, a Thursday |
| 2023-06-30 | closed | `30 Haziran 2023, Cuma` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2023-06-30, a Friday |
| 2023-08-30 | closed | `30 Ağustos 2023, Çarşamba` — Zafer Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2023-08-30, a Wednesday |

### 2024

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2024-01-01 | closed | `1 Ocak 2024, Pazartesi` — Yeni Yıl Tatili — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2024-01-01, a Monday |
| 2024-04-09 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |
| 2024-04-10 | closed | `10 Nisan 2024, Çarşamba` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2024-04-10, a Wednesday |
| 2024-04-11 | closed | `11 Nisan 2024, Perşembe` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2024-04-11, a Thursday |
| 2024-04-12 | closed | `12 Nisan 2024, Cuma` — Ramazan Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2024-04-12, a Friday |
| 2024-04-23 | closed | `23 Nisan 2024, Salı` — Ulusal Egemenlik ve Çocuk Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2024-04-23, a Tuesday |
| 2024-05-01 | closed | `1 Mayıs 2024, Çarşamba` — Emek ve Dayanışma Günü — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2024-05-01, a Wednesday |
| 2024-06-17 | closed | `17 Haziran 2024, Pazartesi` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2024-06-17, a Monday |
| 2024-06-18 | closed | `18 Haziran 2024, Salı` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2024-06-18, a Tuesday |
| 2024-06-19 | closed | `19 Haziran 2024, Çarşamba` — Kurban Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2024-06-19, a Wednesday |
| 2024-07-15 | closed | `15 Temmuz 2024, Pazartesi` — Demokrasi ve Milli Birlik Günü — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2024-07-15, a Monday |
| 2024-08-30 | closed | `30 Ağustos 2024, Cuma` — Zafer Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2024-08-30, a Friday |
| 2024-10-28 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |
| 2024-10-29 | closed | `29 Ekim 2024, Salı` — Cumhuriyet Bayramı — `Kapalı` | `BIST-RESMI-TATIL-GUNLERI` | T1 | Borsa İstanbul event date 2024-10-29, a Tuesday |

### 2025

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2025-01-01 | closed | `1 Ocak 2025 Çarşamba seans yapılmayacaktır` (Yılbaşı) | `BIST-PP-TATIL-2025` | T1 | Borsa İstanbul event date 2025-01-01, a Wednesday; the annex prints no session for it |
| 2025-03-31 | closed | `31 Mart 2025 Pazartesi ve 1 Nisan 2025 Salı seans yapılmayacaktır` (Ramazan Bayramı) | `BIST-PP-TATIL-2025` | T1 | Borsa İstanbul event date 2025-03-31, a Monday; the annex also prints 29-30 March, a Saturday-Sunday weekend, as no-session legs |
| 2025-04-01 | closed | `31 Mart 2025 Pazartesi ve 1 Nisan 2025 Salı seans yapılmayacaktır` (Ramazan Bayramı) | `BIST-PP-TATIL-2025` | T1 | Borsa İstanbul event date 2025-04-01, a Tuesday |
| 2025-04-23 | closed | `23 Nisan 2025 Çarşamba seans yapılmayacaktır` (Ulusal Egemenlik ve Çocuk Bayramı) | `BIST-PP-TATIL-2025` | T1 | Borsa İstanbul event date 2025-04-23, a Wednesday |
| 2025-05-01 | closed | `1 Mayıs 2025 Perşembe seans yapılmayacaktır` (Emek ve Dayanışma Günü) | `BIST-PP-TATIL-2025` | T1 | Borsa İstanbul event date 2025-05-01, a Thursday |
| 2025-05-19 | closed | `19 Mayıs 2025 Pazartesi seans yapılmayacaktır` (Atatürk'ü Anma, Gençlik ve Spor Bayramı) | `BIST-PP-TATIL-2025` | T1 | Borsa İstanbul event date 2025-05-19, a Monday |
| 2025-06-05 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |
| 2025-06-06 | closed | `6 Haziran 2025 Cuma … 9 Haziran 2025 Pazartesi seans yapılmayacaktır` (Kurban Bayramı) | `BIST-PP-TATIL-2025` | T1 | Borsa İstanbul event date 2025-06-06, a Friday; the printed 7-8 June legs are a weekend |
| 2025-06-09 | closed | `6 Haziran 2025 Cuma … 9 Haziran 2025 Pazartesi seans yapılmayacaktır` (Kurban Bayramı) | `BIST-PP-TATIL-2025` | T1 | Borsa İstanbul event date 2025-06-09, a Monday |
| 2025-07-15 | closed | `15 Temmuz 2025 Salı seans yapılmayacaktır` (Demokrasi ve Milli Birlik Günü) | `BIST-PP-TATIL-2025` | T1 | Borsa İstanbul event date 2025-07-15, a Tuesday |
| 2025-10-28 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |
| 2025-10-29 | closed | `29 Ekim 2025 Çarşamba seans yapılmayacaktır` (Cumhuriyet Bayramı) | `BIST-PP-TATIL-2025` | T1 | Borsa İstanbul event date 2025-10-29, a Wednesday |

### 2026

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2026-01-01 | closed | `1 Ocak 2026 Perşembe seans yapılmayacaktır` (Yılbaşı) | `BIST-PP-TATIL-2026` | T1 | Borsa İstanbul event date 2026-01-01, a Thursday |
| 2026-03-19 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |
| 2026-03-20 | closed | `20 Mart 2026 Cuma … seans yapılmayacaktır` (Ramazan Bayramı) | `BIST-PP-TATIL-2026` | T1 | Borsa İstanbul event date 2026-03-20, a Friday; the printed 21-22 March legs are a weekend |
| 2026-04-23 | closed | `23 Nisan 2026 Perşembe seans yapılmayacaktır` (Ulusal Egemenlik ve Çocuk Bayramı) | `BIST-PP-TATIL-2026` | T1 | Borsa İstanbul event date 2026-04-23, a Thursday |
| 2026-05-01 | closed | `1 Mayıs 2026 Cuma seans yapılmayacaktır` (Emek ve Dayanışma Günü) | `BIST-PP-TATIL-2026` | T1 | Borsa İstanbul event date 2026-05-01, a Friday |
| 2026-05-19 | closed | `19 Mayıs 2026 Salı seans yapılmayacaktır` (Atatürk'ü Anma, Gençlik ve Spor Bayramı) | `BIST-PP-TATIL-2026` | T1 | Borsa İstanbul event date 2026-05-19, a Tuesday |
| 2026-05-26 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |
| 2026-05-27 | closed | `27 Mayıs 2026 Çarşamba … seans yapılmayacaktır` (Kurban Bayramı) | `BIST-PP-TATIL-2026` | T1 | Borsa İstanbul event date 2026-05-27, a Wednesday |
| 2026-05-28 | closed | `28 Mayıs 2026 Perşembe … seans yapılmayacaktır` (Kurban Bayramı) | `BIST-PP-TATIL-2026` | T1 | Borsa İstanbul event date 2026-05-28, a Thursday |
| 2026-05-29 | closed | `29 Mayıs 2026 Cuma ve 30 Mayıs 2026 Cumartesi seans yapılmayacaktır` (Kurban Bayramı) | `BIST-PP-TATIL-2026` | T1 | Borsa İstanbul event date 2026-05-29, a Friday; the printed 30 May leg is a Saturday |
| 2026-07-15 | closed | `15 Temmuz 2026 Çarşamba seans yapılmayacaktır` (Demokrasi ve Milli Birlik Günü) | `BIST-PP-TATIL-2026` | T1 | Borsa İstanbul event date 2026-07-15, a Wednesday |
| 2026-10-28 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-RESMI-TATIL-GUNLERI` | T1 | Same-date half day, phase boundaries from `BIST-GRID-2019`. |
| 2026-10-29 | closed | `29 Ekim 2026 Perşembe seans yapılmayacaktır` (Cumhuriyet Bayramı) | `BIST-PP-TATIL-2026` | T1 | Borsa İstanbul event date 2026-10-29, a Thursday |

**Gaps, 2025-2026:** none inside the window. Every Equity Market trade date the operator's two 2025-2026 artifacts modify ships a row, and every other date inside the window is audited normal.

**Gaps, 2012-2024:** none inside the window. The corporate page's year tabs print each year's complete table, every Monday-Friday date its rows modify ships a row, and every other date inside the window is audited normal.

### 2027

The [December 23 announcement](https://www.borsaistanbul.com/en/announcement/15666/trading-registration-and-settlement-principles-be-applied-exchange-markets-regarding-official-holidays-2027)
and the Equity Market appendix resolve [#391](https://github.com/SharurTrading/exchange-hours-rs/issues/391).
The November 27 checks below predate publication. Appendix 3 confirms the
January 1 closure previously based on the Equity Market FAQ and Law 2429.
Its Trade Information column lists two half days and eleven weekday closures.
May 1, 15 and 16 fall on a weekend. May 19 occurs once in the combined
Eid Al-Adha and Youth and Sports Day entry. The remaining weekdays follow
the normal week. Confirm the annex and procedure by 2026-12-31 UTC for
the first 2027 closure and by 2027-03-05 UTC for the first half day.
Continue the monthly check for revisions through the year.

| Trade date | Kind | Source statement or phase boundaries | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2027-01-01 | closed | Markets will be closed | `BIST-PP-TATIL-2027` | T1 | New Year’s Day, same civil trade date. |
| 2027-03-08 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-PP-TATIL-2027` | T1 | Same-date half day, phase boundaries from `BIST-PP-56`. |
| 2027-03-09 | closed | Markets will be closed | `BIST-PP-TATIL-2027` | T1 | Ramadan Feast, same civil trade date. |
| 2027-03-10 | closed | Markets will be closed | `BIST-PP-TATIL-2027` | T1 | Ramadan Feast, same civil trade date. |
| 2027-03-11 | closed | Markets will be closed | `BIST-PP-TATIL-2027` | T1 | Ramadan Feast, same civil trade date. |
| 2027-04-23 | closed | Markets will be closed | `BIST-PP-TATIL-2027` | T1 | National Sovereignty and Children’s Day, same civil trade date. |
| 2027-05-17 | closed | Markets will be closed | `BIST-PP-TATIL-2027` | T1 | Eid Al-Adha, same civil trade date. |
| 2027-05-18 | closed | Markets will be closed | `BIST-PP-TATIL-2027` | T1 | Eid Al-Adha, same civil trade date. |
| 2027-05-19 | closed | Markets will be closed | `BIST-PP-TATIL-2027` | T1 | Eid Al-Adha and Youth and Sports Day, same civil trade date. |
| 2027-07-15 | closed | Markets will be closed | `BIST-PP-TATIL-2027` | T1 | Democracy and National Unity Day, same civil trade date. |
| 2027-08-30 | closed | Markets will be closed | `BIST-PP-TATIL-2027` | T1 | Victory Day, same civil trade date. |
| 2027-10-28 | replacement blocks | 09:40, 09:55, 10:00, 12:30, 12:31, 12:35, 12:37, 12:38, 12:40 | `BIST-PP-TATIL-2027` | T1 | Same-date half day, phase boundaries from `BIST-PP-56`. |
| 2027-10-29 | closed | Markets will be closed | `BIST-PP-TATIL-2027` | T1 | Republic Day, same civil trade date. |

### Documents

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `BIST-PP-TATIL-2025` | 2025-01-01 .. 2026-12-31 | <https://www.borsaistanbul.com/files/pay-piyasasi-2025-yili-tatil-tablosu.pdf> | retrieved 2026-09-28 01:02 UTC | T1 | `55d639083395fb1374718582d5cf439a70855ad49fe321379b2c53991eeaf182` |
| `BIST-PP-TATIL-2026` | 2025-01-01 .. 2026-12-31 | <https://www.borsaistanbul.com/files/pay-piyasasi-2026-yili-tatil-tablosu.pdf> | retrieved 2026-09-28 01:02 UTC | T1 | `e45fa97e2f67d85b3571ce9e6c4758292a57379c2216fc88183f32504584e680` |
| `BIST-RESMI-TATIL-GUNLERI` | 2012-03-02 .. 2026-12-31 | <https://www.borsaistanbul.com/resmi-tatil-gunleri> | retrieved 2026-09-28 01:02 UTC | T1 | `a598c8021f1bfa4887612816a9845232eac5f8afdcbce8be278f359edd885ed2` |
| `IMKB-TH-2010-03-25` | 2010-03-25 .. 2012-03-01 (the pre-2012 İşlem Saatleri page; Normal-week rows) | <https://web.archive.org/web/20100325232952id_/http://www.imkb.gov.tr/Markets/StockMarket/TransactionHours.aspx> | Wayback `id_` replay of capture `20100325232952`, retrieved 2026-09-30 04:30 UTC | T1 | `f09a1962671b53fde20f02edb86bee6de72d22f98ca719c94bb02d05a33277a2` |
| `IMKB-TH-2011-07-27` | 2010-03-25 .. 2012-03-01 (the same page with auction methods detailed; Normal-week corroboration) | <https://web.archive.org/web/20110727072510id_/http://www.imkb.gov.tr/Markets/StockMarket/TransactionHours.aspx> | Wayback `id_` replay of capture `20110727072510`, retrieved 2026-09-30 04:32 UTC | T1 | `c0815e3e31fecbb9bbf6b4c88514e7b6de82688dd7e2a03fd9b3af26bbbb0e23` |
| `BIST-PAY-SSS-2026-11-27` | 2027-01-01 .. 2027-01-03 | <https://www.borsaistanbul.com/sss/pay-piyasasi> | retrieved 2026-11-27 05:52:22 UTC | T1 | `04c7e4337acebf91c64518052f13f839b571880660b3247790eee2b1422997db` |
| `TR-LAW-2429` | statutory January 1 date, Article 2(C) | <https://www5.tbmm.gov.tr/tutanaklar/KANUNLAR_KARARLAR/kanuntbmmc064/kanunmgkc064/kanunmgkc06402429.pdf> | retrieved 2026-11-27 05:52:22 UTC | T1, statutory date | `a14e215037cc61330a58c81c37328984e12ea6c343818ad9aa0cf81e7eda83bb` |
| `BIST-HOL-TR-2026-11-27` | 2027 publication check | <https://www.borsaistanbul.com/resmi-tatil-gunleri> | retrieved 2026-11-27 05:52:22 UTC | T1 | `167924a05b579e3f23ca78c98917ed1bed73d54f9555495f12e5f9a92744877c` |
| `BIST-HOL-EN-2026-11-27` | 2027 publication check | <https://www.borsaistanbul.com/en/official-holidays> | retrieved 2026-11-27 05:52:22 UTC | T1 | `c4fd708d384e1cb5a202e74d5cff5095727ffd9ede567119d6a1f2af30acafd1` |
| `BIST-ANN-TR-2026-11-27` | 2027 publication check | <https://www.borsaistanbul.com/duyurular> | retrieved 2026-11-27 05:52:22 UTC | T1 | `389c0678187cca8247029569437e2231e3f972c1a03b51b30aabe928908dea2c` |
| `BIST-PP-TATIL-2027` | 2027-01-01 .. 2027-12-31 | <https://www.borsaistanbul.com/files/equity-market-2027-holiday-schedule.pdf> | retrieved 2026-12-27 09:47:10 UTC | T1 | `c080d690e5ff9db0f445fc2989537de3fb39b08eeea79ac16201815470c85b08` |
| `BIST-394` | 2012 half day, p. 4 | <https://www.borsaistanbul.com/data/Genelge/gn2012394.pdf> | retrieved 2026-12-27 09:49:32 UTC | T1 | `430311ef3b9b776f21063f1f753161d40b58b626f48fb973009733951e23dd65` |
| `BIST-430` | 2013–2015 half days, p. 4 | <https://www.borsaistanbul.com/data/Genelge/gn2013430.pdf> | retrieved 2026-12-27 09:49:32 UTC | T1 | `e912508a6878a312920da3f205729b492ab0f93d93395fa2aea4c3da33e633fe` |
| `BIST-OPERATIONS` | Half-day order transfer, p. 34 | <https://www.borsaistanbul.com/data/kilavuzlar/borsa-istanbul-markets-operations.pdf> | retrieved 2026-12-27 09:51:08 UTC | T1 | `24fea6c92a4a2cde1f6954467fb29dc204305973f16589d9b44f39e4df27dfe1` |
| `BISTECH-2015` | Half days, Ek-5 p. 6 (PDF p. 76) | <https://www.borsaistanbul.com/files/bistech-sistemiyle-pay-piyasasi-yeni-yapidaki-islevsel-degisiklikler.pdf> | retrieved 2026-12-27 09:49:34 UTC | T1 | `42d098fdf0a211f2588e54eb9ed6d88b64957e8303452ecbbd95e03275be5ba5` |
| `BIST-13472` | BISTECH launch on 2015-11-30 | <https://www.borsaistanbul.com/en/announcement/13472/single-session-era-borsa-istanbul> | retrieved 2026-12-27 09:50:14 UTC | T1 | `20402736f02160f6c3761a5069b0f4a816170c317f4179ece89e8cc244b54689` |
| `BIST-13376` | Opening change on 2016-11-14 | <https://www.borsaistanbul.com/en/announcement/13376/borsa-istanbul-trading-session-hours-change> | retrieved 2026-12-27 09:50:11 UTC | T1 | `e9255ed9279a681da7e9b41c23d4e5dc898da1fc595a32750c059662f108258f` |
| `BIST-GRID-2019` | Continuous trading method, half days, p. 3 | <https://www.borsaistanbul.com/files/borsa-istanbul-equity-market-session-schedule-november-4-2019.pdf> | retrieved 2026-12-27 09:49:14 UTC | T1 | `77fe1edfc8867e5351b47665efc0be2171494ef8835fde3dc06828d73fad9248` |
| `BIST-PP-56` | Revision 56, pp. 155 and 164 | <https://www.borsaistanbul.com/files/pay-piyasasi-proseduru.pdf> | retrieved 2026-12-27 09:49:40 UTC | T1 | `95e6ba017dc7f341c3e046b234da77e11da61234f035d6febb00a722c3c367f3` |
| `BIST-PP-ENG-21` | English edition, pp. 161 and 173 | <https://www.borsaistanbul.com/files/equity-market-procedure.pdf> | retrieved 2026-12-27 09:48:17 UTC | T1 | `e476ba1f62c350087e1909ba85572266f91f5a87285c7a25edd4cd70e6ee0641` |

The historical holiday captures are under
`holidays/raw/equities/borsa_istanbul/2025-2027/` in the research store.
The November 27 captures are under
`holidays/raw/equities/borsa_istanbul/2027-new-year-standing-rule/`.
Both directories have an `INDEX.md` with capture details. The December 27
calendar, circulars and phase tables are under
`reviews/2026-12-27-sweep/borsa_istanbul/`.

## Sources

Row review: 2026-08-22 (UTC) is the date the ledger row was last reviewed as a
whole. Per-source retrieval dates were not recorded before the 2026-09-12
migration; where a later targeted review, capture or document date is recorded
beside a source below, that date governs for that source, and dates are added
as each source is re-verified.

- <https://www.borsaistanbul.com/files/equity-market-procedure.pdf> — Borsa İstanbul Equity Market Procedure, the current rulebook. Its call-auction rules state that "[n]o transactions are executed during the order collection period", and its session table splits the 09:40–10:00 opening auction into an Order Collection Process (09:40–09:55) and Determination of Opening Price (09:55 onward).
- <https://www.borsaistanbul.com/datum/closing_session.pdf> — Borsa İstanbul closing-session document, the 2012-03-02 revision's source.
- <https://www.borsaistanbul.com/data/Genelge/gn2012394.pdf> — Borsa İstanbul Genelge gn2012394, the 2012-07-16 afternoon extension.
- <https://www.borsaistanbul.com/data/Genelge/gn2013421.pdf> — Borsa İstanbul Genelge gn2013421, the 2013-04-05 opening change.
- <https://www.borsaistanbul.com/data/Genelge/gn2013430.pdf> — Borsa İstanbul Genelge gn2013430, the 2013-06-10 opening change.
- <https://www.borsaistanbul.com/en/announcement/13472/single-session-era-borsa-istanbul> — Borsa İstanbul announcement 13472, the 2015-11-30 midday call.
- <https://www.borsaistanbul.com/en/announcement/13446/new-arrangement-borsa-istanbul-equity-market-midday-session> — Borsa İstanbul announcement 13446, the 2016-03-28 midday-session rearrangement.
- <https://www.borsaistanbul.com/en/announcement/13376/borsa-istanbul-trading-session-hours-change> — Borsa İstanbul announcement 13376, the 2016-11-14 extended day. It states that "the trading session shall start at 09:40 with order collection" and that "[f]ollowing the end of the order collection phase at 09:55, continuous auction shall start at 10:00".
- <https://www.borsaistanbul.com/duyuru/11640/pay-piyasasi-seansinda-gun-ortasi-tek-fiyat-bolumu-hk-201956-sayili-duyuru> — Borsa İstanbul duyuru 2019/56, removing the midday single-price section on 2019-10-04.
- <https://www.borsaistanbul.com/resmi-tatil-gunleri> — Borsa İstanbul `Resmi Tatil Günleri`, the corporate official-holiday page and the holiday watch entry point; its year tables 2012-2026 print the half-day instants.
- <https://www.borsaistanbul.com/files/pay-piyasasi-2025-yili-tatil-tablosu.pdf> — `EK-3`, Pay Piyasası 2025 Yılı Tatil Tablosu.
- <https://www.borsaistanbul.com/files/pay-piyasasi-2026-yili-tatil-tablosu.pdf> — `EK-3`, Pay Piyasası 2026 Yılı Tatil Tablosu.

## Gaps and residual risks

- **Horizon at the floor since the 2026-10-05 no-changes verification.** The baseline profile below 2012-03-02 — morning opening call 09:30–09:50 and continuous 09:50–12:30, afternoon call 14:00–14:20 and continuous 14:20–17:30 — is the operator's own İşlem Saatleri page print of 2010-03-25, corroborated by the 2011-07-27 capture and ended by the operator's dated 2012-03-02 closing-auction change (see the Normal week section); the sweep recorded below found the operator's own timeline dating the era's last session-hours changes to October and November 2009, both pre-floor, so the ledger horizon moved from 2010-03-25 to the 2010-01-01 floor and the `NormalWeekCarried` refusals below the old horizon retired. The holiday window keeps its operator-printed 2012-03-02 opening. Below it, the span 2010-01-01..2012-03-01 answers its **session** questions from the sourced normal week since the 2026-10-07 bridged-residual ruling (AGENTS.md "Modeling conventions", #296 — the metadata reports `HolidayWindowsBridged` and the complete-calendar claim stays withheld) while the **holiday-table classification** (`is_closed_trade_date`) refuses a typed `UnresolvedGap` on every span date: the span has one flank only, nothing witnesses the pre-2012 holiday layer, and no closure is asserted that no operator statement witnesses. What is served: the sourced baseline grid's sessions on every span date. What is withheld: each span date's holiday arrangement, and the complete-calendar claim. The closer is unchanged: the operator's own holiday artifact for the era (the page's year tabs begin at 2012), which lands the era's rows as table data and shrinks the bridge to nothing.
- **Ordinary-week classification.** From 2016-11-14 only the 09:40–09:55 Order Collection Process is `order_entry`; 09:55–10:00 carries the opening print and stays `extended`. The midday single-price call and the 18:00–18:10 closing envelope each bundle collection with a price-determination leg that prints, so both stay `extended` whole. Earlier ordinary weeks bundle their opening calls as described above. Half-day replacements separate the collection legs using the dedicated tables.
- **Source set has no monitoring feed.** `EU-BIST` records that no stable consolidated announcements-feed URL is indexed; review means reopening the Equity Market Procedure, the individual circulars listed above, and the `Resmi Tatil Günleri` holiday page.
- **Service tier.** The consumer serves this venue live (it is one of the market-clock overview's venues), so the identity is **served** and the holiday-bearing calendar is reviewed monthly per LAW-WATCH.

**The 2026-10-05 no-changes verification moved the horizon to the floor.** The
maintainer's directive of that date asked whether the carried span
2010-01-01..2010-03-24 was a real gap; the sweep of the operator's own change
channels found no declared hours change inside it, so the İşlem Saatleri grid
is the verified state from the floor and the `NormalWeekCarried` refusals below
the old horizon retired. What was swept, the artifacts under
`normal-weeks/bist-carry-sweep/` in the research store (retrieved 2026-10-05
UTC, digests in the directory's `SHA256SUMS.txt`): the operator's own 2010
annual report (`imkb-2010-faaliyet-raporu.pdf`, live operator URL
`borsaistanbul.com/files/IMKB_FINAL.pdf`) prints the key-dates timeline whose
only session-hours entries before the carried region's end are **19 Ekim 2009
— "2. seans saatinin uzatılması"** (the afternoon 17:00→17:30 extension) and
**13 Kasım [2009] — "2. seansta da Açılış Seansı uygulaması"** (the afternoon
opening call), both pre-floor, with 2010's single entry the 30 April
"Seans saatleri değişikliği" that sits after the span; the pre-floor
TransactionHours captures of 2009-08-26 and 2009-09-08 (`imkb-th-2009-*`)
print the pre-extension 2. Seans 14:00–17:00, bracketing the 2009 changes from
below; the 2010-03-25 and 2010-04-30 captures (`imkb-th-20100325232952`,
`imkb-th-20100430183051`) print byte-identical equity grids, so the 30 April
change did not move the equity envelope; and the 2010-12-12 capture
(`imkb-th-20101212232247`) restates the same session bounds with restructured
intra-session phases. No BIST notice or circular in the era declares an equity
session change inside 2010-01-01..2010-03-24.

## Module narrative (moved from src/calendar/schedules/equities/europe/bist.rs on 2026-10-02 UTC)

The 2016-11-14 announcement cited below states
that "the trading session shall start at 09:40 with order collection" and
that "[f]ollowing the end of the order collection phase at 09:55, continuous
auction shall start at 10:00". The Equity Market Procedure's call-auction
rules add that "[n]o transactions are executed during the order collection
period", and its session table splits the 09:40-10:00 opening auction into an
Order Collection Process (09:40-09:55) and Determination of Opening Price
(09:55 onward). Only the collection leg moves; 09:55-10:00 carries the
opening print and stays in `extended`. The midday single-price call and the
18:00-18:10 closing/single-price envelope each bundle collection with a
price-determination leg that prints, so both stay in `extended` whole.

---

2012-03-02 closing auction:
https://www.borsaistanbul.com/datum/closing_session.pdf
2012-07-16 afternoon extension:
https://www.borsaistanbul.com/data/Genelge/gn2012394.pdf
2013-04-05 and 2013-06-10 opening changes:
https://www.borsaistanbul.com/data/Genelge/gn2013421.pdf
https://www.borsaistanbul.com/data/Genelge/gn2013430.pdf
2015-11-30 and 2016-03-28 midday calls:
https://www.borsaistanbul.com/en/announcement/13472/single-session-era-borsa-istanbul
https://www.borsaistanbul.com/en/announcement/13446/new-arrangement-borsa-istanbul-equity-market-midday-session
2016-11-14 extended day and 2019-10-04 midday-call removal:
https://www.borsaistanbul.com/en/announcement/13376/borsa-istanbul-trading-session-hours-change
https://www.borsaistanbul.com/duyuru/11640/pay-piyasasi-seansinda-gun-ortasi-tek-fiyat-bolumu-hk-201956-sayili-duyuru
