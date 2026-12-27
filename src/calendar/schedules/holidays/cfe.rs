// SPDX-License-Identifier: MIT-0

//! Cboe Futures Exchange holiday rows shared by the CFE venue and VIX futures.
//! Audited windows cover published holiday spans in 2011, 2012, 2013, 2014,
//! 2015 and 2016, and 2016-12-30 through 2027-12-31.
//!
//! Evidence: [CFE](../../../../../docs/evidence/cfe.md) and
//! [CFE VIX](../../../../../docs/evidence/cfe_vix.md) (LAW-EVIDENCE-FILES).

use super::EvidenceTier::T1;
use super::HolidayKind::{Closed, ReplacementBlocks};
use super::fences::{early_close, late_open};
use super::{HolidayTable, holidays};
use crate::calendar::exceptions::ExceptionBlock;

// Evidence: docs/evidence/cfe.md, docs/evidence/cfe_vix.md
#[rustfmt::skip]
static MOURNING_2025_01_09_BLOCKS: [ExceptionBlock; 1] =
    [ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60)];

// Evidence: docs/evidence/cfe.md, docs/evidence/cfe_vix.md
static THANKSGIVING_2013_FRIDAY_BLOCKS: [ExceptionBlock; 7] = [
    ExceptionBlock::order_entry(-2, 15 * 3_600 + 29 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::extended(-2, 15 * 3_600 + 30 * 60, 16 * 3_600 + 15 * 60),
    ExceptionBlock::order_entry(-2, 16 * 3_600 + 15 * 60, 2 * 3_600),
    ExceptionBlock::extended(-1, 2 * 3_600, 10 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 10 * 3_600 + 30 * 60, 2 * 3_600),
    ExceptionBlock::extended(0, 2 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 12 * 3_600 + 15 * 60),
];

// Evidence: docs/evidence/cfe.md, docs/evidence/cfe_vix.md
static YEAR_END_2013_CHRISTMAS_EVE_BLOCKS: [ExceptionBlock; 5] = [
    ExceptionBlock::order_entry(-1, 15 * 3_600 + 29 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::extended(-1, 15 * 3_600 + 30 * 60, 16 * 3_600 + 15 * 60),
    ExceptionBlock::order_entry(-1, 16 * 3_600 + 15 * 60, 2 * 3_600),
    ExceptionBlock::extended(0, 2 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 12 * 3_600 + 15 * 60),
];

// Evidence: docs/evidence/cfe.md, docs/evidence/cfe_vix.md
static YEAR_END_2013_NEW_YEARS_EVE_BLOCKS: [ExceptionBlock; 5] = [
    ExceptionBlock::order_entry(-1, 15 * 3_600 + 29 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::extended(-1, 15 * 3_600 + 30 * 60, 16 * 3_600 + 15 * 60),
    ExceptionBlock::order_entry(-1, 16 * 3_600 + 15 * 60, 2 * 3_600),
    ExceptionBlock::extended(0, 2 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600 + 15 * 60),
];

// Evidence: docs/evidence/cfe.md, docs/evidence/cfe_vix.md
static PRE_JUNE_2014_MORNING_REOPEN_BLOCKS: [ExceptionBlock; 3] = [
    ExceptionBlock::order_entry(0, 3_600 + 15 * 60, 2 * 3_600),
    ExceptionBlock::extended(0, 2 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600 + 15 * 60),
];

// Evidence: docs/evidence/cfe.md, docs/evidence/cfe_vix.md
static PRE_JUNE_2014_MONDAY_HOLIDAY_BLOCKS: [ExceptionBlock; 5] = [
    ExceptionBlock::order_entry(-1, 3_600 + 15 * 60, 2 * 3_600),
    ExceptionBlock::extended(-1, 2 * 3_600, 10 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 10 * 3_600 + 30 * 60, 2 * 3_600),
    ExceptionBlock::extended(0, 2 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600 + 15 * 60),
];

// Evidence: docs/evidence/cfe.md, docs/evidence/cfe_vix.md
static THANKSGIVING_PRE_MIGRATION_FRIDAY_BLOCKS: [ExceptionBlock; 5] = [
    ExceptionBlock::order_entry(-2, 15 * 3_600 + 29 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::extended(-2, 15 * 3_600 + 30 * 60, 10 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 10 * 3_600 + 30 * 60, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 12 * 3_600 + 15 * 60),
];

// Evidence: docs/evidence/cfe.md, docs/evidence/cfe_vix.md
static THANKSGIVING_2018_2020_FRIDAY_BLOCKS: [ExceptionBlock; 5] = [
    ExceptionBlock::order_entry(-2, 16 * 3_600 + 45 * 60 + 6, 17 * 3_600),
    ExceptionBlock::extended(-2, 17 * 3_600, 10 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 16 * 3_600 + 45 * 60, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 12 * 3_600 + 15 * 60),
];

// Evidence: docs/evidence/cfe.md, docs/evidence/cfe_vix.md
static THANKSGIVING_FRIDAY_BLOCKS: [ExceptionBlock; 5] = [
    ExceptionBlock::order_entry(-2, 16 * 3_600 + 45 * 60 + 6, 17 * 3_600),
    ExceptionBlock::extended(-2, 17 * 3_600, 10 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 16 * 3_600 + 45 * 60 + 6, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 12 * 3_600 + 15 * 60),
];

// Evidence: docs/evidence/cfe.md, docs/evidence/cfe_vix.md
static GOOD_FRIDAY_2015_MONDAY_BLOCKS: [ExceptionBlock; 5] = [
    ExceptionBlock::order_entry(-4, 15 * 3_600 + 29 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::extended(-4, 15 * 3_600 + 30 * 60, 8 * 3_600 + 15 * 60),
    ExceptionBlock::order_entry(-1, 16 * 3_600 + 15 * 60, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600 + 15 * 60),
];

// Evidence: docs/evidence/cfe.md, docs/evidence/cfe_vix.md
static SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS: [ExceptionBlock; 5] = [
    ExceptionBlock::order_entry(-2, 16 * 3_600 + 15 * 60, 17 * 3_600),
    ExceptionBlock::extended(-2, 17 * 3_600, 10 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 10 * 3_600 + 30 * 60, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600 + 15 * 60),
];

// Evidence: docs/evidence/cfe.md, docs/evidence/cfe_vix.md
static PRE_MIGRATION_YEAR_END_REOPEN_BLOCKS: [ExceptionBlock; 3] = [
    ExceptionBlock::order_entry(-1, 16 * 3_600 + 15 * 60, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600 + 15 * 60),
];

// Evidence: docs/evidence/cfe.md, docs/evidence/cfe_vix.md
static INDEPENDENCE_2017_WEDNESDAY_BLOCKS: [ExceptionBlock; 5] = [
    ExceptionBlock::order_entry(-2, 15 * 3_600 + 29 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::extended(-2, 15 * 3_600 + 30 * 60, 10 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 10 * 3_600 + 30 * 60, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600 + 15 * 60),
];

static MEMORIAL_2018_TUESDAY_BLOCKS: [ExceptionBlock; 7] = [
    ExceptionBlock::order_entry(-2, 16 * 3_600 + 3, 17 * 3_600),
    ExceptionBlock::extended(-2, 17 * 3_600, 10 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 16 * 3_600 + 45 * 60, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600 + 15 * 60),
    ExceptionBlock::order_entry(0, 15 * 3_600 + 15 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::extended(0, 15 * 3_600 + 30 * 60, 16 * 3_600),
];

static MEMORIAL_2019_2020_TUESDAY_BLOCKS: [ExceptionBlock; 7] = [
    ExceptionBlock::order_entry(-2, 16 * 3_600 + 6, 17 * 3_600),
    ExceptionBlock::extended(-2, 17 * 3_600, 10 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 16 * 3_600 + 45 * 60, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600 + 15 * 60),
    ExceptionBlock::order_entry(0, 15 * 3_600 + 15 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::extended(0, 15 * 3_600 + 30 * 60, 16 * 3_600),
];

static MEMORIAL_2021_TUESDAY_BLOCKS: [ExceptionBlock; 7] = [
    ExceptionBlock::order_entry(-2, 16 * 3_600 + 6, 17 * 3_600),
    ExceptionBlock::extended(-2, 17 * 3_600, 10 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 16 * 3_600 + 45 * 60 + 6, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600 + 15 * 60),
    ExceptionBlock::order_entry(0, 15 * 3_600 + 15 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::extended(0, 15 * 3_600 + 30 * 60, 16 * 3_600),
];

static BEFORE_CURB_MIDWEEK_HOLIDAY_BLOCKS: [ExceptionBlock; 7] = [
    ExceptionBlock::order_entry(-2, 16 * 3_600 + 45 * 60 + 3, 17 * 3_600),
    ExceptionBlock::extended(-2, 17 * 3_600, 10 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 16 * 3_600 + 45 * 60, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600 + 15 * 60),
    ExceptionBlock::order_entry(0, 15 * 3_600 + 15 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::extended(0, 15 * 3_600 + 30 * 60, 16 * 3_600),
];

static INDEPENDENCE_DAY_2020_BLOCKS: [ExceptionBlock; 7] = [
    ExceptionBlock::order_entry(-4, 16 * 3_600 + 45 * 60 + 3, 17 * 3_600),
    ExceptionBlock::extended(-4, 17 * 3_600, 10 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 16 * 3_600, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600 + 15 * 60),
    ExceptionBlock::order_entry(0, 15 * 3_600 + 15 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::extended(0, 15 * 3_600 + 30 * 60, 16 * 3_600),
];

static GOOD_FRIDAY_2021_BLOCKS: [ExceptionBlock; 7] = [
    ExceptionBlock::order_entry(-4, 16 * 3_600 + 45 * 60 + 3, 17 * 3_600),
    ExceptionBlock::extended(-4, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 16 * 3_600, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600 + 15 * 60),
    ExceptionBlock::order_entry(0, 15 * 3_600 + 15 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::extended(0, 15 * 3_600 + 30 * 60, 16 * 3_600),
];

// Evidence: docs/evidence/cfe.md, Rule 1202 and the 2027 annual schedule.
static MONDAY_HOLIDAY_TUESDAY_BLOCKS: [ExceptionBlock; 6] = [
    ExceptionBlock::order_entry(-2, 16 * 3_600 + 6, 17 * 3_600),
    ExceptionBlock::extended(-2, 17 * 3_600, 10 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 16 * 3_600 + 45 * 60 + 6, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600),
    ExceptionBlock::extended(0, 15 * 3_600, 16 * 3_600),
];

static MIDWEEK_HOLIDAY_NEXT_DAY_BLOCKS: [ExceptionBlock; 6] = [
    ExceptionBlock::order_entry(-2, 16 * 3_600 + 45 * 60 + 6, 17 * 3_600),
    ExceptionBlock::extended(-2, 17 * 3_600, 10 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 16 * 3_600 + 45 * 60 + 6, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600),
    ExceptionBlock::extended(0, 15 * 3_600, 16 * 3_600),
];

static FRIDAY_HOLIDAY_MONDAY_BLOCKS: [ExceptionBlock; 6] = [
    ExceptionBlock::order_entry(-4, 16 * 3_600 + 45 * 60 + 6, 17 * 3_600),
    ExceptionBlock::extended(-4, 17 * 3_600, 10 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 16 * 3_600 + 6, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600),
    ExceptionBlock::extended(0, 15 * 3_600, 16 * 3_600),
];

static GOOD_FRIDAY_MONDAY_BLOCKS: [ExceptionBlock; 6] = [
    ExceptionBlock::order_entry(-4, 16 * 3_600 + 45 * 60 + 6, 17 * 3_600),
    ExceptionBlock::extended(-4, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 16 * 3_600 + 6, 17 * 3_600),
    ExceptionBlock::extended(-1, 17 * 3_600, 8 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600 + 30 * 60, 15 * 3_600),
    ExceptionBlock::extended(0, 15 * 3_600, 16 * 3_600),
];

// Evidence: docs/evidence/cfe.md, docs/evidence/cfe_vix.md
pub(crate) static TABLE: &HolidayTable = holidays! {
    coverage: [
        (2011, 11, 23) ..= (2011, 11, 25),
        (2012, 7, 3) ..= (2012, 7, 4),
        (2012, 10, 29) ..= (2012, 10, 31),
        (2012, 11, 21) ..= (2012, 11, 23),
        (2012, 12, 24) ..= (2012, 12, 25),
        (2012, 12, 31) ..= (2013, 1, 1),
        (2013, 7, 3) ..= (2013, 7, 4),
        (2013, 11, 27) ..= (2013, 11, 29),
        (2013, 12, 23) ..= (2013, 12, 26),
        (2013, 12, 30) ..= (2014, 1, 2),
        (2014, 1, 20) ..= (2014, 1, 21),
        (2014, 2, 17) ..= (2014, 2, 18),
        (2014, 4, 17) ..= (2014, 4, 21),
        (2014, 5, 26) ..= (2014, 5, 27),
        (2014, 7, 3) ..= (2014, 7, 4),
        (2014, 8, 31) ..= (2014, 9, 2),
        (2014, 11, 26) ..= (2014, 11, 28),
        (2014, 12, 24) ..= (2015, 1, 2),
        (2015, 1, 18) ..= (2015, 1, 20),
        (2015, 2, 15) ..= (2016, 1, 20),
        (2016, 2, 14) ..= (2016, 2, 16),
        (2016, 3, 24) ..= (2016, 3, 28),
        (2016, 5, 29) ..= (2016, 5, 31),
        (2016, 7, 3) ..= (2016, 7, 5),
        (2016, 9, 4) ..= (2016, 9, 6),
        (2016, 11, 24) ..= (2016, 11, 25),
        (2016, 12, 23) ..= (2016, 12, 27),
        (2016, 12, 30) ..= (2027, 12, 31),
    ],
    rows: [
        // 2011-11-24 - T1 - CFE-IC11-69 - Thanksgiving.
        (2011, 11, 24, Closed, T1, "CFE-IC11-69"),
        // 2011-11-25 - T1 - CFE-IC11-69 - 12:15 CT VX close.
        (2011, 11, 25, early_close(12 * 3_600 + 15 * 60), T1, "CFE-IC11-69"),
        // 2012-07-03 - T1 - CFE-IC12-45 - 12:15 CT VX close.
        (2012, 7, 3, early_close(12 * 3_600 + 15 * 60), T1, "CFE-IC12-45"),
        // 2012-07-04 - T1 - CFE-IC12-45 - Independence Day.
        (2012, 7, 4, Closed, T1, "CFE-IC12-45"),
        // 2012-10-29 - T1 - CFE-IC12-062 - Rule 418 closure.
        (2012, 10, 29, Closed, T1, "CFE-IC12-062"),
        // 2012-10-30 - T1 - CFE-IC12-063 - Rule 418 closure continued.
        (2012, 10, 30, Closed, T1, "CFE-IC12-063"),
        // 2012-11-22 - T1 - CFE-IC12-067 - Thanksgiving.
        (2012, 11, 22, Closed, T1, "CFE-IC12-067"),
        // 2012-11-23 - T1 - CFE-IC12-067 - 12:15 CT VX close.
        (2012, 11, 23, early_close(12 * 3_600 + 15 * 60), T1, "CFE-IC12-067"),
        // 2012-12-24 - T1 - CFE-IC12-075 - 12:15 CT VX close.
        (2012, 12, 24, early_close(12 * 3_600 + 15 * 60), T1, "CFE-IC12-075"),
        // 2012-12-25 - T1 - CFE-IC12-075 - Christmas.
        (2012, 12, 25, Closed, T1, "CFE-IC12-075"),
        // 2013-01-01 - T1 - CFE-IC12-075 - New Year’s Day.
        (2013, 1, 1, Closed, T1, "CFE-IC12-075"),
        // 2013-07-03 - T1 - CFE-IC13-023 - 12:15 CT VX close.
        (2013, 7, 3, early_close(12 * 3_600 + 15 * 60), T1, "CFE-IC13-023"),
        // 2013-07-04 - T1 - CFE-IC13-023 - Independence Day.
        (2013, 7, 4, Closed, T1, "CFE-IC13-023"),
        // 2013-11-28 - T1 - CFE-IC13-048 - Thanksgiving belongs to Friday.
        (2013, 11, 28, Closed, T1, "CFE-IC13-048"),
        // 2013-11-29 - T1 - CFE-IC13-048 - Two holiday halts and 12:15 CT close.
        (2013, 11, 29, ReplacementBlocks(&THANKSGIVING_2013_FRIDAY_BLOCKS), T1, "CFE-IC13-048"),
        // 2013-12-24 - T1 - CFE-IC13-053 - Published halt and 12:15 CT close.
        (2013, 12, 24, ReplacementBlocks(&YEAR_END_2013_CHRISTMAS_EVE_BLOCKS), T1, "CFE-IC13-053"),
        // 2013-12-25 - T1 - CFE-IC13-053 - Christmas.
        (2013, 12, 25, Closed, T1, "CFE-IC13-053"),
        // 2013-12-26 - T1 - CFE-IC13-053 - 01:15 order entry and 02:00 CT reopen.
        (2013, 12, 26, ReplacementBlocks(&PRE_JUNE_2014_MORNING_REOPEN_BLOCKS), T1, "CFE-IC13-053"),
        // 2013-12-31 - T1 - CFE-IC13-053 - Published halt and 15:15 CT close.
        (2013, 12, 31, ReplacementBlocks(&YEAR_END_2013_NEW_YEARS_EVE_BLOCKS), T1, "CFE-IC13-053"),
        // 2014-01-01 - T1 - CFE-IC13-053 - New Year’s Day.
        (2014, 1, 1, Closed, T1, "CFE-IC13-053"),
        // 2014-01-02 - T1 - CFE-IC13-053 - 01:15 order entry and 02:00 CT reopen.
        (2014, 1, 2, ReplacementBlocks(&PRE_JUNE_2014_MORNING_REOPEN_BLOCKS), T1, "CFE-IC13-053"),
        // 2014-01-20 - T1 - CFE-IC14-003 - MLK Day belongs to Tuesday.
        (2014, 1, 20, Closed, T1, "CFE-IC14-003"),
        // 2014-01-21 - T1 - CFE-IC14-003 - MLK Day matching and queues clear Tuesday.
        (2014, 1, 21, ReplacementBlocks(&PRE_JUNE_2014_MONDAY_HOLIDAY_BLOCKS), T1, "CFE-IC14-003"),
        // 2014-02-17 - T1 - CFE-IC14-010 - Presidents’ Day belongs to Tuesday.
        (2014, 2, 17, Closed, T1, "CFE-IC14-010"),
        // 2014-02-18 - T1 - CFE-IC14-010 - Presidents’ Day matching and queues clear Tuesday.
        (2014, 2, 18, ReplacementBlocks(&PRE_JUNE_2014_MONDAY_HOLIDAY_BLOCKS), T1, "CFE-IC14-010"),
        // 2014-04-18 - T1 - CFE-IC14-025 - Good Friday.
        (2014, 4, 18, Closed, T1, "CFE-IC14-025"),
        // 2014-04-21 - T1 - CFE-IC14-025 - Monday morning reopen after Good Friday.
        (2014, 4, 21, ReplacementBlocks(&PRE_JUNE_2014_MORNING_REOPEN_BLOCKS), T1, "CFE-IC14-025"),
        // 2014-05-26 - T1 - CFE-IC14-029 - Memorial Day belongs to Tuesday.
        (2014, 5, 26, Closed, T1, "CFE-IC14-029"),
        // 2014-05-27 - T1 - CFE-IC14-029 - Memorial Day matching and queues clear Tuesday.
        (2014, 5, 27, ReplacementBlocks(&PRE_JUNE_2014_MONDAY_HOLIDAY_BLOCKS), T1, "CFE-IC14-029"),
        // 2014-07-03 - T1 - CFE-IC14-037 - 12:15 CT VX close.
        (2014, 7, 3, early_close(12 * 3_600 + 15 * 60), T1, "CFE-IC14-037"),
        // 2014-07-04 - T1 - CFE-IC14-037 - Independence Day.
        (2014, 7, 4, Closed, T1, "CFE-IC14-037"),
        // 2014-09-01 - T1 - CFE-IC14-046 - Labor Day belongs to Tuesday.
        (2014, 9, 1, Closed, T1, "CFE-IC14-046"),
        // 2014-09-02 - T1 - CFE-IC14-046 - Labor Day matching and queues clear Tuesday.
        (2014, 9, 2, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CFE-IC14-046"),
        // 2014-11-27 - T1 - CFE-IC14-065 - Thanksgiving belongs to Friday.
        (2014, 11, 27, Closed, T1, "CFE-IC14-065"),
        // 2014-11-28 - T1 - CFE-IC14-065 - Thanksgiving matching and queues clear Friday.
        (2014, 11, 28, ReplacementBlocks(&THANKSGIVING_PRE_MIGRATION_FRIDAY_BLOCKS), T1, "CFE-IC14-065"),
        // 2014-12-24 - T1 - CFE-IC14-074 - 12:15 CT VX close.
        (2014, 12, 24, early_close(12 * 3_600 + 15 * 60), T1, "CFE-IC14-074"),
        // 2014-12-25 - T1 - CFE-IC14-074 - Christmas.
        (2014, 12, 25, Closed, T1, "CFE-IC14-074"),
        // 2014-12-26 - T1 - CFE-IC14-074 - 16:15 CT order entry and 17:00 reopen.
        (2014, 12, 26, ReplacementBlocks(&PRE_MIGRATION_YEAR_END_REOPEN_BLOCKS), T1, "CFE-IC14-074"),
        // 2015-01-01 - T1 - CFE-IC14-075 - New Year’s Day.
        (2015, 1, 1, Closed, T1, "CFE-IC14-075"),
        // 2015-01-02 - T1 - CFE-IC14-075 - 16:15 CT order entry and 17:00 reopen.
        (2015, 1, 2, ReplacementBlocks(&PRE_MIGRATION_YEAR_END_REOPEN_BLOCKS), T1, "CFE-IC14-075"),
        // 2015-01-19 - T1 - CFE-IC15-001 - No separate MLK Day trade date.
        (2015, 1, 19, Closed, T1, "CFE-IC15-001"),
        // 2015-01-20 - T1 - CFE-IC15-001 - Next business day and its order-entry phases.
        (2015, 1, 20, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CFE-IC15-001"),
        // 2015-02-16 - T1 - CFE-IC15-004 - No separate Presidents' Day trade date.
        (2015, 2, 16, Closed, T1, "CFE-IC15-004"),
        // 2015-02-17 - T1 - CFE-IC15-004 - Next business day and its order-entry phases.
        (2015, 2, 17, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CFE-IC15-004"),
        // 2015-04-03 - T1 - CFE-IC15-011 - No separate Good Friday trade date.
        (2015, 4, 3, Closed, T1, "CFE-IC15-011"),
        // 2015-04-06 - T1 - CFE-IC15-011 - Good Friday VX and Monday sessions.
        (2015, 4, 6, ReplacementBlocks(&GOOD_FRIDAY_2015_MONDAY_BLOCKS), T1, "CFE-IC15-011"),
        // 2015-05-25 - T1 - CFE-IC15-023 - No separate holiday trade date.
        (2015, 5, 25, Closed, T1, "CFE-IC15-023"),
        // 2015-05-26 - T1 - CFE-IC15-023 - Both ETH legs and accepted order entry.
        (2015, 5, 26, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CFE-IC15-023"),
        // 2015-07-03 - T1 - CFE-IC15-028 - Independence Day observed Friday:
        // the circular states CFE closed for trading in all products, the
        // Thursday close 3:15 p.m., and a normal Sunday 17:00 reopen.
        (2015, 7, 3, Closed, T1, "CFE-IC15-028"),
        // 2015-09-07 - T1 - CFE-IC15-039 - No separate holiday trade date.
        (2015, 9, 7, Closed, T1, "CFE-IC15-039"),
        // 2015-09-08 - T1 - CFE-IC15-039 - Both ETH legs and accepted order entry.
        (2015, 9, 8, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CFE-IC15-039"),
        // 2015-11-26 - T1 - CBOE-CFEIC15-053 - No Thursday trade date.
        (2015, 11, 26, Closed, T1, "CBOE-CFEIC15-053"),
        // 2015-11-27 - T1 - CBOE-CFEIC15-053 - Both extended legs and the shortened Friday regular session.
        (2015, 11, 27, ReplacementBlocks(&THANKSGIVING_PRE_MIGRATION_FRIDAY_BLOCKS), T1, "CBOE-CFEIC15-053"),
        // 2015-12-24 - T1 - CBOE-PR-2015-CHRISTMAS-NEW-YEAR - Christmas Eve:
        // the release closes VX at 12:15 p.m. CT and holds VX/VXT closed
        // until 5:00 p.m. CT on Sunday 12/27.
        (2015, 12, 24, early_close(12 * 3_600 + 15 * 60), T1, "CBOE-PR-2015-CHRISTMAS-NEW-YEAR"),
        // 2015-12-25 - T1 - CBOE-PR-2015-CHRISTMAS-NEW-YEAR - Christmas Day:
        // no holiday-day session; trading resumed 5:00 p.m. CT on Sunday
        // 12/27 for business day 12/28, so the trade date is deleted with its
        // prior-evening wrap.
        (2015, 12, 25, Closed, T1, "CBOE-PR-2015-CHRISTMAS-NEW-YEAR"),
        // 2016-01-01 - T1 - CBOE-PR-2015-CHRISTMAS-NEW-YEAR - New Year's Day:
        // no holiday-day session; the release deletes the wrap (`closed from
        // 3:15 p.m. CT on Thursday, 12/31 until 5:00 p.m. CT on Sunday, 1/3`).
        (2016, 1, 1, Closed, T1, "CBOE-PR-2015-CHRISTMAS-NEW-YEAR"),
        // 2016-01-18 - T1 - CFE-IC16-001 - No separate MLK Day trade date.
        (2016, 1, 18, Closed, T1, "CFE-IC16-001"),
        // 2016-01-19 - T1 - CFE-IC16-001 - Next business day and its order-entry phases.
        (2016, 1, 19, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CFE-IC16-001"),
        // 2016-02-15 - T1 - CFE-IC16-005 - No separate Presidents' Day trade date.
        (2016, 2, 15, Closed, T1, "CFE-IC16-005"),
        // 2016-02-16 - T1 - CFE-IC16-005 - Next business day and its order-entry phases.
        (2016, 2, 16, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CFE-IC16-005"),
        // 2016-03-25 - T1 - CFE-IC16-008 - Good Friday closure.
        (2016, 3, 25, Closed, T1, "CFE-IC16-008"),
        // 2016-05-30 - T1 - CFE-IC16-018 - No separate Memorial Day trade date.
        (2016, 5, 30, Closed, T1, "CFE-IC16-018"),
        // 2016-05-31 - T1 - CFE-IC16-018 - Next business day and its order-entry phases.
        (2016, 5, 31, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CFE-IC16-018"),
        // 2016-07-04 - T1 - CFE-IC16-022 - No separate Independence Day trade date.
        (2016, 7, 4, Closed, T1, "CFE-IC16-022"),
        // 2016-07-05 - T1 - CFE-IC16-022 - Next business day and its order-entry phases.
        (2016, 7, 5, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CFE-IC16-022"),
        // 2016-09-05 - T1 - CFE-IC16-029 - No separate Labor Day trade date.
        (2016, 9, 5, Closed, T1, "CFE-IC16-029"),
        // 2016-09-06 - T1 - CFE-IC16-029 - Next business day and its order-entry phases.
        (2016, 9, 6, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CFE-IC16-029"),
        // 2016-11-24 - T1 - CBOE-CFEIC16-041 - No Thursday trade date.
        (2016, 11, 24, Closed, T1, "CBOE-CFEIC16-041"),
        // 2016-11-25 - T1 - CBOE-CFEIC16-041 - Both extended legs and the shortened Friday regular session.
        (2016, 11, 25, ReplacementBlocks(&THANKSGIVING_PRE_MIGRATION_FRIDAY_BLOCKS), T1, "CBOE-CFEIC16-041"),
        // 2016-12-26 - T1 - CFE-IC16-043 - Observed Christmas has no Monday trade date.
        (2016, 12, 26, Closed, T1, "CFE-IC16-043"),
        // 2016-12-27 - T1 - CFE-IC16-043 - Next business day and its order-entry phases.
        (2016, 12, 27, ReplacementBlocks(&PRE_MIGRATION_YEAR_END_REOPEN_BLOCKS), T1, "CFE-IC16-043"),
        // 2017-01-02 - T1 - CFE-IC16-045 - Observed New Year has no Monday trade date.
        (2017, 1, 2, Closed, T1, "CFE-IC16-045"),
        // 2017-01-03 - T1 - CFE-IC16-045 - Next business day and its order-entry phases.
        (2017, 1, 3, ReplacementBlocks(&PRE_MIGRATION_YEAR_END_REOPEN_BLOCKS), T1, "CFE-IC16-045"),
        // 2017-01-16 - T1 - CFE-IC17-001 - No separate MLK Day trade date.
        (2017, 1, 16, Closed, T1, "CFE-IC17-001"),
        // 2017-01-17 - T1 - CFE-IC17-001 - Next business day and its order-entry phases.
        (2017, 1, 17, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CFE-IC17-001"),
        // 2017-02-20 - T1 - CFE-IC17-004 - No separate Presidents' Day trade date.
        (2017, 2, 20, Closed, T1, "CFE-IC17-004"),
        // 2017-02-21 - T1 - CFE-IC17-004 - Next business day and its order-entry phases.
        (2017, 2, 21, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CFE-IC17-004"),
        // 2017-04-14 - T1 - cfe-holiday-calendar @2017-04-10T21:04:29Z - Good
        // Friday: the Friday-holiday chart prints Extended `None` and Regular
        // `None`, so the day is deleted outright.
        (2017, 4, 14, Closed, T1, "cfe-holiday-calendar @2017-04-10T21:04:29Z"),
        // 2017-05-29 - T1 - CBOE-CFEIC17-020 - No Memorial Day trade date.
        (2017, 5, 29, Closed, T1, "CBOE-CFEIC17-020"),
        // 2017-05-30 - T1 - CBOE-CFEIC17-020 - Holiday ETH and Tuesday session.
        (2017, 5, 30, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CBOE-CFEIC17-020"),
        // 2017-07-03 - T1 - CFE-IC17-022 - Independence Day eve: `Trading in
        // all CFE products will close at 12:15 p.m. on Monday, July 3, 2017`
        // (recovered 2026-10-10 UTC from Common Crawl CC-MAIN-2017-34; the
        // rules page's `typically close at 12:15` default is this year's
        // controlling statement).
        (2017, 7, 3, early_close(12 * 3_600 + 15 * 60), T1, "CFE-IC17-022"),
        // 2017-07-04 - T1 - CFE-IC17-022 - No separate holiday trade date.
        (2017, 7, 4, Closed, T1, "CFE-IC17-022"),
        // 2017-07-05 - T1 - CFE-IC17-022 - Both ETH legs and accepted order entry.
        (2017, 7, 5, ReplacementBlocks(&INDEPENDENCE_2017_WEDNESDAY_BLOCKS), T1, "CFE-IC17-022"),
        // 2017-09-04 - T1 - CBOE-CFEIC17-030 - No separate Labor Day trade date.
        (2017, 9, 4, Closed, T1, "CBOE-CFEIC17-030"),
        // 2017-09-05 - T1 - CBOE-CFEIC17-030 - Both ETH legs and accepted order entry.
        (2017, 9, 5, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CBOE-CFEIC17-030"),
        // 2017-11-23 - T1 - CBOE-CFEIC17-045 - No Thursday trade date.
        (2017, 11, 23, Closed, T1, "CBOE-CFEIC17-045"),
        // 2017-11-24 - T1 - CBOE-CFEIC17-045 - Both extended legs and the shortened Friday regular session.
        (2017, 11, 24, ReplacementBlocks(&THANKSGIVING_PRE_MIGRATION_FRIDAY_BLOCKS), T1, "CBOE-CFEIC17-045"),
        // 2017-12-25 - T1 - cfe-holiday-calendar @2017-11-13T01:40:35Z -
        // Christmas on a Monday: the Monday-Thursday chart prints no
        // holiday-day session and a 5:00 p.m. reopen on the holiday itself.
        (2017, 12, 25, Closed, T1, "cfe-holiday-calendar @2017-11-13T01:40:35Z"),
        // 2017-12-26 - T1 - cfe-holiday-calendar @2017-11-13T01:40:35Z - the
        // chart's day-after column prints Extended `5:00 p.m. (on holiday) to
        // 8:30 a.m. (day after holiday)`, so the day's first open moves from
        // 15:30 CT to 17:00 CT on the holiday.
        (2017, 12, 26, late_open(17 * 3_600), T1, "cfe-holiday-calendar @2017-11-13T01:40:35Z"),
        // 2018-01-01 - T1 - cfe-holiday-calendar @2017-12-29T07:06:24Z - New
        // Year's Day on a Monday: the Monday-Thursday chart prints no
        // holiday-day session; the 2018 calendar names the date.
        (2018, 1, 1, Closed, T1, "cfe-holiday-calendar @2017-12-29T07:06:24Z"),
        // 2018-01-02 - T1 - cfe-holiday-calendar @2017-12-29T07:06:24Z - the
        // chart's day-after column prints Extended `5:00 p.m. (on holiday) to
        // 8:30 a.m. (day after holiday)`, so the day's first open moves from
        // 15:30 CT to 17:00 CT on the holiday.
        (2018, 1, 2, late_open(17 * 3_600), T1, "cfe-holiday-calendar @2017-12-29T07:06:24Z"),
        // 2018-01-15 - T1 - CBOE-SU-2018-MLK - no separate holiday trade date.
        (2018, 1, 15, Closed, T1, "CBOE-SU-2018-MLK"),
        // 2018-01-16 - T1 - CBOE-SU-2018-MLK - both extended legs share this trade date.
        (2018, 1, 16, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CBOE-SU-2018-MLK"),
        // 2018-02-19 - T1 - CBOE-SU-2018-PRESIDENTS - no separate holiday trade date.
        (2018, 2, 19, Closed, T1, "CBOE-SU-2018-PRESIDENTS"),
        // 2018-02-20 - T1 - CBOE-SU-2018-PRESIDENTS - both extended legs share this trade date.
        (2018, 2, 20, ReplacementBlocks(&SUNDAY_HOLIDAY_PRE_MIGRATION_BLOCKS), T1, "CBOE-SU-2018-PRESIDENTS"),
        // 2018-03-30 - T1 - CBOE-SU-2018-GOOD-FRIDAY - Good Friday: the notice
        // states trading will be closed for all CFE products.
        (2018, 3, 30, Closed, T1, "CBOE-SU-2018-GOOD-FRIDAY"),
        // 2018-05-28 - T1 - CBOE-SU-2018-MEMORIAL - No Memorial Day trade date.
        (2018, 5, 28, Closed, T1, "CBOE-SU-2018-MEMORIAL"),
        // 2018-05-29 - T1 - CBOE-SU-2018-MEMORIAL - Holiday ETH and Tuesday session.
        (2018, 5, 29, ReplacementBlocks(&MEMORIAL_2018_TUESDAY_BLOCKS), T1, "CBOE-SU-2018-MEMORIAL"),
        // 2018-07-04 - T1 - CBOE-SU-2018-INDEPENDENCE - no separate holiday trade date.
        (2018, 7, 4, Closed, T1, "CBOE-SU-2018-INDEPENDENCE"),
        // 2018-07-05 - T1 - CBOE-SU-2018-INDEPENDENCE - both extended legs share this trade date.
        (2018, 7, 5, ReplacementBlocks(&BEFORE_CURB_MIDWEEK_HOLIDAY_BLOCKS), T1, "CBOE-SU-2018-INDEPENDENCE"),
        // 2018-09-03 - T1 - CBOE-SU-2018-LABOR - no separate holiday trade date.
        (2018, 9, 3, Closed, T1, "CBOE-SU-2018-LABOR"),
        // 2018-09-04 - T1 - CBOE-SU-2018-LABOR - both extended legs share this trade date.
        (2018, 9, 4, ReplacementBlocks(&MEMORIAL_2019_2020_TUESDAY_BLOCKS), T1, "CBOE-SU-2018-LABOR"),
        // 2018-11-22 - T1 - CBOE-SU-2018-THANKSGIVING - No Thursday trade date.
        (2018, 11, 22, Closed, T1, "CBOE-SU-2018-THANKSGIVING"),
        // 2018-11-23 - T1 - CBOE-SU-2018-THANKSGIVING - Both extended legs and the shortened Friday regular session.
        (2018, 11, 23, ReplacementBlocks(&THANKSGIVING_2018_2020_FRIDAY_BLOCKS), T1, "CBOE-SU-2018-THANKSGIVING"),
        // 2018-12-24 - T1 - CBOE-SU-2018-CHRISTMAS - Christmas Eve: the notice
        // states trading in all CFE products will close at 12:15 p.m.
        (2018, 12, 24, early_close(12 * 3_600 + 15 * 60), T1, "CBOE-SU-2018-CHRISTMAS"),
        // 2018-12-25 - T1 - CBOE-SU-2018-CHRISTMAS - Christmas Day: the notice
        // states the reopen at 5:00 p.m. on the holiday itself, so no session
        // belongs to the day.
        (2018, 12, 25, Closed, T1, "CBOE-SU-2018-CHRISTMAS"),
        // 2019-01-01 - T1 - CBOE-SU-2019-NEW-YEAR - New Year's Day: the notice
        // states the reopen at 5:00 p.m. on the holiday itself and normal hours
        // Monday 2018-12-31.
        (2019, 1, 1, Closed, T1, "CBOE-SU-2019-NEW-YEAR"),
        // 2019-01-21 - T1 - CBOE-SU-2019-MLK - no separate holiday trade date.
        (2019, 1, 21, Closed, T1, "CBOE-SU-2019-MLK"),
        // 2019-01-22 - T1 - CBOE-SU-2019-MLK - both extended legs share this trade date.
        (2019, 1, 22, ReplacementBlocks(&MEMORIAL_2019_2020_TUESDAY_BLOCKS), T1, "CBOE-SU-2019-MLK"),
        // 2019-02-18 - T1 - CBOE-SU-2019-PRESIDENTS - no separate holiday trade date.
        (2019, 2, 18, Closed, T1, "CBOE-SU-2019-PRESIDENTS"),
        // 2019-02-19 - T1 - CBOE-SU-2019-PRESIDENTS - both extended legs share this trade date.
        (2019, 2, 19, ReplacementBlocks(&MEMORIAL_2019_2020_TUESDAY_BLOCKS), T1, "CBOE-SU-2019-PRESIDENTS"),
        // 2019-04-19 - T1 - CBOE-SU-2019-GOOD-FRIDAY - Good Friday: the notice
        // states trading will be closed for all CFE products.
        (2019, 4, 19, Closed, T1, "CBOE-SU-2019-GOOD-FRIDAY"),
        // 2019-05-27 - T1 - CBOE-SU-2019-MEMORIAL - No Memorial Day trade date.
        (2019, 5, 27, Closed, T1, "CBOE-SU-2019-MEMORIAL"),
        // 2019-05-28 - T1 - CBOE-SU-2019-MEMORIAL - Holiday ETH and Tuesday session.
        (2019, 5, 28, ReplacementBlocks(&MEMORIAL_2019_2020_TUESDAY_BLOCKS), T1, "CBOE-SU-2019-MEMORIAL"),
        // 2019-07-03 - T1 - CBOE-SU-2019-INDEPENDENCE - the eve before the
        // Thursday holiday: the notice states the 12:15 p.m. close outright.
        (2019, 7, 3, early_close(12 * 3_600 + 15 * 60), T1, "CBOE-SU-2019-INDEPENDENCE"),
        // 2019-07-04 - T1 - CBOE-SU-2019-INDEPENDENCE - no separate holiday trade date.
        (2019, 7, 4, Closed, T1, "CBOE-SU-2019-INDEPENDENCE"),
        // 2019-07-05 - T1 - CBOE-SU-2019-INDEPENDENCE - both extended legs share this trade date.
        (2019, 7, 5, ReplacementBlocks(&BEFORE_CURB_MIDWEEK_HOLIDAY_BLOCKS), T1, "CBOE-SU-2019-INDEPENDENCE"),
        // 2019-09-02 - T1 - CBOE-SU-2019-LABOR - no separate holiday trade date.
        (2019, 9, 2, Closed, T1, "CBOE-SU-2019-LABOR"),
        // 2019-09-03 - T1 - CBOE-SU-2019-LABOR - both extended legs share this trade date.
        (2019, 9, 3, ReplacementBlocks(&MEMORIAL_2019_2020_TUESDAY_BLOCKS), T1, "CBOE-SU-2019-LABOR"),
        // 2019-11-28 - T1 - CBOE-SU-2019-THANKSGIVING - No Thursday trade date.
        (2019, 11, 28, Closed, T1, "CBOE-SU-2019-THANKSGIVING"),
        // 2019-11-29 - T1 - CBOE-SU-2019-THANKSGIVING - Both extended legs and the shortened Friday regular session.
        (2019, 11, 29, ReplacementBlocks(&THANKSGIVING_2018_2020_FRIDAY_BLOCKS), T1, "CBOE-SU-2019-THANKSGIVING"),
        // 2019-12-24 - T1 - CBOE-SU-2019-CHRISTMAS - Christmas Eve: the
        // notice's per-product table closes VX at 12:15 p.m.
        (2019, 12, 24, early_close(12 * 3_600 + 15 * 60), T1, "CBOE-SU-2019-CHRISTMAS"),
        // 2019-12-25 - T1 - CBOE-SU-2019-CHRISTMAS - Christmas Day: the notice
        // states the reopen at 5:00 p.m. on the holiday itself.
        (2019, 12, 25, Closed, T1, "CBOE-SU-2019-CHRISTMAS"),
        // 2020-01-01 - T1 - CBOE-SU-2020-NEW-YEAR - New Year's Day: the notice
        // states normal hours Tuesday 2019-12-31 and the 5:00 p.m. reopen on
        // the holiday itself.
        (2020, 1, 1, Closed, T1, "CBOE-SU-2020-NEW-YEAR"),
        // 2020-01-20 - T1 - CBOE-SU-2020-MLK - no separate holiday trade date.
        (2020, 1, 20, Closed, T1, "CBOE-SU-2020-MLK"),
        // 2020-01-21 - T1 - CBOE-SU-2020-MLK - both extended legs share this trade date.
        (2020, 1, 21, ReplacementBlocks(&MEMORIAL_2019_2020_TUESDAY_BLOCKS), T1, "CBOE-SU-2020-MLK"),
        // 2020-02-17 - T1 - CBOE-SU-2020-PRESIDENTS - no separate holiday trade date.
        (2020, 2, 17, Closed, T1, "CBOE-SU-2020-PRESIDENTS"),
        // 2020-02-18 - T1 - CBOE-SU-2020-PRESIDENTS - both extended legs share this trade date.
        (2020, 2, 18, ReplacementBlocks(&MEMORIAL_2019_2020_TUESDAY_BLOCKS), T1, "CBOE-SU-2020-PRESIDENTS"),
        // 2020-04-10 - T1 - CBOE-SU-2020-GOOD-FRIDAY - Good Friday: the notice
        // states trading will be closed for all CFE products.
        (2020, 4, 10, Closed, T1, "CBOE-SU-2020-GOOD-FRIDAY"),
        // 2020-05-25 - T1 - CBOE-SU-2020-MEMORIAL - No Memorial Day trade date.
        (2020, 5, 25, Closed, T1, "CBOE-SU-2020-MEMORIAL"),
        // 2020-05-26 - T1 - CBOE-SU-2020-MEMORIAL - Holiday ETH and Tuesday session.
        (2020, 5, 26, ReplacementBlocks(&MEMORIAL_2019_2020_TUESDAY_BLOCKS), T1, "CBOE-SU-2020-MEMORIAL"),
        // 2020-07-03 - T1 - CBOE-SU-2020-INDEPENDENCE - no separate holiday trade date.
        (2020, 7, 3, Closed, T1, "CBOE-SU-2020-INDEPENDENCE"),
        // 2020-07-06 - T1 - CBOE-SU-2020-INDEPENDENCE - both extended legs share this trade date.
        (2020, 7, 6, ReplacementBlocks(&INDEPENDENCE_DAY_2020_BLOCKS), T1, "CBOE-SU-2020-INDEPENDENCE"),
        // 2020-09-07 - T1 - CBOE-SU-2020-LABOR - no separate holiday trade date.
        (2020, 9, 7, Closed, T1, "CBOE-SU-2020-LABOR"),
        // 2020-09-08 - T1 - CBOE-SU-2020-LABOR - both extended legs share this trade date.
        (2020, 9, 8, ReplacementBlocks(&MEMORIAL_2019_2020_TUESDAY_BLOCKS), T1, "CBOE-SU-2020-LABOR"),
        // 2020-11-26 - T1 - CBOE-SU-2020-THANKSGIVING - No Thursday trade date.
        (2020, 11, 26, Closed, T1, "CBOE-SU-2020-THANKSGIVING"),
        // 2020-11-27 - T1 - CBOE-SU-2020-THANKSGIVING - Both extended legs and the shortened Friday regular session.
        (2020, 11, 27, ReplacementBlocks(&THANKSGIVING_2018_2020_FRIDAY_BLOCKS), T1, "CBOE-SU-2020-THANKSGIVING"),
        // 2020-12-24 - T1 - CBOE-SU-2020-CHRISTMAS - Christmas Eve: the
        // notice's per-product table closes VX at 12:15 p.m.
        (2020, 12, 24, early_close(12 * 3_600 + 15 * 60), T1, "CBOE-SU-2020-CHRISTMAS"),
        // 2020-12-25 - T1 - CBOE-SU-2020-CHRISTMAS - Christmas Day: the notice
        // states the closure and no Thursday-evening hours.
        (2020, 12, 25, Closed, T1, "CBOE-SU-2020-CHRISTMAS"),
        // 2021-01-01 - T1 - CBOE-SU-2021-NEW-YEAR - New Year's Day: the notice
        // states the closure and no Thursday-evening hours.
        (2021, 1, 1, Closed, T1, "CBOE-SU-2021-NEW-YEAR"),
        // 2021-01-18 - T1 - CBOE-SU-2021-MLK - no separate holiday trade date.
        (2021, 1, 18, Closed, T1, "CBOE-SU-2021-MLK"),
        // 2021-01-19 - T1 - CBOE-SU-2021-MLK - both extended legs share this trade date.
        (2021, 1, 19, ReplacementBlocks(&MEMORIAL_2019_2020_TUESDAY_BLOCKS), T1, "CBOE-SU-2021-MLK"),
        // 2021-02-15 - T1 - CBOE-SU-2021-PRESIDENTS - no separate holiday trade date.
        (2021, 2, 15, Closed, T1, "CBOE-SU-2021-PRESIDENTS"),
        // 2021-02-16 - T1 - CBOE-SU-2021-PRESIDENTS - both extended legs share this trade date.
        (2021, 2, 16, ReplacementBlocks(&MEMORIAL_2019_2020_TUESDAY_BLOCKS), T1, "CBOE-SU-2021-PRESIDENTS"),
        // 2021-04-02 - T1 - CBOE-SU-2021-GOOD-FRIDAY-REMINDER - no separate holiday trade date.
        (2021, 4, 2, Closed, T1, "CBOE-SU-2021-GOOD-FRIDAY-REMINDER"),
        // 2021-04-05 - T1 - CBOE-SU-2021-GOOD-FRIDAY-REMINDER - both extended legs share this trade date.
        (2021, 4, 5, ReplacementBlocks(&GOOD_FRIDAY_2021_BLOCKS), T1, "CBOE-SU-2021-GOOD-FRIDAY-REMINDER"),
        // 2021-05-31 - T1 - CBOE-SU-2021-MEMORIAL - No Memorial Day trade date.
        (2021, 5, 31, Closed, T1, "CBOE-SU-2021-MEMORIAL"),
        // 2021-06-01 - T1 - CBOE-SU-2021-MEMORIAL - Holiday ETH and Tuesday session.
        (2021, 6, 1, ReplacementBlocks(&MEMORIAL_2021_TUESDAY_BLOCKS), T1, "CBOE-SU-2021-MEMORIAL"),
        // 2021-07-05 - T1 - CBOE-SU-2021-INDEPENDENCE - no separate holiday trade date.
        (2021, 7, 5, Closed, T1, "CBOE-SU-2021-INDEPENDENCE"),
        // 2021-07-06 - T1 - CBOE-SU-2021-INDEPENDENCE - both extended legs share this trade date.
        (2021, 7, 6, ReplacementBlocks(&MEMORIAL_2021_TUESDAY_BLOCKS), T1, "CBOE-SU-2021-INDEPENDENCE"),
        // 2021-09-06 - T1 - CBOE-SU-2021-LABOR - no separate holiday trade date.
        (2021, 9, 6, Closed, T1, "CBOE-SU-2021-LABOR"),
        // 2021-09-07 - T1 - CBOE-SU-2021-LABOR - both extended legs share this trade date.
        (2021, 9, 7, ReplacementBlocks(&MEMORIAL_2021_TUESDAY_BLOCKS), T1, "CBOE-SU-2021-LABOR"),
        // 2021-11-25 - T1 - CBOE-SU-2021-THANKSGIVING - No Thursday trade date.
        (2021, 11, 25, Closed, T1, "CBOE-SU-2021-THANKSGIVING"),
        // 2021-11-26 - T1 - CBOE-SU-2021-THANKSGIVING - Both extended legs and the shortened Friday regular session.
        (2021, 11, 26, ReplacementBlocks(&THANKSGIVING_FRIDAY_BLOCKS), T1, "CBOE-SU-2021-THANKSGIVING"),
        // 2021-12-24 - T1 - CBOE-SU-2021-CHRISTMAS - Christmas observed Friday:
        // the notice states the closure and no Thursday-evening hours.
        (2021, 12, 24, Closed, T1, "CBOE-SU-2021-CHRISTMAS"),
        // 2022-01-17 - T1 - CBOE-SU-2022-MLK - no separate holiday trade date.
        (2022, 1, 17, Closed, T1, "CBOE-SU-2022-MLK"),
        // 2022-01-18 - T1 - CBOE-SU-2022-MLK - both extended legs share this trade date.
        (2022, 1, 18, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2022-MLK"),
        // 2022-02-21 - T1 - CBOE-SU-2022-PRESIDENTS - no separate holiday trade date.
        (2022, 2, 21, Closed, T1, "CBOE-SU-2022-PRESIDENTS"),
        // 2022-02-22 - T1 - CBOE-SU-2022-PRESIDENTS - both extended legs share this trade date.
        (2022, 2, 22, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2022-PRESIDENTS"),
        // 2022-04-15 - T1 - CBOE-SU-2022-GOOD-FRIDAY - Good Friday: the notice
        // states trading will be closed for all CFE products.
        (2022, 4, 15, Closed, T1, "CBOE-SU-2022-GOOD-FRIDAY"),
        // 2022-05-30 - T1 - CBOE-SU-2022-MEMORIAL - No Memorial Day trade date.
        (2022, 5, 30, Closed, T1, "CBOE-SU-2022-MEMORIAL"),
        // 2022-05-31 - T1 - CBOE-SU-2022-MEMORIAL - Holiday ETH and Tuesday session.
        (2022, 5, 31, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2022-MEMORIAL"),
        // 2022-06-20 - T1 - CBOE-SU-2022-JUNETEENTH - no separate holiday trade date.
        (2022, 6, 20, Closed, T1, "CBOE-SU-2022-JUNETEENTH"),
        // 2022-06-21 - T1 - CBOE-SU-2022-JUNETEENTH - both extended legs share this trade date.
        (2022, 6, 21, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2022-JUNETEENTH"),
        // 2022-07-04 - T1 - CBOE-SU-2022-INDEPENDENCE - no separate holiday trade date.
        (2022, 7, 4, Closed, T1, "CBOE-SU-2022-INDEPENDENCE"),
        // 2022-07-05 - T1 - CBOE-SU-2022-INDEPENDENCE - both extended legs share this trade date.
        (2022, 7, 5, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2022-INDEPENDENCE"),
        // 2022-09-05 - T1 - CBOE-SU-2022-LABOR - no separate holiday trade date.
        (2022, 9, 5, Closed, T1, "CBOE-SU-2022-LABOR"),
        // 2022-09-06 - T1 - CBOE-SU-2022-LABOR - both extended legs share this trade date.
        (2022, 9, 6, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2022-LABOR"),
        // 2022-11-24 - T1 - CBOE-SU-2022-THANKSGIVING - No Thursday trade date.
        (2022, 11, 24, Closed, T1, "CBOE-SU-2022-THANKSGIVING"),
        // 2022-11-25 - T1 - CBOE-SU-2022-THANKSGIVING - Both extended legs and the shortened Friday regular session.
        (2022, 11, 25, ReplacementBlocks(&THANKSGIVING_FRIDAY_BLOCKS), T1, "CBOE-SU-2022-THANKSGIVING"),
        // 2022-12-26 - T1 - CBOE-SU-2022-CHRISTMAS - Christmas observed Monday:
        // the notice's table prints no Sunday-evening or Monday session, and
        // Friday 2022-12-23's normal 3:00/4:00 PM closes are printed beside it.
        (2022, 12, 26, Closed, T1, "CBOE-SU-2022-CHRISTMAS"),
        // 2023-01-02 - T1 - CBOE-SU-2023-NEW-YEAR - New Year's Day observed
        // Monday: the notice's table prints no Sunday-evening or Monday
        // session, and Friday 2022-12-30's normal closes are printed beside it.
        (2023, 1, 2, Closed, T1, "CBOE-SU-2023-NEW-YEAR"),
        // 2023-01-16 - T1 - CBOE-SU-2023-MLK - no separate holiday trade date.
        (2023, 1, 16, Closed, T1, "CBOE-SU-2023-MLK"),
        // 2023-01-17 - T1 - CBOE-SU-2023-MLK - both extended legs share this trade date.
        (2023, 1, 17, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2023-MLK"),
        // 2023-02-20 - T1 - CBOE-SU-2023-PRESIDENTS - no separate holiday trade date.
        (2023, 2, 20, Closed, T1, "CBOE-SU-2023-PRESIDENTS"),
        // 2023-02-21 - T1 - CBOE-SU-2023-PRESIDENTS - both extended legs share this trade date.
        (2023, 2, 21, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2023-PRESIDENTS"),
        // 2023-04-07 - T1 - CBOE-SU-2023-GOOD-FRIDAY - no separate holiday trade date.
        (2023, 4, 7, Closed, T1, "CBOE-SU-2023-GOOD-FRIDAY"),
        // 2023-04-10 - T1 - CBOE-SU-2023-GOOD-FRIDAY - both extended legs share this trade date.
        (2023, 4, 10, ReplacementBlocks(&GOOD_FRIDAY_MONDAY_BLOCKS), T1, "CBOE-SU-2023-GOOD-FRIDAY"),
        // 2023-05-29 - T1 - CBOE-SU-2023-MEMORIAL - No Memorial Day trade date.
        (2023, 5, 29, Closed, T1, "CBOE-SU-2023-MEMORIAL"),
        // 2023-05-30 - T1 - CBOE-SU-2023-MEMORIAL - Holiday ETH and Tuesday session.
        (2023, 5, 30, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2023-MEMORIAL"),
        // 2023-06-19 - T1 - CBOE-SU-2023-JUNETEENTH - no separate holiday trade date.
        (2023, 6, 19, Closed, T1, "CBOE-SU-2023-JUNETEENTH"),
        // 2023-06-20 - T1 - CBOE-SU-2023-JUNETEENTH - both extended legs share this trade date.
        (2023, 6, 20, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2023-JUNETEENTH"),
        // 2023-07-03 - T1 - CBOE-SU-2023-INDEPENDENCE - the eve before the
        // Tuesday holiday: the notice's table closes the Monday RTH at 12:15.
        (2023, 7, 3, early_close(12 * 3_600 + 15 * 60), T1, "CBOE-SU-2023-INDEPENDENCE"),
        // 2023-07-04 - T1 - CBOE-SU-2023-INDEPENDENCE - no separate holiday trade date.
        (2023, 7, 4, Closed, T1, "CBOE-SU-2023-INDEPENDENCE"),
        // 2023-07-05 - T1 - CBOE-SU-2023-INDEPENDENCE - both extended legs share this trade date.
        (2023, 7, 5, ReplacementBlocks(&MIDWEEK_HOLIDAY_NEXT_DAY_BLOCKS), T1, "CBOE-SU-2023-INDEPENDENCE"),
        // 2023-09-04 - T1 - CBOE-SU-2023-LABOR - no separate holiday trade date.
        (2023, 9, 4, Closed, T1, "CBOE-SU-2023-LABOR"),
        // 2023-09-05 - T1 - CBOE-SU-2023-LABOR - both extended legs share this trade date.
        (2023, 9, 5, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2023-LABOR"),
        // 2023-11-23 - T1 - CBOE-SU-2023-THANKSGIVING - No Thursday trade date.
        (2023, 11, 23, Closed, T1, "CBOE-SU-2023-THANKSGIVING"),
        // 2023-11-24 - T1 - CBOE-SU-2023-THANKSGIVING - Both extended legs and the shortened Friday regular session.
        (2023, 11, 24, ReplacementBlocks(&THANKSGIVING_FRIDAY_BLOCKS), T1, "CBOE-SU-2023-THANKSGIVING"),
        // 2023-12-25 - T1 - CBOE-SU-2023-CHRISTMAS - Christmas on a Monday: the
        // notice's table prints no Sunday-evening or Monday session.
        (2023, 12, 25, Closed, T1, "CBOE-SU-2023-CHRISTMAS"),
        // 2024-01-01 - T1 - CBOE-SU-2024-NEW-YEAR - New Year's Day on a Monday:
        // the notice's table prints no Sunday-evening or Monday session.
        (2024, 1, 1, Closed, T1, "CBOE-SU-2024-NEW-YEAR"),
        // 2024-01-15 - T1 - CBOE-SU-2024-MLK - no separate holiday trade date.
        (2024, 1, 15, Closed, T1, "CBOE-SU-2024-MLK"),
        // 2024-01-16 - T1 - CBOE-SU-2024-MLK - both extended legs share this trade date.
        (2024, 1, 16, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2024-MLK"),
        // 2024-02-19 - T1 - CBOE-SU-2024-PRESIDENTS - no separate holiday trade date.
        (2024, 2, 19, Closed, T1, "CBOE-SU-2024-PRESIDENTS"),
        // 2024-02-20 - T1 - CBOE-SU-2024-PRESIDENTS - both extended legs share this trade date.
        (2024, 2, 20, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2024-PRESIDENTS"),
        // 2024-03-29 - T1 - CBOE-SU-2024-GOOD-FRIDAY - Good Friday: the
        // notice's table prints no Friday session and its Trade Date row skips
        // the day, so no session belongs to it.
        (2024, 3, 29, Closed, T1, "CBOE-SU-2024-GOOD-FRIDAY"),
        // 2024-05-27 - T1 - CBOE-SU-2024-MEMORIAL - No Memorial Day trade date.
        (2024, 5, 27, Closed, T1, "CBOE-SU-2024-MEMORIAL"),
        // 2024-05-28 - T1 - CBOE-SU-2024-MEMORIAL - Holiday ETH and Tuesday session.
        (2024, 5, 28, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2024-MEMORIAL"),
        // 2024-06-19 - T1 - CBOE-SU-2024-JUNETEENTH - no separate holiday trade date.
        (2024, 6, 19, Closed, T1, "CBOE-SU-2024-JUNETEENTH"),
        // 2024-06-20 - T1 - CBOE-SU-2024-JUNETEENTH - both extended legs share this trade date.
        (2024, 6, 20, ReplacementBlocks(&MIDWEEK_HOLIDAY_NEXT_DAY_BLOCKS), T1, "CBOE-SU-2024-JUNETEENTH"),
        // 2024-07-03 - T1 - CBOE-SU-2024-INDEPENDENCE - the eve before the
        // Thursday holiday: the notice's table closes the Wednesday RTH at
        // 12:15 (trade date Wednesday, July 3, 2024).
        (2024, 7, 3, early_close(12 * 3_600 + 15 * 60), T1, "CBOE-SU-2024-INDEPENDENCE"),
        // 2024-07-04 - T1 - CBOE-SU-2024-INDEPENDENCE - no separate holiday trade date.
        (2024, 7, 4, Closed, T1, "CBOE-SU-2024-INDEPENDENCE"),
        // 2024-07-05 - T1 - CBOE-SU-2024-INDEPENDENCE - both extended legs share this trade date.
        (2024, 7, 5, ReplacementBlocks(&MIDWEEK_HOLIDAY_NEXT_DAY_BLOCKS), T1, "CBOE-SU-2024-INDEPENDENCE"),
        // 2024-09-02 - T1 - CBOE-SU-2024-LABOR - no separate holiday trade date.
        (2024, 9, 2, Closed, T1, "CBOE-SU-2024-LABOR"),
        // 2024-09-03 - T1 - CBOE-SU-2024-LABOR - both extended legs share this trade date.
        (2024, 9, 3, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2024-LABOR"),
        // 2024-11-28 - T1 - CBOE-SU-2024-THANKSGIVING - No Thursday trade date.
        (2024, 11, 28, Closed, T1, "CBOE-SU-2024-THANKSGIVING"),
        // 2024-11-29 - T1 - CBOE-SU-2024-THANKSGIVING - Both extended legs and the shortened Friday regular session.
        (2024, 11, 29, ReplacementBlocks(&THANKSGIVING_FRIDAY_BLOCKS), T1, "CBOE-SU-2024-THANKSGIVING"),
        // 2024-12-24 - T1 - CBOE-SU-2024-CHRISTMAS - Christmas Eve: the
        // notice's table closes the Tuesday RTH at 12:15 (trade date Tuesday,
        // December 24, 2024).
        (2024, 12, 24, early_close(12 * 3_600 + 15 * 60), T1, "CBOE-SU-2024-CHRISTMAS"),
        // 2024-12-25 - T1 - CBOE-SU-2024-CHRISTMAS - Christmas Day on a
        // Wednesday: the notice's table prints no Tuesday-evening or Wednesday
        // session.
        (2024, 12, 25, Closed, T1, "CBOE-SU-2024-CHRISTMAS"),
        // 2025-01-01 - T1 - CBOE-SU-2025-NEW-YEAR - New Year's Day: the notice
        // prints the Tuesday 2024-12-31 close and the Thursday 2025-01-02
        // evening reopen, and no block at all for the holiday's own day.
        (2025, 1, 1, Closed, T1, "CBOE-SU-2025-NEW-YEAR"),
        // 2025-01-09 - T1 - CBOE-SU-2025-MOURNING - National Day of Mourning:
        // one extended block, 17:00 CT on 2025-01-08 to 08:30 CT, and no regular
        // session at all.
        (2025, 1, 9, ReplacementBlocks(&MOURNING_2025_01_09_BLOCKS), T1, "CBOE-SU-2025-MOURNING"),
        // 2025-01-20 - T1 - CBOE-SU-2025-MLK - no separate holiday trade date.
        (2025, 1, 20, Closed, T1, "CBOE-SU-2025-MLK"),
        // 2025-01-21 - T1 - CBOE-SU-2025-MLK - both extended legs share this trade date.
        (2025, 1, 21, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2025-MLK"),
        // 2025-02-17 - T1 - CBOE-SU-2025-PRESIDENTS - no separate holiday trade date.
        (2025, 2, 17, Closed, T1, "CBOE-SU-2025-PRESIDENTS"),
        // 2025-02-18 - T1 - CBOE-SU-2025-PRESIDENTS - both extended legs share this trade date.
        (2025, 2, 18, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2025-PRESIDENTS"),
        // 2025-04-18 - T1 - CBOE-SU-2025-GOOD-FRIDAY - Good Friday: the notice
        // prints no Friday close and no Friday trade date, so the day is deleted
        // outright rather than clipped at the regular open.
        (2025, 4, 18, Closed, T1, "CBOE-SU-2025-GOOD-FRIDAY"),
        // 2025-05-26 - T1 - CBOE-SU-2025-MEMORIAL - No Memorial Day trade date.
        (2025, 5, 26, Closed, T1, "CBOE-SU-2025-MEMORIAL"),
        // 2025-05-27 - T1 - CBOE-SU-2025-MEMORIAL - Holiday ETH and Tuesday session.
        (2025, 5, 27, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2025-MEMORIAL"),
        // 2025-06-19 - T1 - CBOE-SU-2025-JUNETEENTH - no separate holiday trade date.
        (2025, 6, 19, Closed, T1, "CBOE-SU-2025-JUNETEENTH"),
        // 2025-06-20 - T1 - CBOE-SU-2025-JUNETEENTH - both extended legs share this trade date.
        (2025, 6, 20, ReplacementBlocks(&MIDWEEK_HOLIDAY_NEXT_DAY_BLOCKS), T1, "CBOE-SU-2025-JUNETEENTH"),
        // 2025-07-03 - T1 - CBOE-SU-2025-INDEPENDENCE - Independence Day
        // observed Friday 2025-07-04, so its own day is deleted and the half day
        // falls on the Thursday trade date.
        (2025, 7, 3, early_close(12 * 3_600 + 15 * 60), T1, "CBOE-SU-2025-INDEPENDENCE"),
        // 2025-07-04 - T1 - CBOE-SU-2025-INDEPENDENCE - no separate holiday trade date.
        (2025, 7, 4, Closed, T1, "CBOE-SU-2025-INDEPENDENCE"),
        // 2025-07-07 - T1 - CBOE-SU-2025-INDEPENDENCE - both extended legs share this trade date.
        (2025, 7, 7, ReplacementBlocks(&FRIDAY_HOLIDAY_MONDAY_BLOCKS), T1, "CBOE-SU-2025-INDEPENDENCE"),
        // 2025-09-01 - T1 - CBOE-SU-2025-LABOR - no separate holiday trade date.
        (2025, 9, 1, Closed, T1, "CBOE-SU-2025-LABOR"),
        // 2025-09-02 - T1 - CBOE-SU-2025-LABOR - both extended legs share this trade date.
        (2025, 9, 2, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2025-LABOR"),
        // 2025-11-27 - T1 - CBOE-SU-2025-THANKSGIVING - No Thursday trade date.
        (2025, 11, 27, Closed, T1, "CBOE-SU-2025-THANKSGIVING"),
        // 2025-11-28 - T1 - CBOE-SU-2025-THANKSGIVING - Both extended legs and the shortened Friday regular session.
        (2025, 11, 28, ReplacementBlocks(&THANKSGIVING_FRIDAY_BLOCKS), T1, "CBOE-SU-2025-THANKSGIVING"),
        // 2025-12-24 - T1 - CBOE-SU-2025-CHRISTMAS - Christmas Eve, 12:15 CT;
        // the missing Thursday-evening leg belongs to the 2025-12-25 row.
        (2025, 12, 24, early_close(12 * 3_600 + 15 * 60), T1, "CBOE-SU-2025-CHRISTMAS"),
        // 2025-12-25 - T1 - CBOE-SU-2025-CHRISTMAS - Christmas Day: the notice
        // prints no RTH start or close and no ETH start for that column.
        (2025, 12, 25, Closed, T1, "CBOE-SU-2025-CHRISTMAS"),
        // 2026-01-01 - T1 - CBOE-HOURS-USFUT-2026 - New Year's Day: regular
        // `None`, and the only extended block printed is the Thursday-evening
        // leg of trade date 2026-01-02.
        (2026, 1, 1, Closed, T1, "CBOE-HOURS-USFUT-2026"),
        // 2026-01-19 - T1 - CBOE-SU-2026-MLK - no separate holiday trade date.
        (2026, 1, 19, Closed, T1, "CBOE-SU-2026-MLK"),
        // 2026-01-20 - T1 - CBOE-SU-2026-MLK - both extended legs share this trade date.
        (2026, 1, 20, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2026-MLK"),
        // 2026-02-16 - T1 - CBOE-SU-2026-PRESIDENTS - no separate holiday trade date.
        (2026, 2, 16, Closed, T1, "CBOE-SU-2026-PRESIDENTS"),
        // 2026-02-17 - T1 - CBOE-SU-2026-PRESIDENTS - both extended legs share this trade date.
        (2026, 2, 17, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2026-PRESIDENTS"),
        // 2026-04-03 - T1 - CBOE-SU-2026-GOOD-FRIDAY - no separate holiday trade date.
        (2026, 4, 3, Closed, T1, "CBOE-SU-2026-GOOD-FRIDAY"),
        // 2026-04-06 - T1 - CBOE-SU-2026-GOOD-FRIDAY - both extended legs share this trade date.
        (2026, 4, 6, ReplacementBlocks(&GOOD_FRIDAY_MONDAY_BLOCKS), T1, "CBOE-SU-2026-GOOD-FRIDAY"),
        // 2026-05-25 - T1 - CBOE-SU-2026-MEMORIAL - No Memorial Day trade date.
        (2026, 5, 25, Closed, T1, "CBOE-SU-2026-MEMORIAL"),
        // 2026-05-26 - T1 - CBOE-SU-2026-MEMORIAL - Holiday ETH and Tuesday session.
        (2026, 5, 26, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2026-MEMORIAL"),
        // 2026-06-19 - T1 - CBOE-SU-2026-JUNETEENTH - no separate holiday trade date.
        (2026, 6, 19, Closed, T1, "CBOE-SU-2026-JUNETEENTH"),
        // 2026-06-22 - T1 - CBOE-SU-2026-JUNETEENTH - both extended legs share this trade date.
        (2026, 6, 22, ReplacementBlocks(&FRIDAY_HOLIDAY_MONDAY_BLOCKS), T1, "CBOE-SU-2026-JUNETEENTH"),
        // 2026-07-03 - T1 - CBOE-SU-2026-INDEPENDENCE - no separate holiday trade date.
        (2026, 7, 3, Closed, T1, "CBOE-SU-2026-INDEPENDENCE"),
        // 2026-07-06 - T1 - CBOE-SU-2026-INDEPENDENCE - both extended legs share this trade date.
        (2026, 7, 6, ReplacementBlocks(&FRIDAY_HOLIDAY_MONDAY_BLOCKS), T1, "CBOE-SU-2026-INDEPENDENCE"),
        // 2026-09-07 - T1 - CBOE-SU-2026-LABOR - no separate holiday trade date.
        (2026, 9, 7, Closed, T1, "CBOE-SU-2026-LABOR"),
        // 2026-09-08 - T1 - CBOE-SU-2026-LABOR - both extended legs share this trade date.
        (2026, 9, 8, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-SU-2026-LABOR"),
        // 2026-11-26 - T1 - CBOE-SU-2026-THANKSGIVING - no November 26 trade date.
        (2026, 11, 26, Closed, T1, "CBOE-SU-2026-THANKSGIVING"),
        // 2026-11-27 - T1 - CBOE-SU-2026-THANKSGIVING - both overnight legs belong to Friday.
        (2026, 11, 27, ReplacementBlocks(&THANKSGIVING_FRIDAY_BLOCKS), T1, "CBOE-SU-2026-THANKSGIVING"),
        // 2026-12-24 - T1 - CBOE-HOURS-USFUT-2026 - Christmas Eve, 12:15 CT;
        // the missing Thursday-evening leg belongs to the 2026-12-25 row.
        (2026, 12, 24, early_close(12 * 3_600 + 15 * 60), T1, "CBOE-HOURS-USFUT-2026"),
        // 2026-12-25 - T1 - CBOE-HOURS-USFUT-2026 - Christmas Day, both cells `None`.
        (2026, 12, 25, Closed, T1, "CBOE-HOURS-USFUT-2026"),
        // 2027-01-01 - T1 - CBOE-HOURS-USFUT-2027 - New Year's Day, both cells `None`.
        (2027, 1, 1, Closed, T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-01-18 - T1 - CBOE-HOURS-USFUT-2027 - MLK Jr. Day, with ETH assigned to the next trade date.
        (2027, 1, 18, Closed, T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-01-19 - T1 - CBOE-HOURS-USFUT-2027 - next business day under Rule 1202.
        (2027, 1, 19, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-02-15 - T1 - CBOE-HOURS-USFUT-2027 - Presidents' Day, with ETH assigned to the next trade date.
        (2027, 2, 15, Closed, T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-02-16 - T1 - CBOE-HOURS-USFUT-2027 - next business day under Rule 1202.
        (2027, 2, 16, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-03-26 - T1 - CBOE-HOURS-USFUT-2027 - Good Friday, both cells
        // `None` (a closure, unlike the 2026 early close at the regular open).
        (2027, 3, 26, Closed, T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-05-31 - T1 - CBOE-HOURS-USFUT-2027 - Memorial Day, with ETH assigned to the next trade date.
        (2027, 5, 31, Closed, T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-06-01 - T1 - CBOE-HOURS-USFUT-2027 - next business day under Rule 1202.
        (2027, 6, 1, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-06-18 - T1 - CBOE-HOURS-USFUT-2027 - Juneteenth observed, with ETH assigned to the next trade date.
        (2027, 6, 18, Closed, T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-06-21 - T1 - CBOE-HOURS-USFUT-2027 - next business day under Rule 1202.
        (2027, 6, 21, ReplacementBlocks(&FRIDAY_HOLIDAY_MONDAY_BLOCKS), T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-07-05 - T1 - CBOE-HOURS-USFUT-2027 - Independence Day observed, with ETH assigned to the next trade date.
        (2027, 7, 5, Closed, T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-07-06 - T1 - CBOE-HOURS-USFUT-2027 - next business day under Rule 1202.
        (2027, 7, 6, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-09-06 - T1 - CBOE-HOURS-USFUT-2027 - Labor Day, with ETH assigned to the next trade date.
        (2027, 9, 6, Closed, T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-09-07 - T1 - CBOE-HOURS-USFUT-2027 - next business day under Rule 1202.
        (2027, 9, 7, ReplacementBlocks(&MONDAY_HOLIDAY_TUESDAY_BLOCKS), T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-11-25 - T1 - CBOE-HOURS-USFUT-2027 - no Thursday trade date under Rule 1202.
        (2027, 11, 25, Closed, T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-11-26 - T1 - CBOE-HOURS-USFUT-2027 - both ETH legs on Friday's trade date.
        (2027, 11, 26, ReplacementBlocks(&THANKSGIVING_FRIDAY_BLOCKS), T1, "CBOE-HOURS-USFUT-2027"),
        // 2027-12-24 - T1 - CBOE-HOURS-USFUT-2027 - Christmas Day observed, both
        // cells `None`.
        (2027, 12, 24, Closed, T1, "CBOE-HOURS-USFUT-2027"),
    ],
};
