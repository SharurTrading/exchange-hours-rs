<!-- SPDX-License-Identifier: MIT-0 -->

# `ice_us_dollar_index` — evidence

- **Kind:** `MarketHoursKey`
- **Owner module:** [`ice_usdx.rs`](../../src/calendar/schedules/futures/us/ice_usdx.rs)
- **Source sets:** [`ICE-DERIVATIVES`](../schedules/sources.md#ice-derivatives)
- **Ledger row:** [verification.md](../schedules/verification.md)

## Ledger basis (moved from docs/schedules/verification.md on 2026-09-12 UTC)

**Gap: executable** — the uncertainty touches a window where trades print, so this row's history is served conservatively and the basis below says how. U.S. Dollar Index (`DX`) only. Current 20:00→17:00 NY grid with the Sunday 18:00 open confirmed by three independent primary ICE sources; dated 2011-02-14 close revision cited from an archived ICE notice. Partial because no primary source dates the pre-2011 grid. Confirmed 2026-08-31: ICE's 2007 currencies release states only the 20:00–18:00 ET currency-futures grid and never prints a USDX grid, and the earliest surviving master-table edition (August 2011) postdates the 2011-02-14 revision. The 2026-09-01 review established why that interval cannot be sourced: **ICE Futures U.S. sets these hours administratively, not by rule.** Its product rulebook chapters — Sugar No. 11, Cotton No. 2, Coffee, Cocoa, FCOJ and USDX, all captured December 2011 — contain no hours provision at all, and chapter 4 is trade-practice rules, so no SEC or CFTC filing fixes an ICE Futures U.S. trading hour and the master hours table is the only source. Its earliest surviving edition is August 2011. The gap is therefore bounded by document availability rather than by an unfinished search, and the August-2011 carry-back is the terminal answer unless an earlier edition surfaces.

## Revision rows

- 2011-02-14 — T1 — ICE ExNot 020311 DX hours — the electronic trading day ends at 17:00 NY; the notice states the opens are unchanged.

## Holidays

**Coverage:** 2025-01-01..2028-01-03 (inclusive trade dates). Tier: T1 throughout.

Below the window, the span the sourced week covers answers its **session** questions as the one-flank bridged residual since the 2026-10-07 ruling (AGENTS.md "Modeling conventions", #296 — the metadata reports `HolidayWindowsBridged`, the complete-calendar claim stays withheld, and the dates below this family's carried horizon keep refusing) while the **holiday-table classification** (`is_closed_trade_date`) refuses a typed `UnresolvedGap` on every span date: nothing witnesses the pre-2025 holiday layer, and no closure is asserted that no operator statement witnesses.

### Documents

Every artifact below is saved in the research store, and each row's own section quotes the bytes it keys.

| Document | Window | Replay or service URL | Capture or retrieval, UTC | Tier | sha256 |
|---|---|---|---|---|---|
| `IFUS-CAL-2025` | 2025-01-01 .. 2026-01-01 | <https://web.archive.org/web/20250523135551id_/https://www.ice.com/publicdocs/futures/IFUS_Trading_Hours_Holiday_Calendar.pdf> | Wayback `id_` replay of capture `20250523135551`, 2026-09-26 07:16:50 UTC | T1 | `0add2b10e7d6cb2a35b727db654e4ea87ed30970ec637f53e62dd044f553d049` |
| `IFUS-NOTICE-2025-GOODFRIDAY` | 2025-01-01 .. 2025-12-31 | <https://web.archive.org/web/20250409083118id_/https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US_2025_GoodFridayHoliday20250210.pdf> | Wayback `id_` replay of capture `20250409083118`, 2026-09-26 07:16:32 UTC | T1 | `18342cf005b428e18d15348d660126de3c9decb6b2ff93ffbc2fedefa116596c` |
| `IFUS-NOTICE-2025-THANKSGIVING` | 2025-01-01 .. 2025-12-31 | <https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US_2025_Thanksgiving_Holiday_updated.pdf> | retrieved live from the operator, 2026-09-26 07:21:20 UTC | T1 | `aa643597896431140300de04f60ea68c725dd1ad90e66f22d2cd5a9fe410d1db` |
| `IFUS-NOTICE-2025-INDEPENDENCE` | 2025-01-01 .. 2025-12-31 | <https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US_2025_IndDayHoliday_20250508.pdf> | retrieved live from the operator, 2026-10-09 23:49 UTC | T1 | `74b89e65fd51405d0df0fc4809785e470f8ed2823c18bd119fe6fd21d637cbe2` |
| `IFUS-NOTICE-2025-CHRISTMAS` | 2025-01-01 .. 2025-12-31 | <https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US_2025_Christmas_Holiday_20251031.pdf> | retrieved live from the operator, 2026-10-09 23:49 UTC | T1 | `b5e92b1abf47947bef85e290f2efc16c9fcd9288ce40830d293c71aca1007809` |
| `IFUS-CAL-2026` | 2026-01-01 .. 2026-12-31 | <https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US_Exchange_Notice_2026_Holiday_Calendar_20260609.pdf> | retrieved 2026-09-12 07:47 UTC | T1 | `b9723d9afa1c20a0792b628de36c7d3726add58ea3d94972a1e7cefd3e50bf4e` |
| `IFUS-CAL-2027` | 2027-01-01 .. 2028-01-03 | <https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US_Exchange_Notice-2027_Holiday_Calendar_20260604.pdf> | retrieved 2026-09-12 04:20 UTC | T1 | `d2e39a2db2a26e0578ad0d09b36f51dfdad8502635020fe79d66303c09c1a040` |
| `IFUS-NOTICE-2027-NEWYEAR` | 2026-12-31 .. 2027-01-04 | <https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US_2027_NewYearHoliday_20261124.pdf> | retrieved 2026-12-19 UTC (`reviews/2026-12-19-sweep/ice/`) | T1 | `f774a37a5385d3def864e53326777058561e0535a66cc7359605ad16a90f2c0a` |
| `IFUS-NOTICE-2027-MLK` | 2027-01-15 .. 2027-01-19 | <https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US_2027_MLKDay_Holiday_20261210.pdf> | retrieved 2026-12-19 UTC (`reviews/2026-12-19-sweep/ice/`) | T1 | `222df75e30b703894b68182c9100b6b2a1615a0a882e7288d13e37bb99aa1421` |
| `IFUS-NOTICE-2026-GOODFRIDAY` | 2026-01-01 .. 2026-12-31 | <https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US_2026_GoodFridayHoliday_20260202.pdf> | retrieved 2026-09-12 04:20 UTC | T1 | `0a38abd0c9c8b0f904e9701999ac56466610c46437bdfe0109f88e67da35d181` |
| `IFUS-NOTICE-2026-THANKSGIVING` | trade dates 2026-11-26 .. 2026-11-27 | <https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US_2026_Thanksgiving_Holiday_20260923.pdf> | retrieved live from the operator, 2026-09-27 19:39 UTC | T1 | `f153d1066d398ee1a65a598ed8fada26f95e7ad24b26e43b1ba720e073e6d28c` |
| `IFUS-NOTICE-2026-MEMORIAL` | 2026-01-01 .. 2026-12-31 | <https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US_2026_Memorial_DayHoliday_20260310.pdf> | retrieved 2026-09-12 04:20 UTC | T1 | `3dfe2a49babece024ce3cd91948e4fb27740abe31282fd9121097bd8433298f9` |
| `IFUS-NOTICE-2026-JUNETEENTH` | 2026-01-01 .. 2026-12-31 | <https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US_2026_JuneteenthHoliday_20260320.pdf> | retrieved 2026-09-12 04:20 UTC | T1 | `34a21ef6facf3dafd72d444ea352fc60e9b2dbf4fc674c1f4f8c199936169edd` |
| `IFUS-NOTICE-2026-INDEPENDENCE` | 2026-01-01 .. 2026-12-31 | <https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US__IndDayHoliday_.pdf> | retrieved 2026-09-12 04:20 UTC | T1 | `9de2852ed397d403cf8061358d98839954dbe861bf349fb91f57f95910983ea6` |
| `IFUS-NOTICE-2026-MLK` | trade dates 2026-01-16 .. 2026-01-20 | <https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US_2026_MLKDay_Holiday_20251203.pdf> | retrieved live from the operator, 2026-10-09 23:49 UTC | T1 | `1cab5d8d23084cce002098769fa472aa8795bd410fc30a2e43850ec319030780` |
| `IFUS-NOTICE-2026-PRESIDENTS` | trade dates 2026-02-13 .. 2026-02-17 | <https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US_2026_Presidents_Day_Holiday_20251223.pdf> | retrieved live from the operator, 2026-10-09 23:49 UTC | T1 | `961d3a35f54f13477ab927610e75e445cc9acefa2c3dd2d7b5340f0a9080e76b` |
| `IFUS-NOTICE-2026-CHRISTMAS` | trade dates 2026-12-24 .. 2026-12-28 | <https://www.ice.com/publicdocs/futures_us/exchange_notices/ICE_Futures_US_2026_Christmas_Holiday_20261022.pdf> | retrieved live from the operator, 2026-10-23 23:21 UTC | T1 | `a7658155b57c51085cd3b36abc9ff6b91f3ca353cda88365a06459ebb40f0801` |

**Notes on the documents.**
- `IFUS-CAL-2026` resolves to the Exchange-Notice copy, whose labels the rows follow; the Holiday-Hours-hub copy <https://www.ice.com/publicdocs/futures/IFUS_Trading_Hours_Holiday_Calendar.pdf> (retrieved 2026-09-12 04:19 UTC, sha256 `da97503545a3fb7607948367d30896685e220b36abed24aa02bbe1a21acb2817`) carries the earlier product-group headers with every `open` / `closed` / `open1` status cell identical.
- `IFUS-CAL-2027` is an unconditional published future, which LAW-NO-FABRICATED-DATES permits encoding ahead of its effective days.
- The 2026 equity-index companion notice of the same date (sha256 `6f07e49c36c70ef0c81cf028c3c7f539339b03092c81b22cf9c583f9f0c6b9e2`) is last-trade-day and final-settlement content only and keys nothing here (LAW-SESSION-NOT-EXPIRY).
- The four notices `IFUS-NOTICE-2025-INDEPENDENCE`, `IFUS-NOTICE-2025-CHRISTMAS`, `IFUS-NOTICE-2026-MLK` and `IFUS-NOTICE-2026-PRESIDENTS` were retrieved live on 2026-10-09 UTC through the operator's own notices listing service — POST `https://www.ice.com/api/sitesearchservice/v1/search/websitenotices?searchCollections=futures_us_exchange_notice&year=<YYYY>`, the machine channel behind the client-side notices page — which names every notice with its live URL; the T2 listing captures are under `holidays/raw/iceus-notices-service-2026-10-09/` with the PDFs beside them.
- The research store holds the 2025 artifacts under `holidays/raw/iceus-2025-2027/`, with each file's URL, UTC retrieval time, sha256 and byte count in its `INDEX.md` and `INVENTORY.tsv`; the 2026-2027 artifacts are under `holidays/raw/cfe-eurex-ice-cde-smfe-2026-2027/` and `…-fix/`.

### 2025

The 2025 block is the `July 5, 2024` — `2025 Trading Holiday Calendar`'s day-level spine and the per-holiday Exchange Notices for the holidays ICE issued one for. This family's own bullet names it on every per-holiday notice, so four rows come from notices; the notices the earlier waves could not retrieve were pulled live through the operator's own notices listing service on 2026-10-09 UTC, and where their bullets print `Regular Hours` the date carries no row. Every row below was read from the cited artifact's own bytes.

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2025-01-01 | closed | `closed` — no instant printed | `IFUS-CAL-2025` | T1 | ICE calendar date 2025-01-01, “New Year’s Day”; every group column prints `closed` |
| 2025-04-18 | closed | `Closed`; SETTLEMENT WINDOWS `None` | `IFUS-NOTICE-2025-GOODFRIDAY` | T1 | notice date Fri, Apr 18, bullet “U.S. Dollar Index®, Currency Pair, ICE Mortgage, Bond and SOFR Index Contracts, MSCI Stock and Bond Index, and NYSE Stock Index Contracts”; the same notice prints `Regular Hours` for Mon, Apr 21 |
| 2025-07-04 | early close | `Early Close – 1:00 pm, TAS trading will not be held` (SETTLEMENT WINDOWS `12:59-1:00 pm1`) — 13:00 NY | `IFUS-NOTICE-2025-INDEPENDENCE` | T1 | notice date Fri, July 4, bullet “U.S. Dollar Index® and Currency Pair contracts”; the same bullet prints `Regular Hours` for Thu, July 3, so the eve carries no row |
| 2025-11-27 | early close | `Early Close - 1:15 pm, TAS trading will not be held` (SETTLEMENT WINDOWS `12:59-1:00 pm 1`) — 13:15 NY | `IFUS-NOTICE-2025-THANKSGIVING` | T1 | revised notice, Thu, Nov 27, bullet “U.S. Dollar Index® and Currency Pair Contracts” |
| 2025-11-28 | early close | `Early Close - 1:15 pm, TAS ends at 1:00 pm` — 13:15 NY | `IFUS-NOTICE-2025-THANKSGIVING` | T1 | revised notice, Fri, Nov 28, the same bullet |
| 2025-12-24 | early close | `Early Close at 1:45 pm, TAS ends at 1:00 pm` (SETTLEMENT WINDOWS `12:59-1:00 pm`) — 13:45 NY | `IFUS-NOTICE-2025-CHRISTMAS` | T1 | notice date Wed, Dec 24, bullet “U.S. Dollar Index® and Currency Pair Contracts”; the same bullet prints `Regular Hours` for Fri, Dec 26, so Boxing Day carries no row |
| 2025-12-25 | closed | `closed` — no instant printed | `IFUS-CAL-2025` | T1 | ICE calendar date 2025-12-25, “Christmas Day”; every group column prints `closed` |

**Gaps, 2025:** **The 2025 Independence Day and Christmas notices were retrieved on 2026-10-09 UTC**, live from the operator through its own notices listing service (the machine channel behind the client-side notices page), closing the #168 channel. The family's own bullet is in both, so every date they touch is stated: Thu, July 3 prints `Regular Hours` (the eve is audited normal and carries no row), Fri, July 4 the 1:00 pm early close, Wed, Dec 24 the 1:45 pm early close, and Fri, Dec 26 `Regular Hours` (Boxing Day is audited normal and carries no row). **2026's MLK and Presidents Day notices also exist** — the earlier record that none did was an archive-channel failure, corrected the same UTC day when the listing named both — and their bullets print `Regular Hours, TAS trading will not be held` for this family on 2026-01-19 and 2026-02-16, so those dates carry no row either. **2025-12-31 is normal, not unsourced:** the 2026 New Year's notice's `Wed, Dec 31` column prints `Regular Hours` for “U.S. Dollar Index® and Currency Pair Contracts”.

**Interpretive steps, 2025:** ICE names `U.S. Dollar Index®` in its own bullet on every 2025 per-holiday notice, and the two London-bank-holiday notices state that “All other Exchange products will follow their regular trading schedules”, so no interpretive step carries these rows. The bullet prints `Regular Hours, TAS trading will not be held` on Mon, Jan 20; Mon, Feb 17; Mon, May 26; Thu, June 19; and Mon, Sep 1 — an unchanged session with only TAS suppressed, which is not a session boundary this crate models (LAW-SESSION-NOT-EXPIRY does not reach it either, but a TAS suppression states no open or close) — so those five dates carry no row and the family trades its ordinary Thursday or Monday. The same bullet prints `Regular Hours` on Mon, Apr 21, so the Easter Monday late open that Sugar, Coffee and Cocoa take leaves this family regular; and on Thu, July 3 and Fri, Dec 26 2025 the Independence Day and Christmas bullets print `Regular Hours` beside their holiday-day early closes, so those dates carry no row either.

### 2026

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2026-01-01 | closed | `closed` — no instant printed | `IFUS-CAL-2026` | T1 | ICE calendar date 2026-01-01, “New Year's Day”, `closed` for the Currency / Digital Asset / Stock / SOFR / MSCI Bond / Mortgage Index group |
| 2026-04-03 | late open and early close | `Late Open - 5:00 am / Early Close - 11:15 am, No TAS Trading` — 05:00 and 11:15 ET | `IFUS-NOTICE-2026-GOODFRIDAY` | T1 | notice date Fri, Apr 3, “U.S. Dollar Index®, Currency Pair, ICE Mortgage, SOFR Index and Digital Asset” bullet |
| 2026-05-25 | early close | `Early Close – 2:30 pm, TAS trading will not be held` — 14:30 ET | `IFUS-NOTICE-2026-MEMORIAL` | T1 | notice date Mon, May 25, “U.S. Dollar Index®, Currency Pair and Digital Asset Contracts” bullet |
| 2026-06-19 | early close | `Early Close – 2:30 pm, TAS trading will not be held` — 14:30 ET | `IFUS-NOTICE-2026-JUNETEENTH` | T1 | notice date Fri, June 19, “U.S. Dollar Index®, Currency Pair and Digital Asset Contracts” bullet |
| 2026-07-03 | early close | `Early Close – 2:30 pm, TAS trading will not be held` — 14:30 ET | `IFUS-NOTICE-2026-INDEPENDENCE` | T1 | notice date Fri, July 3, “U.S. Dollar Index®, Currency Pair and Digital Asset Contracts” bullet |
| 2026-11-26 | early close | `Early Close - 1:15 pm, TAS trading will not be held` — 13:15 NY; the TAS suspension is not a session boundary | `IFUS-NOTICE-2026-THANKSGIVING` | T1 | notice dated September 23, 2026, the family's own group bullet “U.S. Dollar Index®, Micro U.S. Dollar, Currency Pair and Digital Asset” |
| 2026-11-27 | early close | `Early Close - 1:15 pm, TAS ends at 1:00 pm` — 13:15 NY | `IFUS-NOTICE-2026-THANKSGIVING` | T1 | the same notice's Friday column for the same group |
| 2026-12-24 | early close | `Early Close at 1:15 pm, TAS ends at 1:00 pm` — 13:15 NY | `IFUS-NOTICE-2026-CHRISTMAS` | T1 | notice dated October 22, 2026, `Contracts: U.S. Dollar Index®, Micro U.S. Dollar, Currency Pair and Digital Asset`, Thu, Dec 24 column |
| 2026-12-25 | closed | `closed` — no instant printed | `IFUS-CAL-2026` | T1 | ICE calendar date 2026-12-25 |

**Gaps, 2026:** **The 2026 MLK and Presidents Day notices exist** — the earlier record that none did was an archive-channel failure, corrected on 2026-10-09 UTC when the operator's own notices listing service named both (issued 2025-12-03 and 2025-12-23, retrieved live the same day). Their bullets print `Regular Hours, TAS trading will not be held` for “U.S. Dollar Index®, Currency Pair … Contracts” on the holidays, so the two dates the table used to withhold are audited normal and carry no row; the TAS clause is a trade-type restriction, not a session boundary (LAW-SESSION-NOT-EXPIRY). **The 2026 Christmas notice issued on October 22, 2026 and was retrieved live 2026-10-23 UTC** (`IFUS-NOTICE-2026-CHRISTMAS`): its Christmas-eve column prints the family's own `U.S. Dollar Index®, Micro U.S. Dollar, Currency Pair and Digital Asset` bullet at an early close of 1:15 pm, TAS ends at 1:00 pm — the year's own instant, one half-hour earlier than 2025's 1:45 pm — and its Boxing Day column prints `Regular Hours`, so 2026-12-28 is audited normal and carries no row. The 2026 Thanksgiving notice issued on 2026-09-23 and its rows are read above. **`Daily Gold and Silver` may close on further days** the calendar does not name, by the operator's own admission, but that product group has no crate key. **Canola** is on ICE's calendar and has no crate identity in this block. Each gap is closed by the corresponding Exchange Notice.

**Interpretive steps, 2026:** ICE names “U.S. Dollar Index®” in its own bullet on every 2026 notice that gives instants, so no interpretive step carries these rows. The calendars key the family on the group “Currency, Digital Asset, Stock, SOFR, MSCI Bond, and Mortgage Index Contracts”, which is why the `open1` dates are `unsourced` here as well. **2026-09-07 ships no row**: the Labor Day notice prints “Regular Hours, TAS trading will not be held” for this family, and a TAS suspension is a trade-type restriction, not a session boundary (LAW-SESSION-NOT-EXPIRY), so the date is audited normal. **What is not a late open.** Good Friday's 05:00 is a time of day below the family's normal 20:00 first-open time, so the crate reads the late open as 05:00 ET on the trade date itself rather than on the preceding local date; the Thursday-evening leg, which opens at 20:00 ET on Thursday and belongs to the same trade date, falls before that instant and is deleted, which is what ICE states.

### 2027

| Trade date | Kind | Instant as printed | Document | Tier | Derived from |
|---|---|---|---|---|---|
| 2027-01-01 | closed | `closed` — no instant printed | `IFUS-NOTICE-2027-NEWYEAR` | T1 | ICE 2027 New Year notice dated 2026-11-24 |
| 2027-02-15 | unsourced | `open1` — footnote 1: “Trading Hours for these contracts will be announced in advance of the respective holiday via Exchange Notices”; no such notice exists | `IFUS-CAL-2027` | T1 | ICE calendar date 2027-02-15 |
| 2027-03-26 | unsourced | `open1` — footnote 1: “Trading Hours for these contracts will be announced in advance of the respective holiday via Exchange Notices”; no such notice exists | `IFUS-CAL-2027` | T1 | ICE calendar date 2027-03-26; the softs and energy groups print `closed`, this group prints `open1` |
| 2027-05-31 | unsourced | `open1` — footnote 1: “Trading Hours for these contracts will be announced in advance of the respective holiday via Exchange Notices”; no such notice exists | `IFUS-CAL-2027` | T1 | ICE calendar date 2027-05-31 |
| 2027-06-18 | unsourced | `open1` — footnote 1: “Trading Hours for these contracts will be announced in advance of the respective holiday via Exchange Notices”; no such notice exists | `IFUS-CAL-2027` | T1 | ICE calendar date 2027-06-18 |
| 2027-07-05 | unsourced | `open1` — footnote 1: “Trading Hours for these contracts will be announced in advance of the respective holiday via Exchange Notices”; no such notice exists | `IFUS-CAL-2027` | T1 | ICE calendar date 2027-07-05 |
| 2027-09-06 | unsourced | `open1` — footnote 1: “Trading Hours for these contracts will be announced in advance of the respective holiday via Exchange Notices”; no such notice exists | `IFUS-CAL-2027` | T1 | ICE calendar date 2027-09-06 |
| 2027-11-25 | unsourced | `open1` — footnote 1: “Trading Hours for these contracts will be announced in advance of the respective holiday via Exchange Notices”; no such notice exists | `IFUS-CAL-2027` | T1 | ICE calendar date 2027-11-25 |
| 2027-12-24 | closed | `closed` — no instant printed | `IFUS-CAL-2027` | T1 | ICE calendar date 2027-12-24 |
| 2027-12-27 | unsourced | `open1` — footnote 1: “Trading Hours for these contracts will be announced in advance of the respective holiday via Exchange Notices”; no such notice exists | `IFUS-CAL-2027` | T1 | ICE calendar date 2027-12-27 |

**Gaps, 2027:** **`2027-01-18` (MLK Day) was resolved on 2026-12-19 UTC by `IFUS-NOTICE-2027-MLK`, which prints `Regular Hours, TAS trading will not be held` for U.S. Dollar Index — audited normal, so it carries no row.** Every remaining 2027 `open1` date carries no instant yet: ICE announces those hours “in advance of the respective holiday via Exchange Notices”, so the remaining 2027 `open1` rows carry the calendar's status only. Closed by the remaining 2027 per-holiday Exchange Notices as they are issued. Coverage ends 2028-01-03, the last trade date the 2027 calendar names. Its last two dates are audited normal on the calendar itself: 2027-12-31 is not on ICE's 2027 calendar at all, and on 2028-01-03 — New Year's Day observed, since 2028-01-01 is a Saturday — every product group a crate identity routes to prints `open` and only Canola, which no crate identity models, prints `closed`; so neither date carries a row.

## Sources

Row review: 2026-08-23 (UTC) is the date the ledger row was last reviewed as a
whole. Per-source retrieval dates were not recorded before the 2026-09-12
migration; where a later targeted review, capture or document date is recorded
beside a source below, that date governs for that source, and dates are added
as each source is re-verified.

- <https://www.ice.com/publicdocs/futures_us/ICE_Futures_US_Regular_Trading_Hours.pdf> — ICE Futures U.S. Regular Trading Hours master table, live edition — the current grid.
- <https://web.archive.org/web/20111212140120id_/https://www.theice.com/publicdocs/futures_us/ICE_Futures_US_Regular_Trading_Hours.pdf> — ICE Regular Trading Hours master table, AUGUST 2011 edition — captured 2011-12-12, the earliest surviving edition. **Re-read and enumerated exhaustively at the 2026-08-31 targeted review**, which is later than this row's review date and governs for this source.
- <https://web.archive.org/web/20130122132629id_/https://www.theice.com/publicdocs/futures_us/ICE_Futures_US_Regular_Trading_Hours.pdf> — ICE Regular Trading Hours master table, JANUARY 2, 2013 edition — captured 2013-01-22. **Re-read and enumerated exhaustively at the 2026-08-31 targeted review**, which is later than this row's review date and governs for this source.
- <https://www.ice.com/products/194/US-Dollar-Index-USDX-Futures> — ICE USDX product page 194 — "Market opens at 6:00 pm on Sunday for Monday's trade date. Pre-open at 5:30 pm Sunday, 7:30 pm Monday through Thursday.".
- <https://www.ice.com/publicdocs/futures_us/ICE_Dollar_Index_FAQ.pdf> — ICE US Dollar Index FAQ — the Friday 17:00 wrap and the 30-minute order-entry window.
- <https://web.archive.org/web/20110222135802/https://www.theice.com/publicdocs/futures_us/exchange_notices/ExNot020311DXhours.pdf> — ICE Futures U.S. Exchange Notice, "Change To Electronic Trading Hours For IFUS Currency Contracts", 7 February 2011 — retired from ice.com, cited from the archive capture.
- <https://web.archive.org/web/20101224164411id_/https://www.theice.com/publicdocs/futures_us/exchange_notices/Currencies_Electronic_Trade.pdf> — ICE 2007 currencies release — states the currency-futures grid and never prints a USDX grid.
- <https://web.archive.org/web/20111213003348id_/https://www.theice.com/publicdocs/rulebooks/futures_us/15_USDX.pdf> — ICE Futures U.S. Rulebook chapter 15 (USDX), captured December 2011 — no hours provision. **Read at the 2026-09-01 targeted review** that established these hours are set administratively rather than by rule; that date is later than this row's review date and governs for this source.

## Gaps and residual risks

- **executable** — no primary source dates the pre-2011 USDX grid. The baseline's 18:00 NY close and its unchanged opens are known only because ICE's 7 February 2011 notice states the state it replaced; ICE's 2007 currencies release mentions the Dollar Index solely as having "began trading electronically in June" and never prints a USDX grid, and the earliest surviving master-table edition (AUGUST 2011) postdates the 2011-02-14 revision. Closing condition: an ICE document dating the pre-2011 grid. Dormant identity, so recorded here rather than opened as an issue.
- **executable** — January 2010 to August 2011 is unsourced. ICE Futures U.S. sets these hours administratively, not by rule: the product rulebook chapters captured December 2011 carry no hours provision at all and chapter 4 is trade-practice rules, so no SEC or CFTC filing fixes an ICE Futures U.S. trading hour and the master hours table is the only source. Its earliest surviving edition is AUGUST 2011 (captured 2011-12-12), enumerated exhaustively in the 2026-08-31 review. The gap is bounded by document availability rather than by an unfinished search, so the August-2011 carry-back is the terminal answer. Closing condition: an earlier edition of ICE's master hours table surfacing in a public archive. Dormant identity, so the gap is recorded here rather than opened as an issue (LAW-SERVICE-TIERS).
- **wording conflict, resolved** — the 2011 notice's parenthetical lists the unchanged weekday opens as "8:00 pm NY time Tuesday through Thursday evenings", which would leave Tuesday's trade date with no open at all. The master-table footnote applies the previous-business-day rule to every trade date, so the weekday evening mask stays Monday through Thursday; no primary source dates any change to which evenings carry an open, so none is encoded.
- **order-entry** — the 30-minute pre-open is carried back unchanged. ICE states it as a standing platform property rather than a dated one: the April 2011 edition of the USDX FAQ already reads "The ICE trading platform is available for order entry thirty minutes before the opening of trading", and the current product page repeats it.

## Module narrative (moved from src/calendar/schedules/futures/us/ice_usdx.rs on 2026-09-12 UTC)

USDX is a near-24-hour contract whose session commences on the evening before
its trade date, with a Sunday evening that opens two hours earlier than the
weekday evenings. ICE's June 2026 master hours table gives the row as
"USDX(R)   20:00** - 17:00", where footnote ** reads "Trading commences on
previous business day and on Sunday evenings only trading commences at
18:00".

The 18:00 Sunday open is stated by three independent primary ICE documents,
so it is modelled as a distinct rule rather than folded into the weekday
evening grid:
  1. the master hours table footnote ** quoted above;
  2. the ICE US Dollar Index FAQ - "Trading ends at 5:00 p.m. ET on Friday
     afternoon. On Sunday evening, trading in the contracts begins at 6:00
     p.m. ET; the trading session that begins on Sunday evening ends at 5:00
     p.m. ET on the following Monday";
  3. product page 194 - "Market opens at 6:00 pm on Sunday for Monday's trade
     date. Pre-open at 5:30 pm Sunday, 7:30 pm Monday through Thursday."

The weekday evening rule stops at Thursday: a Friday 20:00 open would belong
to a Saturday trade date, which does not exist, and the FAQ fixes the weekly
wrap at "5:00 p.m. ET on Friday afternoon".

https://www.ice.com/publicdocs/futures_us/ICE_Futures_US_Regular_Trading_Hours.pdf
https://www.ice.com/products/194/US-Dollar-Index-USDX-Futures
https://www.ice.com/publicdocs/futures_us/ICE_Dollar_Index_FAQ.pdf

---

Order entry only, 30 minutes ahead of each open, and nothing else: USDX has
no post-close pre-open ("PCPO") window. The 2018 PCPO notice that added one
to the ICE softs names only Coffee "C", Cotton No. 2, Cocoa, FCOJ, Sugar
No. 11 and Sugar No. 16, and neither the USDX product page nor the FAQ
publishes a post-close order-entry phase; the product page's only extended
phase is the Pre-Open column.

Verbatim from the product page: "NEW YORK  8:00 PM - 5:00 PM*  20:00 - 17:00
7:30 PM  19:30" and "Pre-open at 5:30 pm Sunday, 7:30 pm Monday through
Thursday."; the specification block adds "*The trading platform is available
30 minutes before the opening for order entry. Open on Sunday night is 6:00
PM ET; Pre-Open at 5:30 PM ET".

ICE's own wording settles the classification: the platform "is available 30
minutes before the opening for order entry" and nothing matches until the
open, so the Pre-Open goes in order_entry. USDX publishes no tradeable phase
outside its near-24-hour executable session, so the extended slice is empty.

https://www.ice.com/products/194/US-Dollar-Index-USDX-Futures

---

Baseline before 2011-02-14: the same evening opens, closing an hour later at
18:00 NY. The February 2011 notice changed only the close and said so
explicitly - "This change does not affect the start of the electronic trading
day for these products" - so the Sunday 18:00 and weekday-evening 20:00 opens
are carried back rather than reconstructed.

The Sunday rule has equal endpoints here. A SessionRule with `open_ssm ==
close_ssm` encodes exactly one complete local-day span, so Sunday 18:00 runs
continuously to Monday 18:00, which is what the pre-2011 grid described.

2026-09-30: the theice.com product-page channel was swept for pre-August-2011
editions (domain-wide CDX 2009-2012, 12 503 collapsed url keys; recorded in the
research store's `holidays/raw/equities/NORMAL-WEEK-RETRIEVALS-2026-09-30.md`).
The USDX product pages first appear in the archive after the earliest master
table edition, and no 2009-2011 archived ICE page or FAQ edition printing a DX
grid beyond the April 2011 FAQ already held survives. The terminal-answer
conclusion stands.

2026-09-01: WHY THE 2010-2011 INTERVAL CANNOT BE SOURCED. ICE Futures U.S.
sets these hours administratively, not by rule. Its product rulebook chapters
- Sugar No. 11, Cotton No. 2, Coffee, Cocoa, FCOJ and USDX, all captured
December 2011 - contain no hours provision at all, and chapter 4 is
trade-practice rules. No SEC or CFTC filing therefore fixes an ICE Futures
U.S. trading hour, and the master hours table is the only source; its earliest
surviving edition is August 2011. This interval is bounded by document
availability, not by an unfinished search, so the carry-back above is the
terminal answer unless an earlier edition surfaces.
https://web.archive.org/web/20111213011033id_/https://www.theice.com/publicdocs/rulebooks/futures_us/11_Sugar_11.pdf
https://web.archive.org/web/20111213011055id_/https://www.theice.com/publicdocs/rulebooks/futures_us/8_Coffee.pdf
https://web.archive.org/web/20111213011442id_/https://www.theice.com/publicdocs/rulebooks/futures_us/9_Cocoa.pdf
https://web.archive.org/web/20111213003348id_/https://www.theice.com/publicdocs/rulebooks/futures_us/15_USDX.pdf
2026-08-31: the pre-2011 dating question was re-worked and stays negative.
ICE's 2007 currencies release states only that "Electronic trading hours for
currency futures are from 8:00 p.m. ET through 6:00 p.m. ET each trading
day", and mentions the Dollar Index solely as having "began trading
electronically in June" - it never prints a USDX grid. The earliest surviving
edition of the master table is AUGUST 2011, after the 2011-02-14 close
revision. So no primary source dates the pre-2011 USDX grid, and the gap is
document availability rather than an unfinished search.
https://web.archive.org/web/20101224164411id_/https://www.theice.com/publicdocs/futures_us/exchange_notices/Currencies_Electronic_Trade.pdf

The notice's parenthetical lists the unchanged weekday opens as "8:00 pm NY
time Tuesday through Thursday evenings". That wording would leave Tuesday's
trade date with no open at all, and the master hours table footnote applies
the previous-business-day rule to every trade date, so the weekday evening
mask stays Monday through Thursday. No primary source dates any change to
which evenings carry an open, so none is encoded.

---

The 30-minute pre-open is carried back unchanged. ICE states it as a standing
platform property rather than a dated one - the April 2011 edition of the US
Dollar Index FAQ already reads "The ICE trading platform is available for
order entry thirty minutes before the opening of trading", and the current
product page repeats it. No primary source dates its introduction, so no
cutover is encoded for the order-entry phases; only the close moves in 2011.
The FAQ's wording - "available for order entry thirty minutes before the
opening of trading" - is also why the phase is order_entry in this era, not a
tradeable extended session.

https://www.ice.com/publicdocs/futures_us/ICE_Dollar_Index_FAQ.pdf

---

2011-02-14: "Effective with the start of trading for trade date Monday,
  February 14, 2011, the Exchange is implementing a change to electronic
  trading hours for the USDX futures and options contracts, the Euro Index
  futures contract and for all currency pair futures contracts on the ICE
  electronic trading platform: the trading day for these contracts will now
  end at 5:00 pm NY time. This change does not affect the start of the
  electronic trading day for these products (which remains as 6:00 pm NY time
  on Sunday evenings, 8:00 pm NY time Tuesday through Thursday evenings) or
  the settlement window for these products (which remains 2:59 to 3:00 pm)."
  ICE Futures U.S. Exchange Notice, "Change To Electronic Trading Hours For
  IFUS Currency Contracts", February 7, 2011. The notice has been retired
  from ice.com; per the crate's established practice for superseded operator
  documents, the archive capture is cited as-is.
  https://web.archive.org/web/20110222135802/https://www.theice.com/publicdocs/futures_us/exchange_notices/ExNot020311DXhours.pdf
Evidence: docs/evidence/ice_us_dollar_index.md

**Forward confirmation completed — 2026-10-31 23:21:52 UTC:** The publication check
tracked in [#374](https://github.com/SharurTrading/exchange-hours-rs/issues/374)
was completed before its 2026-12-23 confirm-by date. A fresh live retrieval of
`IFUS-NOTICE-2026-CHRISTMAS` at 2026-10-31 23:19:44 UTC has SHA-256
`a7658155b57c51085cd3b36abc9ff6b91f3ca353cda88365a06459ebb40f0801`,
identical to the original Documents-table artifact. Original retrieval history
is retained. USDX keeps the 13:15 NY Christmas-eve close, Closed on 25 December and regular matching on 28 December.

The current ICE notices listing was also retrieved at 2026-10-31 23:19:44 UTC;
no superseding Christmas-hours notice was identified among its latest ten
entries, dated 2–29 October. Exact URLs, retrieval instants, the PDF and
supporting ordinary-hours/PCPO documents, and the checks against merged data
are retained in `reviews/2026-10-31-confirm-374/ice/` in the research store
(`MANIFEST.json`, `REPORT.md` and `MERGED_DATA_CHECK.json`). This confirms the
published arrangements as checked; it does not witness future production
trading or establish that later notices cannot change them.
