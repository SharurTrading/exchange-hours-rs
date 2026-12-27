// SPDX-License-Identifier: MIT-0

//! National Stock Exchange of India holiday and special-session rows.
//! Audited windows: 2010-01-01..2027-12-31.
//! Evidence: `docs/evidence/nse_india.md`.

use crate::calendar::exceptions::ExceptionBlock;

use super::EvidenceTier::{T1, T2};
use super::HolidayKind::{Closed, ReplacementBlocks, Unsourced};
use super::{HolidayTable, holidays};

/// Muhurat replacement phases for 2019, 2020, 2021, 2022 and 2023.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static MUHURAT_EVENING_BLOCKS: [ExceptionBlock; 5] = [
    ExceptionBlock::extended(0, 17 * 3_600 + 45 * 60, 18 * 3_600),
    ExceptionBlock::order_entry(0, 18 * 3_600, 18 * 3_600 + 7 * 60),
    ExceptionBlock::extended(0, 18 * 3_600 + 7 * 60, 18 * 3_600 + 15 * 60),
    ExceptionBlock::regular(0, 18 * 3_600 + 15 * 60, 19 * 3_600 + 15 * 60),
    ExceptionBlock::extended(0, 19 * 3_600 + 25 * 60, 19 * 3_600 + 35 * 60),
];

/// Muhurat replacement phases for 2024-11-01.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static MUHURAT_2024_BLOCKS: [ExceptionBlock; 5] = [
    ExceptionBlock::extended(0, 17 * 3_600 + 30 * 60, 17 * 3_600 + 45 * 60),
    ExceptionBlock::order_entry(0, 17 * 3_600 + 45 * 60, 17 * 3_600 + 52 * 60),
    ExceptionBlock::extended(0, 17 * 3_600 + 52 * 60, 18 * 3_600),
    ExceptionBlock::regular(0, 18 * 3_600, 19 * 3_600),
    ExceptionBlock::extended(0, 19 * 3_600 + 10 * 60, 19 * 3_600 + 20 * 60),
];

/// Muhurat replacement phases for 2025-10-21.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static MUHURAT_2025_BLOCKS: [ExceptionBlock; 5] = [
    ExceptionBlock::extended(0, 13 * 3_600 + 15 * 60, 13 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(0, 13 * 3_600 + 30 * 60, 13 * 3_600 + 37 * 60),
    ExceptionBlock::extended(0, 13 * 3_600 + 37 * 60, 13 * 3_600 + 45 * 60),
    ExceptionBlock::regular(0, 13 * 3_600 + 45 * 60, 14 * 3_600 + 45 * 60),
    ExceptionBlock::extended(0, 14 * 3_600 + 55 * 60, 15 * 3_600 + 5 * 60),
];

/// 2026-11-08 — T1 — NSE-CIRC-2026-149 — venue-wide Muhurat session.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static MUHURAT_2026_BLOCKS: [ExceptionBlock; 6] = [
    ExceptionBlock::extended(0, 13 * 3_600 + 50 * 60, 14 * 3_600 + 5 * 60),
    ExceptionBlock::order_entry(0, 14 * 3_600 + 5 * 60, 14 * 3_600 + 13 * 60),
    ExceptionBlock::extended(0, 14 * 3_600 + 13 * 60, 14 * 3_600 + 17 * 60),
    ExceptionBlock::regular(0, 14 * 3_600 + 20 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::extended(0, 15 * 3_600 + 30 * 60, 15 * 3_600 + 35 * 60),
    ExceptionBlock::extended(0, 15 * 3_600 + 50 * 60, 16 * 3_600),
];

/// Muhurat replacement phases for 2010-11-05.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static MUHURAT_2010_BLOCKS: [ExceptionBlock; 4] = [
    ExceptionBlock::order_entry(0, 18 * 3_600, 18 * 3_600 + 7 * 60),
    ExceptionBlock::extended(0, 18 * 3_600 + 7 * 60, 18 * 3_600 + 15 * 60),
    ExceptionBlock::regular(0, 18 * 3_600 + 15 * 60, 19 * 3_600),
    ExceptionBlock::extended(0, 19 * 3_600 + 20 * 60, 19 * 3_600 + 30 * 60),
];

/// Muhurat replacement phases for 2015-11-11.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static MUHURAT_2015_BLOCKS: [ExceptionBlock; 4] = [
    ExceptionBlock::order_entry(0, 17 * 3_600 + 30 * 60, 17 * 3_600 + 37 * 60),
    ExceptionBlock::extended(0, 17 * 3_600 + 37 * 60, 17 * 3_600 + 45 * 60),
    ExceptionBlock::regular(0, 17 * 3_600 + 45 * 60, 18 * 3_600 + 45 * 60),
    ExceptionBlock::extended(0, 18 * 3_600 + 55 * 60, 19 * 3_600 + 5 * 60),
];

/// Muhurat replacement phases for 2014-10-23, 2016-10-30 and 2017-10-19.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static MUHURAT_2016_BLOCKS: [ExceptionBlock; 4] = [
    ExceptionBlock::order_entry(0, 18 * 3_600 + 15 * 60, 18 * 3_600 + 22 * 60),
    ExceptionBlock::extended(0, 18 * 3_600 + 22 * 60, 18 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 18 * 3_600 + 30 * 60, 19 * 3_600 + 30 * 60),
    ExceptionBlock::extended(0, 19 * 3_600 + 40 * 60, 19 * 3_600 + 50 * 60),
];

/// Muhurat replacement phases for 2011.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static MUHURAT_2011_BLOCKS: [ExceptionBlock; 4] = [
    ExceptionBlock::order_entry(0, 16 * 3_600 + 30 * 60, 16 * 3_600 + 37 * 60),
    ExceptionBlock::extended(0, 16 * 3_600 + 37 * 60, 16 * 3_600 + 45 * 60),
    ExceptionBlock::regular(0, 16 * 3_600 + 45 * 60, 18 * 3_600),
    ExceptionBlock::extended(0, 18 * 3_600 + 10 * 60, 18 * 3_600 + 20 * 60),
];

/// Muhurat replacement phases for 2012.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static MUHURAT_2012_BLOCKS: [ExceptionBlock; 4] = [
    ExceptionBlock::order_entry(0, 15 * 3_600 + 30 * 60, 15 * 3_600 + 37 * 60),
    ExceptionBlock::extended(0, 15 * 3_600 + 37 * 60, 15 * 3_600 + 45 * 60),
    ExceptionBlock::regular(0, 15 * 3_600 + 45 * 60, 17 * 3_600),
    ExceptionBlock::extended(0, 17 * 3_600 + 10 * 60, 17 * 3_600 + 20 * 60),
];

/// Muhurat replacement phases for 2013.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static MUHURAT_2013_BLOCKS: [ExceptionBlock; 4] = [
    ExceptionBlock::order_entry(0, 18 * 3_600, 18 * 3_600 + 7 * 60),
    ExceptionBlock::extended(0, 18 * 3_600 + 7 * 60, 18 * 3_600 + 15 * 60),
    ExceptionBlock::regular(0, 18 * 3_600 + 15 * 60, 19 * 3_600 + 30 * 60),
    ExceptionBlock::extended(0, 19 * 3_600 + 40 * 60, 19 * 3_600 + 50 * 60),
];

/// Muhurat replacement phases for 2018-11-07.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static MUHURAT_2018_BLOCKS: [ExceptionBlock; 5] = [
    ExceptionBlock::extended(0, 17 * 3_600, 17 * 3_600 + 15 * 60),
    ExceptionBlock::order_entry(0, 17 * 3_600 + 15 * 60, 17 * 3_600 + 22 * 60),
    ExceptionBlock::extended(0, 17 * 3_600 + 22 * 60, 17 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 17 * 3_600 + 30 * 60, 18 * 3_600 + 30 * 60),
    ExceptionBlock::extended(0, 18 * 3_600 + 40 * 60, 18 * 3_600 + 50 * 60),
];

/// Full-hours weekend cash sessions on 2020-02-01, 2024-01-20, 2025-02-01 and 2026-02-01.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static FULL_HOURS_WEEKEND_BLOCKS: [ExceptionBlock; 5] = [
    ExceptionBlock::extended(0, 8 * 3_600 + 45 * 60, 9 * 3_600),
    ExceptionBlock::order_entry(0, 9 * 3_600, 9 * 3_600 + 7 * 60),
    ExceptionBlock::extended(0, 9 * 3_600 + 7 * 60, 9 * 3_600 + 15 * 60),
    ExceptionBlock::regular(0, 9 * 3_600 + 15 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::extended(0, 15 * 3_600 + 40 * 60, 16 * 3_600),
];

/// Cash-market disaster-recovery sessions on 2024-03-02 and 2024-05-18.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static DISASTER_RECOVERY_2024_BLOCKS: [ExceptionBlock; 8] = [
    ExceptionBlock::extended(0, 8 * 3_600 + 45 * 60, 9 * 3_600),
    ExceptionBlock::order_entry(0, 9 * 3_600, 9 * 3_600 + 7 * 60),
    ExceptionBlock::extended(0, 9 * 3_600 + 7 * 60, 9 * 3_600 + 15 * 60),
    ExceptionBlock::regular(0, 9 * 3_600 + 15 * 60, 10 * 3_600),
    ExceptionBlock::order_entry(0, 11 * 3_600 + 15 * 60, 11 * 3_600 + 22 * 60),
    ExceptionBlock::extended(0, 11 * 3_600 + 22 * 60, 11 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 11 * 3_600 + 30 * 60, 12 * 3_600 + 30 * 60),
    ExceptionBlock::extended(0, 12 * 3_600 + 40 * 60, 12 * 3_600 + 50 * 60),
];

/// January, March and April 2012 live cash-market sessions.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static WEEKEND_2012_SHORT_BLOCKS: [ExceptionBlock; 4] = [
    ExceptionBlock::order_entry(0, 11 * 3_600, 11 * 3_600 + 7 * 60),
    ExceptionBlock::extended(0, 11 * 3_600 + 7 * 60, 11 * 3_600 + 15 * 60),
    ExceptionBlock::regular(0, 11 * 3_600 + 15 * 60, 12 * 3_600 + 45 * 60),
    ExceptionBlock::extended(0, 12 * 3_600 + 55 * 60, 13 * 3_600 + 5 * 60),
];

/// September 2012, May 2013 and March 2014 live cash-market sessions.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static WEEKEND_1305_CLOSE_BLOCKS: [ExceptionBlock; 4] = [
    ExceptionBlock::order_entry(0, 11 * 3_600, 11 * 3_600 + 7 * 60),
    ExceptionBlock::extended(0, 11 * 3_600 + 7 * 60, 11 * 3_600 + 15 * 60),
    ExceptionBlock::regular(0, 11 * 3_600 + 15 * 60, 12 * 3_600 + 45 * 60),
    ExceptionBlock::extended(0, 13 * 3_600 + 5 * 60, 13 * 3_600 + 15 * 60),
];

/// February 2015 Union Budget cash-market session.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static WEEKEND_2015_BUDGET_BLOCKS: [ExceptionBlock; 4] = [
    ExceptionBlock::order_entry(0, 9 * 3_600, 9 * 3_600 + 7 * 60),
    ExceptionBlock::extended(0, 9 * 3_600 + 7 * 60, 9 * 3_600 + 15 * 60),
    ExceptionBlock::regular(0, 9 * 3_600 + 15 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::extended(0, 15 * 3_600 + 40 * 60, 16 * 3_600),
];

/// February 2010 live cash-market session.
/// Evidence: `docs/evidence/nse_india.md`.
#[rustfmt::skip]
static WEEKEND_2010_BLOCKS: [ExceptionBlock; 2] = [
    ExceptionBlock::regular(0, 11 * 3_600, 12 * 3_600 + 30 * 60),
    ExceptionBlock::extended(0, 12 * 3_600 + 50 * 60, 13 * 3_600),
];

/// NSE trading holidays and special sessions.
// Evidence: docs/evidence/nse_india.md
pub(crate) static TABLE: &HolidayTable = holidays! {
    coverage: [
        (2010, 1, 1) ..= (2027, 12, 31),
    ],
    rows: [
        // 2010, from the operator's circular 061 ("Trading holidays for the
        // calendar year 2010", HOLIDAYS.zip inner eq_holidays.pdf).
        // 2010-01-01 - T1 - NSE-CIRC-2010-61 - New Year, Friday.
        (2010, 1, 1, Closed, T1, "NSE-CIRC-2010-61"),
        // 2010-01-26 - T1 - NSE-CIRC-2010-61 - Republic Day, Tuesday.
        (2010, 1, 26, Closed, T1, "NSE-CIRC-2010-61"),
        // 2010-02-06 - T1 - NSE-CMTR-14051 - Published live weekend session.
        (2010, 2, 6, ReplacementBlocks(&WEEKEND_2010_BLOCKS), T1, "NSE-CMTR-14051"),
        // 2010-02-12 - T1 - NSE-CIRC-2010-61 - Mahashivratri, Friday.
        (2010, 2, 12, Closed, T1, "NSE-CIRC-2010-61"),
        // 2010-03-01 - T1 - NSE-CIRC-2010-61 - Holi, Monday.
        (2010, 3, 1, Closed, T1, "NSE-CIRC-2010-61"),
        // 2010-03-24 - T1 - NSE-CIRC-2010-61 - Ram Navmi, Wednesday.
        (2010, 3, 24, Closed, T1, "NSE-CIRC-2010-61"),
        // 2010-04-02 - T1 - NSE-CIRC-2010-61 - Good Friday.
        (2010, 4, 2, Closed, T1, "NSE-CIRC-2010-61"),
        // 2010-04-14 - T1 - NSE-CIRC-2010-61 - Dr. Ambedkar Jayanti, Wednesday.
        (2010, 4, 14, Closed, T1, "NSE-CIRC-2010-61"),
        // 2010-09-10 - T1 - NSE-CIRC-2010-61 - Ramzan ID, Friday.
        (2010, 9, 10, Closed, T1, "NSE-CIRC-2010-61"),
        // 2010-11-05 - T1 - NSE-CIRC-2010-121 - Muhurat Trading.
        (2010, 11, 5, ReplacementBlocks(&MUHURAT_2010_BLOCKS), T1, "NSE-CIRC-2010-121"),
        // 2010-11-17 - T1 - NSE-CIRC-2010-61 - Bakri Id, Wednesday.
        (2010, 11, 17, Closed, T1, "NSE-CIRC-2010-61"),
        // 2010-12-17 - T1 - NSE-CIRC-2010-61 - Moharum, Friday.
        (2010, 12, 17, Closed, T1, "NSE-CIRC-2010-61"),
        // 2011, from the operator's 2011 trading-holiday page (corroborated
        // date-for-date by circular 126).
        // 2011-01-26 - T1 - NSE-HOL-PAGE-2011 - Republic Day, Wednesday.
        (2011, 1, 26, Closed, T1, "NSE-HOL-PAGE-2011"),
        // 2011-03-02 - T1 - NSE-HOL-PAGE-2011 - Mahashivratri, Wednesday.
        (2011, 3, 2, Closed, T1, "NSE-HOL-PAGE-2011"),
        // 2011-04-12 - T1 - NSE-HOL-PAGE-2011 - Ram Navmi, Tuesday.
        (2011, 4, 12, Closed, T1, "NSE-HOL-PAGE-2011"),
        // 2011-04-14 - T1 - NSE-HOL-PAGE-2011 - Dr. Ambedkar Jayanti, Thursday.
        (2011, 4, 14, Closed, T1, "NSE-HOL-PAGE-2011"),
        // 2011-04-22 - T1 - NSE-HOL-PAGE-2011 - Good Friday.
        (2011, 4, 22, Closed, T1, "NSE-HOL-PAGE-2011"),
        // 2011-08-15 - T1 - NSE-HOL-PAGE-2011 - Independence Day, Monday.
        (2011, 8, 15, Closed, T1, "NSE-HOL-PAGE-2011"),
        // 2011-08-31 - T1 - NSE-HOL-PAGE-2011 - Ramzan ID, Wednesday.
        (2011, 8, 31, Closed, T1, "NSE-HOL-PAGE-2011"),
        // 2011-09-01 - T1 - NSE-HOL-PAGE-2011 - Ganesh Chaturthi, Thursday.
        (2011, 9, 1, Closed, T1, "NSE-HOL-PAGE-2011"),
        // 2011-10-06 - T1 - NSE-HOL-PAGE-2011 - Dasara, Thursday.
        (2011, 10, 6, Closed, T1, "NSE-HOL-PAGE-2011"),
        // 2011-10-26 - T1 - NSE-CIRC-2011-57 - Muhurat Trading.
        (2011, 10, 26, ReplacementBlocks(&MUHURAT_2011_BLOCKS), T1, "NSE-CIRC-2011-57"),
        // 2011-10-27 - T1 - NSE-HOL-PAGE-2011 - Diwali-Balipratipada, Thursday.
        (2011, 10, 27, Closed, T1, "NSE-HOL-PAGE-2011"),
        // 2011-11-07 - T1 - NSE-HOL-PAGE-2011 - Bakri Id, Monday.
        (2011, 11, 7, Closed, T1, "NSE-HOL-PAGE-2011"),
        // 2011-11-10 - T1 - NSE-HOL-PAGE-2011 - Gurunanak Jayanti, Thursday.
        (2011, 11, 10, Closed, T1, "NSE-HOL-PAGE-2011"),
        // 2011-12-06 - T1 - NSE-HOL-PAGE-2011 - Moharum, Tuesday.
        (2011, 12, 6, Closed, T1, "NSE-HOL-PAGE-2011"),
        // 2012, from the operator's circular 66/2011 dated 2011-12-09
        // ("Trading holidays for the calendar year 2012"), recovered
        // 2026-10-06 UTC.
        // 2012-01-07 - T1 - NSE-CMTR-19734 - Published live weekend session.
        (2012, 1, 7, ReplacementBlocks(&WEEKEND_2012_SHORT_BLOCKS), T1, "NSE-CMTR-19734"),
        // 2012-01-26 - T1 - NSE-CIRC-2011-66 - Republic Day, Thursday.
        (2012, 1, 26, Closed, T1, "NSE-CIRC-2011-66"),
        // 2012-02-20 - T1 - NSE-CIRC-2011-66 - Mahashivratri, Monday.
        (2012, 2, 20, Closed, T1, "NSE-CIRC-2011-66"),
        // 2012-03-03 - T1 - NSE-CMTR-20063 - Published live weekend session.
        (2012, 3, 3, ReplacementBlocks(&WEEKEND_2012_SHORT_BLOCKS), T1, "NSE-CMTR-20063"),
        // 2012-03-08 - T1 - NSE-CIRC-2011-66 - Holi, Thursday.
        (2012, 3, 8, Closed, T1, "NSE-CIRC-2011-66"),
        // 2012-04-05 - T1 - NSE-CIRC-2011-66 - Mahavir Jayanti, Thursday.
        (2012, 4, 5, Closed, T1, "NSE-CIRC-2011-66"),
        // 2012-04-06 - T1 - NSE-CIRC-2011-66 - Good Friday.
        (2012, 4, 6, Closed, T1, "NSE-CIRC-2011-66"),
        // 2012-04-28 - T1 - NSE-CMTR-20561 - Published live weekend session.
        (2012, 4, 28, ReplacementBlocks(&WEEKEND_2012_SHORT_BLOCKS), T1, "NSE-CMTR-20561"),
        // 2012-05-01 - T1 - NSE-CIRC-2011-66 - May Day, Tuesday.
        (2012, 5, 1, Closed, T1, "NSE-CIRC-2011-66"),
        // 2012-08-15 - T1 - NSE-CIRC-2011-66 - Independence Day, Wednesday.
        (2012, 8, 15, Closed, T1, "NSE-CIRC-2011-66"),
        // 2012-08-20 - T1 - NSE-CIRC-2011-66 - Ramzan ID, Monday.
        (2012, 8, 20, Closed, T1, "NSE-CIRC-2011-66"),
        // 2012-09-08 - T1 - NSE-CIRC-2012-56 - Published live weekend session.
        (2012, 9, 8, ReplacementBlocks(&WEEKEND_1305_CLOSE_BLOCKS), T1, "NSE-CIRC-2012-56"),
        // 2012-09-19 - T1 - NSE-CIRC-2011-66 - Ganesh Chaturthi, Wednesday.
        (2012, 9, 19, Closed, T1, "NSE-CIRC-2011-66"),
        // 2012-10-02 - T1 - NSE-CIRC-2011-66 - Gandhi Jayanti, Tuesday.
        (2012, 10, 2, Closed, T1, "NSE-CIRC-2011-66"),
        // 2012-10-24 - T1 - NSE-CIRC-2011-66 - Dasera, Wednesday.
        (2012, 10, 24, Closed, T1, "NSE-CIRC-2011-66"),
        // 2012-11-13 - T1 - NSE-CIRC-2012-71 - Muhurat Trading.
        (2012, 11, 13, ReplacementBlocks(&MUHURAT_2012_BLOCKS), T1, "NSE-CIRC-2012-71"),
        // 2012-11-14 - T1 - NSE-CIRC-2011-66 - Diwali - Balipratipada, Wednesday.
        (2012, 11, 14, Closed, T1, "NSE-CIRC-2011-66"),
        // 2012-11-28 - T1 - NSE-CIRC-2011-66 - Gurunanak Jayanti, Wednesday.
        (2012, 11, 28, Closed, T1, "NSE-CIRC-2011-66"),
        // 2012-12-25 - T1 - NSE-CIRC-2011-66 - Christmas, Tuesday.
        (2012, 12, 25, Closed, T1, "NSE-CIRC-2011-66"),
        // 2013, from the operator's circular 79/2012 dated 2012-12-17.
        // 2013-03-27 - T1 - NSE-CIRC-2012-79 - Holi, Wednesday.
        (2013, 3, 27, Closed, T1, "NSE-CIRC-2012-79"),
        // 2013-03-29 - T1 - NSE-CIRC-2012-79 - Good Friday.
        (2013, 3, 29, Closed, T1, "NSE-CIRC-2012-79"),
        // 2013-04-19 - T1 - NSE-CIRC-2012-79 - Ram Navmi, Friday.
        (2013, 4, 19, Closed, T1, "NSE-CIRC-2012-79"),
        // 2013-04-24 - T1 - NSE-CIRC-2012-79 - Mahavir Jayanti, Wednesday.
        (2013, 4, 24, Closed, T1, "NSE-CIRC-2012-79"),
        // 2013-05-01 - T1 - NSE-CIRC-2012-79 - May Day, Wednesday.
        (2013, 5, 1, Closed, T1, "NSE-CIRC-2012-79"),
        // 2013-05-11 - T1 - NSE-CIRC-2013-33 - Published live weekend session.
        (2013, 5, 11, ReplacementBlocks(&WEEKEND_1305_CLOSE_BLOCKS), T1, "NSE-CIRC-2013-33"),
        // 2013-08-09 - T1 - NSE-CIRC-2012-79 - Ramzan ID, Friday.
        (2013, 8, 9, Closed, T1, "NSE-CIRC-2012-79"),
        // 2013-08-15 - T1 - NSE-CIRC-2012-79 - Independence Day, Thursday.
        (2013, 8, 15, Closed, T1, "NSE-CIRC-2012-79"),
        // 2013-09-09 - T1 - NSE-CIRC-2012-79 - Ganesh Chaturthi, Monday.
        (2013, 9, 9, Closed, T1, "NSE-CIRC-2012-79"),
        // 2013-10-02 - T1 - NSE-CIRC-2012-79 - Gandhi Jayanti, Wednesday.
        (2013, 10, 2, Closed, T1, "NSE-CIRC-2012-79"),
        // 2013-10-16 - T1 - NSE-CIRC-2012-79 - Bakri ID, Wednesday.
        (2013, 10, 16, Closed, T1, "NSE-CIRC-2012-79"),
        // 2013-11-03 - T1 - NSE-CIRC-2013-86 - Muhurat Trading.
        (2013, 11, 3, ReplacementBlocks(&MUHURAT_2013_BLOCKS), T1, "NSE-CIRC-2013-86"),
        // 2013-11-04 - T1 - NSE-CIRC-2012-79 - Diwali-Balipratipada, Monday.
        (2013, 11, 4, Closed, T1, "NSE-CIRC-2012-79"),
        // 2013-11-14 - T1 - NSE-CIRC-2012-79 - Moharram, Thursday.
        (2013, 11, 14, Closed, T1, "NSE-CIRC-2012-79"),
        // 2013-12-25 - T1 - NSE-CIRC-2012-79 - Christmas, Wednesday.
        (2013, 12, 25, Closed, T1, "NSE-CIRC-2012-79"),
        // 2014, from the operator's 2014 trading-holiday page.
        // 2014-02-27 - T1 - NSE-HOL-PAGE-2014 - Mahashivratri, Thursday.
        (2014, 2, 27, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2014-03-17 - T1 - NSE-HOL-PAGE-2014 - Holi, Monday.
        (2014, 3, 17, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2014-03-22 - T1 - NSE-CIRC-2014-11 - Published live weekend session.
        (2014, 3, 22, ReplacementBlocks(&WEEKEND_1305_CLOSE_BLOCKS), T1, "NSE-CIRC-2014-11"),
        // 2014-04-08 - T1 - NSE-HOL-PAGE-2014 - Ram Navmi, Tuesday.
        (2014, 4, 8, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2014-04-14 - T1 - NSE-HOL-PAGE-2014 - Dr. Babasaheb Ambedkar Jayanti, Monday.
        (2014, 4, 14, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2014-04-18 - T1 - NSE-HOL-PAGE-2014 - Good Friday.
        (2014, 4, 18, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2014-04-24 - T1 - NSE-CIRC-2014-21 - parliamentary election in Mumbai.
        (2014, 4, 24, Closed, T1, "NSE-CIRC-2014-21"),
        // 2014-05-01 - T1 - NSE-HOL-PAGE-2014 - May Day, Thursday.
        (2014, 5, 1, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2014-07-29 - T1 - NSE-HOL-PAGE-2014 - Ramzan ID, Tuesday.
        (2014, 7, 29, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2014-08-15 - T1 - NSE-HOL-PAGE-2014 - Independence Day, Friday.
        (2014, 8, 15, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2014-08-29 - T1 - NSE-HOL-PAGE-2014 - Ganesh Chaturthi, Friday.
        (2014, 8, 29, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2014-10-02 - T1 - NSE-HOL-PAGE-2014 - Mahatma Gandhi Jayanti, Thursday.
        (2014, 10, 2, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2014-10-03 - T1 - NSE-HOL-PAGE-2014 - Dasera, Friday.
        (2014, 10, 3, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2014-10-06 - T1 - NSE-HOL-PAGE-2014 - Bakri ID, Monday.
        (2014, 10, 6, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2014-10-15 - T1 - NSE-CIRC-2014-52 - Maharashtra Assembly election.
        (2014, 10, 15, Closed, T1, "NSE-CIRC-2014-52"),
        // 2014-10-23 - T1 - NSE-CIRC-2014-50 - Muhurat Trading.
        (2014, 10, 23, ReplacementBlocks(&MUHURAT_2016_BLOCKS), T1, "NSE-CIRC-2014-50"),
        // 2014-10-24 - T1 - NSE-HOL-PAGE-2014 - Diwali-Balipratipada, Friday.
        (2014, 10, 24, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2014-11-04 - T1 - NSE-HOL-PAGE-2014 - Moharram, Tuesday.
        (2014, 11, 4, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2014-11-06 - T1 - NSE-HOL-PAGE-2014 - Gurunank Jayanti, Thursday.
        (2014, 11, 6, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2014-12-25 - T1 - NSE-HOL-PAGE-2014 - Christmas, Thursday.
        (2014, 12, 25, Closed, T1, "NSE-HOL-PAGE-2014"),
        // 2015, from the operator's 2015 trading-holiday page.
        // 2015-01-26 - T1 - NSE-HOL-PAGE-2015 - Republic Day, Monday.
        (2015, 1, 26, Closed, T1, "NSE-HOL-PAGE-2015"),
        // 2015-02-17 - T1 - NSE-HOL-PAGE-2015 - Mahashivratri, Tuesday.
        (2015, 2, 17, Closed, T1, "NSE-HOL-PAGE-2015"),
        // 2015-02-28 - T1 - NSE-CIRC-2015-9 - Published live weekend session.
        (2015, 2, 28, ReplacementBlocks(&WEEKEND_2015_BUDGET_BLOCKS), T1, "NSE-CIRC-2015-9"),
        // 2015-03-06 - T1 - NSE-HOL-PAGE-2015 - Holi, Friday.
        (2015, 3, 6, Closed, T1, "NSE-HOL-PAGE-2015"),
        // 2015-04-02 - T1 - NSE-HOL-PAGE-2015 - Mahavir Jayanti, Thursday.
        (2015, 4, 2, Closed, T1, "NSE-HOL-PAGE-2015"),
        // 2015-04-03 - T1 - NSE-HOL-PAGE-2015 - Good Friday.
        (2015, 4, 3, Closed, T1, "NSE-HOL-PAGE-2015"),
        // 2015-04-14 - T1 - NSE-HOL-PAGE-2015 - Dr. Baba Saheb Ambedkar Jayanti, Tuesday.
        (2015, 4, 14, Closed, T1, "NSE-HOL-PAGE-2015"),
        // 2015-05-01 - T1 - NSE-HOL-PAGE-2015 - Maharashtra Day, Friday.
        (2015, 5, 1, Closed, T1, "NSE-HOL-PAGE-2015"),
        // 2015-09-17 - T1 - NSE-HOL-PAGE-2015 - Ganesh Chaturthi, Thursday.
        (2015, 9, 17, Closed, T1, "NSE-HOL-PAGE-2015"),
        // 2015-09-25 - T1 - NSE-HOL-PAGE-2015 - Bakri ID, Friday.
        (2015, 9, 25, Closed, T1, "NSE-HOL-PAGE-2015"),
        // 2015-10-02 - T1 - NSE-HOL-PAGE-2015 - Mahatma Gandhi Jayanti, Friday.
        (2015, 10, 2, Closed, T1, "NSE-HOL-PAGE-2015"),
        // 2015-10-22 - T1 - NSE-HOL-PAGE-2015 - Dussehra, Thursday.
        (2015, 10, 22, Closed, T1, "NSE-HOL-PAGE-2015"),
        // 2015-11-11 - T1 - NSE-CIRC-2015-65 - Muhurat Trading.
        (2015, 11, 11, ReplacementBlocks(&MUHURAT_2015_BLOCKS), T1, "NSE-CIRC-2015-65"),
        // 2015-11-12 - T1 - NSE-HOL-PAGE-2015 - Diwali-Balipratipada, Thursday.
        (2015, 11, 12, Closed, T1, "NSE-HOL-PAGE-2015"),
        // 2015-11-25 - T1 - NSE-HOL-PAGE-2015 - Gurunanak Jayanti, Wednesday.
        (2015, 11, 25, Closed, T1, "NSE-HOL-PAGE-2015"),
        // 2015-12-25 - T1 - NSE-HOL-PAGE-2015 - Christmas, Friday.
        (2015, 12, 25, Closed, T1, "NSE-HOL-PAGE-2015"),
        // 2016, from the operator's 2016 trading-holiday page.
        // 2016-01-26 - T1 - NSE-HOL-PAGE-2016 - Republic Day, Tuesday.
        (2016, 1, 26, Closed, T1, "NSE-HOL-PAGE-2016"),
        // 2016-03-07 - T1 - NSE-HOL-PAGE-2016 - Mahashivratri, Monday.
        (2016, 3, 7, Closed, T1, "NSE-HOL-PAGE-2016"),
        // 2016-03-24 - T1 - NSE-HOL-PAGE-2016 - Holi, Thursday.
        (2016, 3, 24, Closed, T1, "NSE-HOL-PAGE-2016"),
        // 2016-03-25 - T1 - NSE-HOL-PAGE-2016 - Good Friday.
        (2016, 3, 25, Closed, T1, "NSE-HOL-PAGE-2016"),
        // 2016-04-14 - T1 - NSE-HOL-PAGE-2016 - Dr. Baba Saheb Ambedkar Jayanti, Thursday.
        (2016, 4, 14, Closed, T1, "NSE-HOL-PAGE-2016"),
        // 2016-04-15 - T1 - NSE-HOL-PAGE-2016 - Ram Navami, Friday.
        (2016, 4, 15, Closed, T1, "NSE-HOL-PAGE-2016"),
        // 2016-04-19 - T1 - NSE-HOL-PAGE-2016 - Mahavir Jayanti, Tuesday.
        (2016, 4, 19, Closed, T1, "NSE-HOL-PAGE-2016"),
        // 2016-07-06 - T1 - NSE-HOL-PAGE-2016 - Id-uI-Fitar (Ramzan ID), Wednesday.
        (2016, 7, 6, Closed, T1, "NSE-HOL-PAGE-2016"),
        // 2016-08-15 - T1 - NSE-HOL-PAGE-2016 - Independence Day, Monday.
        (2016, 8, 15, Closed, T1, "NSE-HOL-PAGE-2016"),
        // 2016-09-05 - T1 - NSE-HOL-PAGE-2016 - Ganesh Chaturthi, Monday.
        (2016, 9, 5, Closed, T1, "NSE-HOL-PAGE-2016"),
        // 2016-09-13 - T1 - NSE-HOL-PAGE-2016 - Bakri ID, Tuesday.
        (2016, 9, 13, Closed, T1, "NSE-HOL-PAGE-2016"),
        // 2016-10-11 - T1 - NSE-HOL-PAGE-2016 - Dasera, Tuesday.
        (2016, 10, 11, Closed, T1, "NSE-HOL-PAGE-2016"),
        // 2016-10-12 - T1 - NSE-HOL-PAGE-2016 - Moharram, Wednesday.
        (2016, 10, 12, Closed, T1, "NSE-HOL-PAGE-2016"),
        // 2016-10-30 - T1 - NSE-CIRC-2016-56 - Muhurat Trading.
        (2016, 10, 30, ReplacementBlocks(&MUHURAT_2016_BLOCKS), T1, "NSE-CIRC-2016-56"),
        // 2016-10-31 - T1 - NSE-HOL-PAGE-2016 - Diwali-Balipratipada, Monday.
        (2016, 10, 31, Closed, T1, "NSE-HOL-PAGE-2016"),
        // 2016-11-14 - T1 - NSE-HOL-PAGE-2016 - Gurunanak Jayanti, Monday.
        (2016, 11, 14, Closed, T1, "NSE-HOL-PAGE-2016"),
        // 2017, from the operator's 2017 trading-holiday page.
        // 2017-01-26 - T1 - NSE-HOL-PAGE-2017 - Republic Day, Thursday.
        (2017, 1, 26, Closed, T1, "NSE-HOL-PAGE-2017"),
        // 2017-02-24 - T1 - NSE-HOL-PAGE-2017 - Mahashivratri, Friday.
        (2017, 2, 24, Closed, T1, "NSE-HOL-PAGE-2017"),
        // 2017-03-13 - T1 - NSE-HOL-PAGE-2017 - Holi, Monday.
        (2017, 3, 13, Closed, T1, "NSE-HOL-PAGE-2017"),
        // 2017-04-04 - T1 - NSE-HOL-PAGE-2017 - Ram Navami, Tuesday.
        (2017, 4, 4, Closed, T1, "NSE-HOL-PAGE-2017"),
        // 2017-04-14 - T1 - NSE-HOL-PAGE-2017 - Dr.Baba Saheb Ambedkar Jayanti /
        // Good Friday.
        (2017, 4, 14, Closed, T1, "NSE-HOL-PAGE-2017"),
        // 2017-05-01 - T1 - NSE-HOL-PAGE-2017 - Maharashtra Day, Monday.
        (2017, 5, 1, Closed, T1, "NSE-HOL-PAGE-2017"),
        // 2017-06-26 - T1 - NSE-HOL-PAGE-2017 - Id-Ul-Fitr (Ramzan ID), Monday.
        (2017, 6, 26, Closed, T1, "NSE-HOL-PAGE-2017"),
        // 2017-08-15 - T1 - NSE-HOL-PAGE-2017 - Independence Day, Tuesday.
        (2017, 8, 15, Closed, T1, "NSE-HOL-PAGE-2017"),
        // 2017-08-25 - T1 - NSE-HOL-PAGE-2017 - Ganesh Chaturthi, Friday.
        (2017, 8, 25, Closed, T1, "NSE-HOL-PAGE-2017"),
        // 2017-10-02 - T1 - NSE-HOL-PAGE-2017 - Mahatama Gandhi Jayanti, Monday.
        (2017, 10, 2, Closed, T1, "NSE-HOL-PAGE-2017"),
        // 2017-10-19 - T1 - NSE-CIRC-2017-60 - Muhurat Trading.
        (2017, 10, 19, ReplacementBlocks(&MUHURAT_2016_BLOCKS), T1, "NSE-CIRC-2017-60"),
        // 2017-10-20 - T1 - NSE-HOL-PAGE-2017 - Diwali-Balipratipada, Friday.
        (2017, 10, 20, Closed, T1, "NSE-HOL-PAGE-2017"),
        // 2017-12-25 - T1 - NSE-HOL-PAGE-2017 - Christmas, Monday.
        (2017, 12, 25, Closed, T1, "NSE-HOL-PAGE-2017"),
        // 2018-01-26 - T1 - NSE-CIRC-2017-71 - Republic Day.
        (2018, 1, 26, Closed, T1, "NSE-CIRC-2017-71"),
        // 2018-02-13 - T1 - NSE-CIRC-2017-71 - Mahashivratri.
        (2018, 2, 13, Closed, T1, "NSE-CIRC-2017-71"),
        // 2018-03-02 - T1 - NSE-CIRC-2017-71 - Holi.
        (2018, 3, 2, Closed, T1, "NSE-CIRC-2017-71"),
        // 2018-03-29 - T1 - NSE-CIRC-2017-71 - Mahavir Jayanti.
        (2018, 3, 29, Closed, T1, "NSE-CIRC-2017-71"),
        // 2018-03-30 - T1 - NSE-CIRC-2017-71 - Good Friday.
        (2018, 3, 30, Closed, T1, "NSE-CIRC-2017-71"),
        // 2018-05-01 - T1 - NSE-CIRC-2017-71 - Maharashtra Day.
        (2018, 5, 1, Closed, T1, "NSE-CIRC-2017-71"),
        // 2018-08-15 - T1 - NSE-CIRC-2017-71 - Independence Day.
        (2018, 8, 15, Closed, T1, "NSE-CIRC-2017-71"),
        // 2018-08-22 - T1 - NSE-CIRC-2017-71 - Bakri ID.
        (2018, 8, 22, Closed, T1, "NSE-CIRC-2017-71"),
        // 2018-09-13 - T1 - NSE-CIRC-2017-71 - Ganesh Chaturthi.
        (2018, 9, 13, Closed, T1, "NSE-CIRC-2017-71"),
        // 2018-09-20 - T1 - NSE-CIRC-2017-71 - Moharram.
        (2018, 9, 20, Closed, T1, "NSE-CIRC-2017-71"),
        // 2018-10-02 - T1 - NSE-CIRC-2017-71 - Mahatma Gandhi Jayanti.
        (2018, 10, 2, Closed, T1, "NSE-CIRC-2017-71"),
        // 2018-10-18 - T1 - NSE-CIRC-2017-71 - Dasera.
        (2018, 10, 18, Closed, T1, "NSE-CIRC-2017-71"),
        // 2018-11-07 - T1 - NSE-CIRC-2018-93 - Muhurat Trading.
        (2018, 11, 7, ReplacementBlocks(&MUHURAT_2018_BLOCKS), T1, "NSE-CIRC-2018-93"),
        // 2018-11-08 - T1 - NSE-CIRC-2017-71 - Diwali-Balipratipada.
        (2018, 11, 8, Closed, T1, "NSE-CIRC-2017-71"),
        // 2018-11-23 - T1 - NSE-CIRC-2017-71 - Gurunanak Jayanti.
        (2018, 11, 23, Closed, T1, "NSE-CIRC-2017-71"),
        // 2018-12-25 - T1 - NSE-CIRC-2017-71 - Christmas.
        (2018, 12, 25, Closed, T1, "NSE-CIRC-2017-71"),
        // 2019, from the operator's 2019 trading-holiday page.
        // 2019-03-04 - T1 - NSE-HOL-PAGE-2019 - Mahashivratri, Monday.
        (2019, 3, 4, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2019-03-21 - T1 - NSE-HOL-PAGE-2019 - Holi, Thursday.
        (2019, 3, 21, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2019-04-17 - T1 - NSE-HOL-PAGE-2019 - Mahavir Jayanti, Wednesday.
        (2019, 4, 17, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2019-04-19 - T1 - NSE-HOL-PAGE-2019 - Good Friday.
        (2019, 4, 19, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2019-04-29 - T1 - NSE-HOL-PAGE-2019 - Parliamentary Elections, Monday.
        (2019, 4, 29, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2019-05-01 - T1 - NSE-HOL-PAGE-2019 - Maharashtra Day, Wednesday.
        (2019, 5, 1, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2019-06-05 - T1 - NSE-HOL-PAGE-2019 - Id-Ul-Fitr (Ramzan ID), Wednesday.
        (2019, 6, 5, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2019-08-12 - T1 - NSE-HOL-PAGE-2019 - Bakri Id, Monday.
        (2019, 8, 12, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2019-08-15 - T1 - NSE-HOL-PAGE-2019 - Independence Day, Thursday.
        (2019, 8, 15, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2019-09-02 - T1 - NSE-HOL-PAGE-2019 - Ganesh Chaturthi, Monday.
        (2019, 9, 2, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2019-09-10 - T1 - NSE-HOL-PAGE-2019 - Moharram, Tuesday.
        (2019, 9, 10, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2019-10-02 - T1 - NSE-HOL-PAGE-2019 - Mahatma Gandhi Jayanti, Wednesday.
        (2019, 10, 2, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2019-10-08 - T1 - NSE-HOL-PAGE-2019 - Dasera, Tuesday.
        (2019, 10, 8, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2019-10-27 - T1 - NSE-CIRC-2019-131 - Muhurat Trading.
        (2019, 10, 27, ReplacementBlocks(&MUHURAT_EVENING_BLOCKS), T1, "NSE-CIRC-2019-131"),
        // 2019-10-28 - T1 - NSE-HOL-PAGE-2019 - Diwali-Balipratipada, Monday.
        (2019, 10, 28, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2019-11-12 - T1 - NSE-HOL-PAGE-2019 - Gurunanak Jayanti, Tuesday.
        (2019, 11, 12, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2019-12-25 - T1 - NSE-HOL-PAGE-2019 - Christmas, Wednesday.
        (2019, 12, 25, Closed, T1, "NSE-HOL-PAGE-2019"),
        // 2020, from the operator's 2020 equities holiday page.
        // 2020-02-01 - T1 - NSE-CIRC-2020-5 - Published live weekend session.
        (2020, 2, 1, ReplacementBlocks(&FULL_HOURS_WEEKEND_BLOCKS), T1, "NSE-CIRC-2020-5"),
        // 2020-02-21 - T1 - NSE-HOL-PAGE-2020 - Mahashivratri, Friday.
        (2020, 2, 21, Closed, T1, "NSE-HOL-PAGE-2020"),
        // 2020-03-10 - T1 - NSE-HOL-PAGE-2020 - Holi, Tuesday.
        (2020, 3, 10, Closed, T1, "NSE-HOL-PAGE-2020"),
        // 2020-04-02 - T1 - NSE-HOL-PAGE-2020 - Ram Navami, Thursday.
        (2020, 4, 2, Closed, T1, "NSE-HOL-PAGE-2020"),
        // 2020-04-06 - T1 - NSE-HOL-PAGE-2020 - Mahavir Jayanti, Monday.
        (2020, 4, 6, Closed, T1, "NSE-HOL-PAGE-2020"),
        // 2020-04-10 - T1 - NSE-HOL-PAGE-2020 - Good Friday.
        (2020, 4, 10, Closed, T1, "NSE-HOL-PAGE-2020"),
        // 2020-04-14 - T1 - NSE-HOL-PAGE-2020 - Dr.Baba Saheb Ambedkar Jayanti, Tuesday.
        (2020, 4, 14, Closed, T1, "NSE-HOL-PAGE-2020"),
        // 2020-05-01 - T1 - NSE-HOL-PAGE-2020 - Maharashtra Day, Friday.
        (2020, 5, 1, Closed, T1, "NSE-HOL-PAGE-2020"),
        // 2020-05-25 - T1 - NSE-HOL-PAGE-2020 - Id-Ul-Fitr (Ramzan ID), Monday.
        (2020, 5, 25, Closed, T1, "NSE-HOL-PAGE-2020"),
        // 2020-10-02 - T1 - NSE-HOL-PAGE-2020 - Mahatma Gandhi Jayanti, Friday.
        (2020, 10, 2, Closed, T1, "NSE-HOL-PAGE-2020"),
        // 2020-11-14 - T1 - NSE-CIRC-2020-98 - Muhurat Trading.
        (2020, 11, 14, ReplacementBlocks(&MUHURAT_EVENING_BLOCKS), T1, "NSE-CIRC-2020-98"),
        // 2020-11-16 - T1 - NSE-HOL-PAGE-2020 - Diwali-Balipratipada, Monday.
        (2020, 11, 16, Closed, T1, "NSE-HOL-PAGE-2020"),
        // 2020-11-30 - T1 - NSE-HOL-PAGE-2020 - Gurunanak Jayanti, Monday.
        (2020, 11, 30, Closed, T1, "NSE-HOL-PAGE-2020"),
        // 2020-12-25 - T1 - NSE-HOL-PAGE-2020 - Christmas, Friday.
        (2020, 12, 25, Closed, T1, "NSE-HOL-PAGE-2020"),
        // 2021, from the annual holiday page and Muhurat circular.
        // 2021-01-26 - T1 - NSE-HOL-PAGE-2021 - Republic Day, Tuesday.
        (2021, 1, 26, Closed, T1, "NSE-HOL-PAGE-2021"),
        // 2021-03-11 - T1 - NSE-HOL-PAGE-2021 - Mahashivratri, Thursday.
        (2021, 3, 11, Closed, T1, "NSE-HOL-PAGE-2021"),
        // 2021-03-29 - T1 - NSE-HOL-PAGE-2021 - Holi, Monday.
        (2021, 3, 29, Closed, T1, "NSE-HOL-PAGE-2021"),
        // 2021-04-02 - T1 - NSE-HOL-PAGE-2021 - Good Friday.
        (2021, 4, 2, Closed, T1, "NSE-HOL-PAGE-2021"),
        // 2021-04-14 - T1 - NSE-HOL-PAGE-2021 - Dr.Baba Saheb Ambedkar Jayanti, Wednesday.
        (2021, 4, 14, Closed, T1, "NSE-HOL-PAGE-2021"),
        // 2021-04-21 - T1 - NSE-HOL-PAGE-2021 - Ram Navami, Wednesday.
        (2021, 4, 21, Closed, T1, "NSE-HOL-PAGE-2021"),
        // 2021-05-13 - T1 - NSE-HOL-PAGE-2021 - Id-Ul-Fitr (Ramzan ID), Thursday.
        (2021, 5, 13, Closed, T1, "NSE-HOL-PAGE-2021"),
        // 2021-07-21 - T1 - NSE-HOL-PAGE-2021 - Bakri Id, Wednesday.
        (2021, 7, 21, Closed, T1, "NSE-HOL-PAGE-2021"),
        // 2021-08-19 - T1 - NSE-HOL-PAGE-2021 - Moharram, Thursday.
        (2021, 8, 19, Closed, T1, "NSE-HOL-PAGE-2021"),
        // 2021-09-10 - T1 - NSE-HOL-PAGE-2021 - Ganesh Chaturthi, Friday.
        (2021, 9, 10, Closed, T1, "NSE-HOL-PAGE-2021"),
        // 2021-10-15 - T1 - NSE-HOL-PAGE-2021 - Dussehra, Friday.
        (2021, 10, 15, Closed, T1, "NSE-HOL-PAGE-2021"),
        // 2021-11-04 - T1 - NSE-CIRC-2021-109 - Muhurat Trading.
        (2021, 11, 4, ReplacementBlocks(&MUHURAT_EVENING_BLOCKS), T1, "NSE-CIRC-2021-109"),
        // 2021-11-05 - T1 - NSE-HOL-PAGE-2021 - Diwali-Balipratipada, Friday.
        (2021, 11, 5, Closed, T1, "NSE-HOL-PAGE-2021"),
        // 2021-11-19 - T1 - NSE-HOL-PAGE-2021 - Gurunanak Jayanti, Friday.
        (2021, 11, 19, Closed, T1, "NSE-HOL-PAGE-2021"),
        // 2022, from the operator's 2022 trading-holiday page (corroborated
        // date-for-date by the holiday-master T2 feed).
        // 2022-01-26 - T1 - NSE-HOL-PAGE-2022 - Republic Day, Wednesday.
        (2022, 1, 26, Closed, T1, "NSE-HOL-PAGE-2022"),
        // 2022-03-01 - T1 - NSE-HOL-PAGE-2022 - Mahashivratri, Tuesday.
        (2022, 3, 1, Closed, T1, "NSE-HOL-PAGE-2022"),
        // 2022-03-18 - T1 - NSE-HOL-PAGE-2022 - Holi, Friday.
        (2022, 3, 18, Closed, T1, "NSE-HOL-PAGE-2022"),
        // 2022-04-14 - T1 - NSE-HOL-PAGE-2022 - Dr.Baba Saheb Ambedkar Jayanti /
        // Mahavir Jayanti, Thursday.
        (2022, 4, 14, Closed, T1, "NSE-HOL-PAGE-2022"),
        // 2022-04-15 - T1 - NSE-HOL-PAGE-2022 - Good Friday.
        (2022, 4, 15, Closed, T1, "NSE-HOL-PAGE-2022"),
        // 2022-05-03 - T1 - NSE-HOL-PAGE-2022 - Id-Ul-Fitr (Ramzan ID), Tuesday.
        (2022, 5, 3, Closed, T1, "NSE-HOL-PAGE-2022"),
        // 2022-08-09 - T1 - NSE-HOL-PAGE-2022 - Moharram, Tuesday.
        (2022, 8, 9, Closed, T1, "NSE-HOL-PAGE-2022"),
        // 2022-08-15 - T1 - NSE-HOL-PAGE-2022 - Independence Day, Monday.
        (2022, 8, 15, Closed, T1, "NSE-HOL-PAGE-2022"),
        // 2022-08-31 - T1 - NSE-HOL-PAGE-2022 - Ganesh Chaturthi, Wednesday.
        (2022, 8, 31, Closed, T1, "NSE-HOL-PAGE-2022"),
        // 2022-10-05 - T1 - NSE-HOL-PAGE-2022 - Dussehra, Wednesday.
        (2022, 10, 5, Closed, T1, "NSE-HOL-PAGE-2022"),
        // 2022-10-24 - T1 - NSE-CIRC-2022-124 - Diwali * Laxmi Pujan: the
        // operator's circular 124/2022 (2022-10-11) states the Monday
        // Muhurat session's complete schedule (identical to 2020's); the row
        // restates it as one replacement day.
        (2022, 10, 24, ReplacementBlocks(&MUHURAT_EVENING_BLOCKS), T1, "NSE-CIRC-2022-124"),
        // 2022-10-26 - T1 - NSE-HOL-PAGE-2022 - Diwali-Balipratipada, Wednesday.
        (2022, 10, 26, Closed, T1, "NSE-HOL-PAGE-2022"),
        // 2022-11-08 - T1 - NSE-HOL-PAGE-2022 - Gurunanak Jayanti, Tuesday.
        (2022, 11, 8, Closed, T1, "NSE-HOL-PAGE-2022"),
        // 2023, from the operator's holiday-master T2 feed (CM segment).
        // 2023-01-26 - T2 - NSE-HOLMASTER-2023 - Republic Day, Thursday.
        (2023, 1, 26, Closed, T2, "NSE-HOLMASTER-2023"),
        // 2023-03-07 - T2 - NSE-HOLMASTER-2023 - Holi, Tuesday.
        (2023, 3, 7, Closed, T2, "NSE-HOLMASTER-2023"),
        // 2023-03-30 - T2 - NSE-HOLMASTER-2023 - Ram Navami, Thursday.
        (2023, 3, 30, Closed, T2, "NSE-HOLMASTER-2023"),
        // 2023-04-04 - T2 - NSE-HOLMASTER-2023 - Mahavir Jayanti, Tuesday.
        (2023, 4, 4, Closed, T2, "NSE-HOLMASTER-2023"),
        // 2023-04-07 - T2 - NSE-HOLMASTER-2023 - Good Friday.
        (2023, 4, 7, Closed, T2, "NSE-HOLMASTER-2023"),
        // 2023-04-14 - T2 - NSE-HOLMASTER-2023 - Dr. Baba Saheb Ambedkar Jayanti, Friday.
        (2023, 4, 14, Closed, T2, "NSE-HOLMASTER-2023"),
        // 2023-05-01 - T2 - NSE-HOLMASTER-2023 - Maharashtra Day, Monday.
        (2023, 5, 1, Closed, T2, "NSE-HOLMASTER-2023"),
        // 2023-06-28 - T2 - NSE-HOLMASTER-2023 - Bakri Id, Wednesday.
        (2023, 6, 28, Closed, T2, "NSE-HOLMASTER-2023"),
        // 2023-08-15 - T2 - NSE-HOLMASTER-2023 - Independence Day, Tuesday.
        (2023, 8, 15, Closed, T2, "NSE-HOLMASTER-2023"),
        // 2023-09-19 - T2 - NSE-HOLMASTER-2023 - Ganesh Chaturthi, Tuesday.
        (2023, 9, 19, Closed, T2, "NSE-HOLMASTER-2023"),
        // 2023-10-02 - T2 - NSE-HOLMASTER-2023 - Mahatma Gandhi Jayanti, Monday.
        (2023, 10, 2, Closed, T2, "NSE-HOLMASTER-2023"),
        // 2023-10-24 - T2 - NSE-HOLMASTER-2023 - Dussehra, Tuesday.
        (2023, 10, 24, Closed, T2, "NSE-HOLMASTER-2023"),
        // 2023-11-12 - T1 - NSE-CIRC-2023-139 - Diwali-Laxmi Pujan: the
        // operator's circular 139/2023 (2023-10-27) states the Sunday
        // Muhurat session's complete schedule (identical to 2020's); the row
        // restates it as one replacement day.
        (2023, 11, 12, ReplacementBlocks(&MUHURAT_EVENING_BLOCKS), T1, "NSE-CIRC-2023-139"),
        // 2023-11-14 - T2 - NSE-HOLMASTER-2023 - Diwali-Balipratipada, Tuesday.
        (2023, 11, 14, Closed, T2, "NSE-HOLMASTER-2023"),
        // 2023-11-27 - T2 - NSE-HOLMASTER-2023 - Gurunanak Jayanti, Monday.
        (2023, 11, 27, Closed, T2, "NSE-HOLMASTER-2023"),
        // 2023-12-25 - T2 - NSE-HOLMASTER-2023 - Christmas, Monday.
        (2023, 12, 25, Closed, T2, "NSE-HOLMASTER-2023"),
        // 2024, from the operator's holiday-master T2 feed (CM segment).
        // 2024-01-20 - T1 - NSE-MSD-2024-05 - Full-hours primary-site session.
        (2024, 1, 20, ReplacementBlocks(&FULL_HOURS_WEEKEND_BLOCKS), T1, "NSE-MSD-2024-05"),
        // 2024-01-22 - T1 - NSE-CMTR-60338 - Maharashtra public holiday.
        (2024, 1, 22, Closed, T1, "NSE-CMTR-60338"),
        // 2024-01-26 - T2 - NSE-HOLMASTER-2024 - Republic Day, Friday.
        (2024, 1, 26, Closed, T2, "NSE-HOLMASTER-2024"),
        // 2024-03-02 - T1 - NSE-MSD-2024-08 - Live disaster-recovery session.
        (2024, 3, 2, ReplacementBlocks(&DISASTER_RECOVERY_2024_BLOCKS), T1, "NSE-MSD-2024-08"),
        // 2024-03-08 - T2 - NSE-HOLMASTER-2024 - Mahashivratri, Friday.
        (2024, 3, 8, Closed, T2, "NSE-HOLMASTER-2024"),
        // 2024-03-25 - T2 - NSE-HOLMASTER-2024 - Holi, Monday.
        (2024, 3, 25, Closed, T2, "NSE-HOLMASTER-2024"),
        // 2024-03-29 - T2 - NSE-HOLMASTER-2024 - Good Friday.
        (2024, 3, 29, Closed, T2, "NSE-HOLMASTER-2024"),
        // 2024-04-11 - T2 - NSE-HOLMASTER-2024 - Id-Ul-Fitr (Ramadan Eid), Thursday.
        (2024, 4, 11, Closed, T2, "NSE-HOLMASTER-2024"),
        // 2024-04-17 - T2 - NSE-HOLMASTER-2024 - Shri Ram Navmi, Wednesday.
        (2024, 4, 17, Closed, T2, "NSE-HOLMASTER-2024"),
        // 2024-05-01 - T2 - NSE-HOLMASTER-2024 - Maharashtra Day, Wednesday.
        (2024, 5, 1, Closed, T2, "NSE-HOLMASTER-2024"),
        // 2024-05-18 - T1 - NSE-MSD-2024-40 - Live disaster-recovery session.
        (2024, 5, 18, ReplacementBlocks(&DISASTER_RECOVERY_2024_BLOCKS), T1, "NSE-MSD-2024-40"),
        // 2024-06-17 - T2 - NSE-HOLMASTER-2024 - Bakri Id, Monday.
        (2024, 6, 17, Closed, T2, "NSE-HOLMASTER-2024"),
        // 2024-07-17 - T2 - NSE-HOLMASTER-2024 - Moharram, Wednesday.
        (2024, 7, 17, Closed, T2, "NSE-HOLMASTER-2024"),
        // 2024-08-15 - T2 - NSE-HOLMASTER-2024 - Independence Day, Thursday.
        (2024, 8, 15, Closed, T2, "NSE-HOLMASTER-2024"),
        // 2024-10-02 - T2 - NSE-HOLMASTER-2024 - Mahatma Gandhi Jayanti, Wednesday.
        (2024, 10, 2, Closed, T2, "NSE-HOLMASTER-2024"),
        // 2024-11-01 - T1 - NSE-CIRC-2024-147 - Diwali Laxmi Pujan: the
        // operator's circular 147/2024 (2024-10-19) states the Friday
        // Muhurat session's complete schedule; the row restates it as one
        // replacement day.
        (2024, 11, 1, ReplacementBlocks(&MUHURAT_2024_BLOCKS), T1, "NSE-CIRC-2024-147"),
        // 2024-11-15 - T2 - NSE-HOLMASTER-2024 - Gurunanak Jayanti, Friday.
        (2024, 11, 15, Closed, T2, "NSE-HOLMASTER-2024"),
        // 2024-12-25 - T2 - NSE-HOLMASTER-2024 - Christmas, Wednesday.
        (2024, 12, 25, Closed, T2, "NSE-HOLMASTER-2024"),
        // 2025-02-01 - T1 - NSE-CIRC-2024-172 - Union Budget session.
        (2025, 2, 1, ReplacementBlocks(&FULL_HOURS_WEEKEND_BLOCKS), T1, "NSE-CIRC-2024-172"),
        // 2025-02-26 - T1 - NSE-HOL-2025 - Mahashivratri, Wednesday.
        (2025, 2, 26, Closed, T1, "NSE-HOL-2025"),
        // 2025-03-14 - T1 - NSE-HOL-2025 - Holi, Friday.
        (2025, 3, 14, Closed, T1, "NSE-HOL-2025"),
        // 2025-03-31 - T1 - NSE-HOL-2025 - Eid-ul-Fitr (Ramadan Eid), Monday.
        (2025, 3, 31, Closed, T1, "NSE-HOL-2025"),
        // 2025-04-10 - T1 - NSE-HOL-2025 - Shri Mahavir Jayanti, Thursday.
        (2025, 4, 10, Closed, T1, "NSE-HOL-2025"),
        // 2025-04-14 - T1 - NSE-HOL-2025 - Dr. Babasaheb Ambedkar Jayanti, Monday.
        (2025, 4, 14, Closed, T1, "NSE-HOL-2025"),
        // 2025-04-18 - T1 - NSE-HOL-2025 - Good Friday.
        (2025, 4, 18, Closed, T1, "NSE-HOL-2025"),
        // 2025-05-01 - T1 - NSE-HOL-2025 - Maharashtra Day, Thursday.
        (2025, 5, 1, Closed, T1, "NSE-HOL-2025"),
        // 2025-08-15 - T1 - NSE-HOL-2025 - Independence Day, Friday.
        (2025, 8, 15, Closed, T1, "NSE-HOL-2025"),
        // 2025-08-27 - T1 - NSE-HOL-2025 - Ganesh Chaturthi, Wednesday.
        (2025, 8, 27, Closed, T1, "NSE-HOL-2025"),
        // 2025-10-02 - T1 - NSE-HOL-2025 - Mahatma Gandhi Jayanti / Dussehra,
        // Thursday.
        (2025, 10, 2, Closed, T1, "NSE-HOL-2025"),
        // 2025-10-21 - T1 - NSE-CIRC-2025-124 - Diwali Laxmi Pujan: the
        // operator's circular 124/2025 (2025-09-22) states the day's
        // complete Muhurat schedule; the row restates it as one replacement
        // day (the banner's list row had withheld it pending exactly this
        // circular).
        (2025, 10, 21, ReplacementBlocks(&MUHURAT_2025_BLOCKS), T1, "NSE-CIRC-2025-124"),
        // 2025-10-22 - T1 - NSE-HOL-2025 - Diwali Balipratipada, Wednesday.
        (2025, 10, 22, Closed, T1, "NSE-HOL-2025"),
        // 2025-11-05 - T1 - NSE-HOL-2025 - Prakash Gurpurab Sri Guru Nanak Dev,
        // Wednesday.
        (2025, 11, 5, Closed, T1, "NSE-HOL-2025"),
        // 2025-12-25 - T1 - NSE-HOL-2025 - Christmas, Thursday.
        (2025, 12, 25, Closed, T1, "NSE-HOL-2025"),
        // 2026-01-15 - T2 - NSE-HOLMASTER-2026 - Municipal Corporation
        // Election, Maharashtra, Thursday: a closure the 2025-12-18 banner
        // predates, stated by the operator's own machine channel from its
        // first 2026 capture (2026-02-26) and unchanged through 2026-10-11.
        (2026, 1, 15, Closed, T2, "NSE-HOLMASTER-2026"),
        // 2026-01-26 - T1 - NSE-HOL-2026 - Republic Day, Monday.
        (2026, 1, 26, Closed, T1, "NSE-HOL-2026"),
        // 2026-02-01 - T1 - NSE-CIRC-2026-11 - Union Budget session.
        (2026, 2, 1, ReplacementBlocks(&FULL_HOURS_WEEKEND_BLOCKS), T1, "NSE-CIRC-2026-11"),
        // 2026-03-03 - T1 - NSE-HOL-2026 - Holi, Tuesday.
        (2026, 3, 3, Closed, T1, "NSE-HOL-2026"),
        // 2026-03-26 - T1 - NSE-HOL-2026 - Shri Ram Navami, Thursday.
        (2026, 3, 26, Closed, T1, "NSE-HOL-2026"),
        // 2026-03-31 - T1 - NSE-HOL-2026 - Shri Mahavir Jayanti, Tuesday.
        (2026, 3, 31, Closed, T1, "NSE-HOL-2026"),
        // 2026-04-03 - T1 - NSE-HOL-2026 - Good Friday.
        (2026, 4, 3, Closed, T1, "NSE-HOL-2026"),
        // 2026-04-14 - T1 - NSE-HOL-2026 - Dr. Baba Saheb Ambedkar Jayanti, Tuesday.
        (2026, 4, 14, Closed, T1, "NSE-HOL-2026"),
        // 2026-05-01 - T1 - NSE-HOL-2026 - Maharashtra Day, Friday.
        (2026, 5, 1, Closed, T1, "NSE-HOL-2026"),
        // 2026-05-28 - T1 - NSE-HOL-2026 - Bakri Id, Thursday.
        (2026, 5, 28, Closed, T1, "NSE-HOL-2026"),
        // 2026-06-26 - T1 - NSE-HOL-2026 - Muharram, Friday.
        (2026, 6, 26, Closed, T1, "NSE-HOL-2026"),
        // 2026-09-14 - T1 - NSE-HOL-2026 - Ganesh Chaturthi, Monday.
        (2026, 9, 14, Closed, T1, "NSE-HOL-2026"),
        // 2026-10-02 - T1 - NSE-HOL-2026 - Mahatma Gandhi Jayanti, Friday.
        (2026, 10, 2, Closed, T1, "NSE-HOL-2026"),
        // 2026-10-20 - T1 - NSE-HOL-2026 - Dussehra, Tuesday.
        (2026, 10, 20, Closed, T1, "NSE-HOL-2026"),
        // 2026-11-08 - T1 - NSE-CIRC-2026-149 - Muhurat Trading;
        // complete replacement phases from circular 149/2026.
        (2026, 11, 8, ReplacementBlocks(&MUHURAT_2026_BLOCKS), T1, "NSE-CIRC-2026-149"),
        // 2026-11-10 - T1 - NSE-HOL-2026 - Diwali-Balipratipada, Tuesday.
        (2026, 11, 10, Closed, T1, "NSE-HOL-2026"),
        // 2026-11-24 - T1 - NSE-HOL-2026 - Prakash Gurpurab Sri Guru Nanak Dev,
        // Tuesday.
        (2026, 11, 24, Closed, T1, "NSE-HOL-2026"),
        // 2026-12-25 - T1 - NSE-HOL-2026 - Christmas, Friday.
        (2026, 12, 25, Closed, T1, "NSE-HOL-2026"),
        // 2027-01-26 - T1 - NSE-CMTR-78111 - Republic Day.
        (2027, 1, 26, Closed, T1, "NSE-CMTR-78111"),
        // 2027-03-10 - T1 - NSE-CMTR-78111 - Id-Ul-Fitr.
        (2027, 3, 10, Closed, T1, "NSE-CMTR-78111"),
        // 2027-03-22 - T1 - NSE-CMTR-78111 - Holi.
        (2027, 3, 22, Closed, T1, "NSE-CMTR-78111"),
        // 2027-03-26 - T1 - NSE-CMTR-78111 - Good Friday.
        (2027, 3, 26, Closed, T1, "NSE-CMTR-78111"),
        // 2027-04-14 - T1 - NSE-CMTR-78111 - Ambedkar Jayanti.
        (2027, 4, 14, Closed, T1, "NSE-CMTR-78111"),
        // 2027-04-15 - T1 - NSE-CMTR-78111 - Ram Navami.
        (2027, 4, 15, Closed, T1, "NSE-CMTR-78111"),
        // 2027-04-19 - T1 - NSE-CMTR-78111 - Mahavir Jayanti.
        (2027, 4, 19, Closed, T1, "NSE-CMTR-78111"),
        // 2027-05-17 - T1 - NSE-CMTR-78111 - Bakri Id.
        (2027, 5, 17, Closed, T1, "NSE-CMTR-78111"),
        // 2027-06-16 - T1 - NSE-CMTR-78111 - Muharram.
        (2027, 6, 16, Closed, T1, "NSE-CMTR-78111"),
        // 2027-10-29 - T1 - NSE-CMTR-78111 - Muhurat hours pending.
        (2027, 10, 29, Unsourced, T1, "NSE-CMTR-78111"),
    ],
};
