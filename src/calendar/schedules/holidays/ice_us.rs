// SPDX-License-Identifier: MIT-0

//! ICE Futures U.S. holiday rows, 2025-01-01 through 2028-01-03.
//!
//! Evidence: `docs/evidence/iceus.md` and the per-key evidence files named beside each table.

use crate::calendar::exceptions::ExceptionBlock;

use super::fences::{early_close, late_open, late_open_and_early_close};
use super::{
    EvidenceTier::T1,
    HolidayKind::{Closed, ReplacementBlocks, Unsourced},
    HolidayTable, holidays,
};

// ICE PCPO notice 20180920 — prior business day's queue, then ordinary pre-open and matching.
static COTTON_HOLIDAY_WEEKEND_BLOCKS: [ExceptionBlock; 3] = [
    ExceptionBlock::order_entry(-4, 14 * 3_600 + 50 * 60, 18 * 3_600),
    ExceptionBlock::order_entry(-1, 19 * 3_600 + 30 * 60, 21 * 3_600),
    ExceptionBlock::regular(-1, 21 * 3_600, 14 * 3_600 + 20 * 60),
];

// ICE PCPO notice 20180920 — one midweek holiday between the queue and its trade date.
static COTTON_MIDWEEK_REOPEN_BLOCKS: [ExceptionBlock; 3] = [
    ExceptionBlock::order_entry(-2, 14 * 3_600 + 50 * 60, 18 * 3_600),
    ExceptionBlock::order_entry(-1, 19 * 3_600 + 30 * 60, 21 * 3_600),
    ExceptionBlock::regular(-1, 21 * 3_600, 14 * 3_600 + 20 * 60),
];

// IFUS-NOTICE-2025-INDEPENDENCE / IFUS-NOTICE-2026-INDEPENDENCE — Monday late open.
static COTTON_INDEPENDENCE_REOPEN_BLOCKS: [ExceptionBlock; 2] = [
    ExceptionBlock::order_entry(-4, 14 * 3_600 + 50 * 60, 18 * 3_600),
    ExceptionBlock::regular(0, 8 * 3_600, 14 * 3_600 + 20 * 60),
];

// IFUS-NOTICE-2025-THANKSGIVING / IFUS-NOTICE-2026-THANKSGIVING — Friday matching.
static COTTON_THANKSGIVING_FRIDAY: [ExceptionBlock; 2] = [
    ExceptionBlock::order_entry(-2, 14 * 3_600 + 50 * 60, 18 * 3_600),
    ExceptionBlock::regular(0, 8 * 3_600, 13 * 3_600 + 30 * 60),
];

// IFUS-NOTICE-2025-CHRISTMAS — Wednesday’s shortened queue feeds Friday matching.
static COTTON_CHRISTMAS_2025_REOPEN: [ExceptionBlock; 2] = [
    ExceptionBlock::order_entry(-2, 13 * 3_600 + 35 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 7 * 3_600 + 30 * 60, 14 * 3_600 + 20 * 60),
];

// Thanksgiving 2025 and 2026 — the Friday PCPO and Sunday regular pre-open feed Monday.
// Evidence: docs/evidence/ice_us_cotton.md
static COTTON_AFTER_THANKSGIVING_BLOCKS: [ExceptionBlock; 3] = [
    ExceptionBlock::order_entry(-3, 14 * 3_600, 15 * 3_600 + 30 * 60),
    ExceptionBlock::order_entry(-1, 19 * 3_600 + 30 * 60, 21 * 3_600),
    ExceptionBlock::regular(-1, 21 * 3_600, 14 * 3_600 + 20 * 60),
];

// 2026-12-28 — T1 — IFUS-NOTICE-2026-CHRISTMAS — the shortened Christmas-eve
// post-close queues feed the following open session on Monday. Each block set
// states that queue and the complete Monday matching session.
// Evidence: docs/evidence/ice_us_sugar.md
static SUGAR_CHRISTMAS_REOPEN_BLOCKS: [ExceptionBlock; 2] = [
    ExceptionBlock::order_entry(-4, 13 * 3_600 + 30 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600, 13 * 3_600),
];

// Evidence: docs/evidence/ice_us_coffee.md, docs/evidence/ice_us_cocoa.md
static COFFEE_COCOA_CHRISTMAS_REOPEN_BLOCKS: [ExceptionBlock; 2] = [
    ExceptionBlock::order_entry(-4, 13 * 3_600 + 35 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600, 13 * 3_600 + 30 * 60),
];

// Evidence: docs/evidence/ice_us_cotton.md
static COTTON_CHRISTMAS_REOPEN_BLOCKS: [ExceptionBlock; 2] = [
    ExceptionBlock::order_entry(-4, 13 * 3_600 + 35 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600, 14 * 3_600 + 20 * 60),
];

// Evidence: docs/evidence/ice_us_orange_juice.md
static FCOJ_CHRISTMAS_REOPEN_BLOCKS: [ExceptionBlock; 2] = [
    ExceptionBlock::order_entry(-4, 13 * 3_600 + 35 * 60, 15 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 8 * 3_600, 14 * 3_600),
];

/// Sugar No. 11: the softs calendar group's common rows, plus its own
/// 2026 DST-end week — the one run of dates where Sugar, Coffee and Cocoa
/// state different opens (04:30, 05:15 and 05:45 NY respectively), which no
/// shared table can carry.
// Evidence: docs/evidence/ice_us_sugar.md
pub(crate) static SUGAR: &HolidayTable = holidays! {
    coverage: [(2025, 1, 1) ..= (2028, 1, 3)],
    rows: [
        // 2025-01-01 - T1 - IFUS-CAL-2025 - New Year's Day.
        (2025, 1, 1, Closed, T1, "IFUS-CAL-2025"),
        // 2025-01-20 - T1 - IFUS-NOTICE-2025-MLK - Martin Luther King Day.
        (2025, 1, 20, Closed, T1, "IFUS-NOTICE-2025-MLK"),
        // 2025-02-17 - T1 - IFUS-NOTICE-2025-PRESIDENTS - Presidents Day.
        (2025, 2, 17, Closed, T1, "IFUS-NOTICE-2025-PRESIDENTS"),
        // 2025-04-18 - T1 - IFUS-NOTICE-2025-GOODFRIDAY - Good Friday.
        (2025, 4, 18, Closed, T1, "IFUS-NOTICE-2025-GOODFRIDAY"),
        // 2025-04-21 - T1 - IFUS-NOTICE-2025-GOODFRIDAY - Easter Monday late
        // open at 07:30 NY; regular hours for every other contract.
        (2025, 4, 21, late_open(7 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2025-GOODFRIDAY"),
        // 2025-05-05 - T1 - IFUS-NOTICE-2025-LBMA-MAY05 - London bank holiday:
        // late open at 07:30 NY.
        (2025, 5, 5, late_open(7 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2025-LBMA-MAY05"),
        // 2025-05-26 - T1 - IFUS-NOTICE-2025-MEMORIAL - Memorial Day.
        (2025, 5, 26, Closed, T1, "IFUS-NOTICE-2025-MEMORIAL"),
        // 2025-06-19 - T1 - IFUS-NOTICE-2025-JUNETEENTH - Juneteenth.
        (2025, 6, 19, Closed, T1, "IFUS-NOTICE-2025-JUNETEENTH"),
        // 2025-07-04 - T1 - IFUS-CAL-2025 - Independence Day.
        (2025, 7, 4, Closed, T1, "IFUS-CAL-2025"),
        // 2025-08-25 - T1 - IFUS-NOTICE-2025-LBMA-AUG25 - London bank holiday:
        // late open at 07:30 NY.
        (2025, 8, 25, late_open(7 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2025-LBMA-AUG25"),
        // 2025-09-01 - T1 - IFUS-NOTICE-2025-LABORDAY - Labor Day.
        (2025, 9, 1, Closed, T1, "IFUS-NOTICE-2025-LABORDAY"),
        // 2025-11-27 - T1 - IFUS-NOTICE-2025-THANKSGIVING - Thanksgiving Day.
        (2025, 11, 27, Closed, T1, "IFUS-NOTICE-2025-THANKSGIVING"),
        // 2025-12-25 - T1 - IFUS-CAL-2025 - Christmas Day.
        (2025, 12, 25, Closed, T1, "IFUS-CAL-2025"),
        // 2025-12-26 - T1 - IFUS-NOTICE-2025-CHRISTMAS - late open at 7:30 am
        // NY for Sugar 11 (Sugar 16 keeps its regular open, which no crate
        // identity models separately); regular close times for all products.
        (2025, 12, 26, late_open(7 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2025-CHRISTMAS"),
        // 2026-01-01 - T1 - IFUS-CAL-2026 - New Year's Day.
        (2026, 1, 1, Closed, T1, "IFUS-CAL-2026"),
        // 2026-01-19 - T1 - IFUS-CAL-2026 - Martin Luther King Day.
        (2026, 1, 19, Closed, T1, "IFUS-CAL-2026"),
        // 2026-02-16 - T1 - IFUS-CAL-2026 - Presidents Day.
        (2026, 2, 16, Closed, T1, "IFUS-CAL-2026"),
        // 2026-04-03 - T1 - IFUS-NOTICE-2026-GOODFRIDAY - Good Friday.
        (2026, 4, 3, Closed, T1, "IFUS-NOTICE-2026-GOODFRIDAY"),
        // 2026-04-06 - T1 - IFUS-NOTICE-2026-GOODFRIDAY - Easter Monday late
        // open at 07:30 NY; regular hours for every other contract.
        (2026, 4, 6, late_open(7 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2026-GOODFRIDAY"),
        // 2026-05-25 - T1 - IFUS-NOTICE-2026-MEMORIAL - Memorial Day.
        (2026, 5, 25, Closed, T1, "IFUS-NOTICE-2026-MEMORIAL"),
        // 2026-06-19 - T1 - IFUS-NOTICE-2026-JUNETEENTH - Juneteenth.
        (2026, 6, 19, Closed, T1, "IFUS-NOTICE-2026-JUNETEENTH"),
        // 2026-07-03 - T1 - IFUS-NOTICE-2026-INDEPENDENCE - Independence Day observed.
        (2026, 7, 3, Closed, T1, "IFUS-NOTICE-2026-INDEPENDENCE"),
        // 2026-09-07 - T1 - IFUS-NOTICE-2026-LABORDAY - Labor Day.
        (2026, 9, 7, Closed, T1, "IFUS-NOTICE-2026-LABORDAY"),
        // 2026-10-26 - T1 - IFUS-NOTICE-2026-DST-END - BST-end week, day 1 of
        // 5: open moves to 04:30 NY; close, Pre-Open and everything else
        // unchanged as printed in NY local time.
        (2026, 10, 26, late_open(4 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-27 - T1 - IFUS-NOTICE-2026-DST-END - BST-end week, day 2 of 5.
        (2026, 10, 27, late_open(4 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-28 - T1 - IFUS-NOTICE-2026-DST-END - BST-end week, day 3 of 5.
        (2026, 10, 28, late_open(4 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-29 - T1 - IFUS-NOTICE-2026-DST-END - BST-end week, day 4 of 5.
        (2026, 10, 29, late_open(4 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-30 - T1 - IFUS-NOTICE-2026-DST-END - BST-end week, day 5 of
        // 5; the window reverts to the normal times afterwards.
        (2026, 10, 30, late_open(4 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-11-26 - T1 - IFUS-CAL-2026 - Thanksgiving Day.
        (2026, 11, 26, Closed, T1, "IFUS-CAL-2026"),
        // 2026-12-24 - T1 - IFUS-NOTICE-2026-CHRISTMAS - the notice prints
        // regular hours for Sugar 11 and 16, so the eve is audited normal
        // and carries no row.
        // 2026-12-25 - T1 - IFUS-CAL-2026 - Christmas Day.
        (2026, 12, 25, Closed, T1, "IFUS-CAL-2026"),
        // 2026-12-28 - T1 - IFUS-NOTICE-2026-CHRISTMAS - Monday matching and
        // the shortened Thursday queue, dated by the following session it feeds.
        (2026, 12, 28, ReplacementBlocks(&SUGAR_CHRISTMAS_REOPEN_BLOCKS), T1, "IFUS-NOTICE-2026-CHRISTMAS"),
        // 2027-01-01 - T1 - IFUS-NOTICE-2027-NEWYEAR - New Year's Day.
        (2027, 1, 1, Closed, T1, "IFUS-NOTICE-2027-NEWYEAR"),
        // 2027-01-18 - T1 - IFUS-NOTICE-2027-MLK - Martin Luther King Day.
        (2027, 1, 18, Closed, T1, "IFUS-NOTICE-2027-MLK"),
        // 2027-02-15 - T1 - IFUS-CAL-2027 - Presidents Day.
        (2027, 2, 15, Closed, T1, "IFUS-CAL-2027"),
        // 2027-03-26 - T1 - IFUS-CAL-2027 - Good Friday.
        (2027, 3, 26, Closed, T1, "IFUS-CAL-2027"),
        // 2027-05-31 - T1 - IFUS-CAL-2027 - Memorial Day.
        (2027, 5, 31, Closed, T1, "IFUS-CAL-2027"),
        // 2027-06-18 - T1 - IFUS-CAL-2027 - Juneteenth.
        (2027, 6, 18, Closed, T1, "IFUS-CAL-2027"),
        // 2027-07-05 - T1 - IFUS-CAL-2027 - Independence Day observed.
        (2027, 7, 5, Closed, T1, "IFUS-CAL-2027"),
        // 2027-09-06 - T1 - IFUS-CAL-2027 - Labor Day.
        (2027, 9, 6, Closed, T1, "IFUS-CAL-2027"),
        // 2027-11-25 - T1 - IFUS-CAL-2027 - Thanksgiving Day.
        (2027, 11, 25, Closed, T1, "IFUS-CAL-2027"),
        // 2027-12-24 - T1 - IFUS-CAL-2027 - Christmas Day observed.
        (2027, 12, 24, Closed, T1, "IFUS-CAL-2027"),
    ],
};

/// Coffee "C" (and Coffee "C" Metric, on the same master-table row): the
/// softs calendar group's common rows, plus its own 2026 DST-end week at
/// 05:15 NY.
// Evidence: docs/evidence/ice_us_coffee.md
pub(crate) static COFFEE: &HolidayTable = holidays! {
    coverage: [(2025, 1, 1) ..= (2028, 1, 3)],
    rows: [
        // 2025-01-01 - T1 - IFUS-CAL-2025 - New Year's Day.
        (2025, 1, 1, Closed, T1, "IFUS-CAL-2025"),
        // 2025-01-20 - T1 - IFUS-NOTICE-2025-MLK - Martin Luther King Day.
        (2025, 1, 20, Closed, T1, "IFUS-NOTICE-2025-MLK"),
        // 2025-02-17 - T1 - IFUS-NOTICE-2025-PRESIDENTS - Presidents Day.
        (2025, 2, 17, Closed, T1, "IFUS-NOTICE-2025-PRESIDENTS"),
        // 2025-04-18 - T1 - IFUS-NOTICE-2025-GOODFRIDAY - Good Friday.
        (2025, 4, 18, Closed, T1, "IFUS-NOTICE-2025-GOODFRIDAY"),
        // 2025-04-21 - T1 - IFUS-NOTICE-2025-GOODFRIDAY - Easter Monday late
        // open at 07:30 NY; regular hours for every other contract.
        (2025, 4, 21, late_open(7 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2025-GOODFRIDAY"),
        // 2025-05-05 - T1 - IFUS-NOTICE-2025-LBMA-MAY05 - London bank holiday:
        // late open at 07:30 NY.
        (2025, 5, 5, late_open(7 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2025-LBMA-MAY05"),
        // 2025-05-26 - T1 - IFUS-NOTICE-2025-MEMORIAL - Memorial Day.
        (2025, 5, 26, Closed, T1, "IFUS-NOTICE-2025-MEMORIAL"),
        // 2025-06-19 - T1 - IFUS-NOTICE-2025-JUNETEENTH - Juneteenth.
        (2025, 6, 19, Closed, T1, "IFUS-NOTICE-2025-JUNETEENTH"),
        // 2025-07-04 - T1 - IFUS-CAL-2025 - Independence Day.
        (2025, 7, 4, Closed, T1, "IFUS-CAL-2025"),
        // 2025-08-25 - T1 - IFUS-NOTICE-2025-LBMA-AUG25 - London bank holiday:
        // late open at 07:30 NY.
        (2025, 8, 25, late_open(7 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2025-LBMA-AUG25"),
        // 2025-09-01 - T1 - IFUS-NOTICE-2025-LABORDAY - Labor Day.
        (2025, 9, 1, Closed, T1, "IFUS-NOTICE-2025-LABORDAY"),
        // 2025-11-27 - T1 - IFUS-NOTICE-2025-THANKSGIVING - Thanksgiving Day.
        (2025, 11, 27, Closed, T1, "IFUS-NOTICE-2025-THANKSGIVING"),
        // 2025-12-24 - T1 - IFUS-NOTICE-2025-CHRISTMAS - early close at 1:05
        // pm NY, shared with Cotton, Cocoa and FCOJ; TAS ends 1:00 pm.
        (2025, 12, 24, early_close(13 * 3_600 + 5 * 60), T1, "IFUS-NOTICE-2025-CHRISTMAS"),
        // 2025-12-25 - T1 - IFUS-CAL-2025 - Christmas Day.
        (2025, 12, 25, Closed, T1, "IFUS-CAL-2025"),
        // 2025-12-26 - T1 - IFUS-NOTICE-2025-CHRISTMAS - late open at 7:30 am
        // NY for Coffee; regular close times for all products.
        (2025, 12, 26, late_open(7 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2025-CHRISTMAS"),
        // 2026-01-01 - T1 - IFUS-CAL-2026 - New Year's Day.
        (2026, 1, 1, Closed, T1, "IFUS-CAL-2026"),
        // 2026-01-19 - T1 - IFUS-CAL-2026 - Martin Luther King Day.
        (2026, 1, 19, Closed, T1, "IFUS-CAL-2026"),
        // 2026-02-16 - T1 - IFUS-CAL-2026 - Presidents Day.
        (2026, 2, 16, Closed, T1, "IFUS-CAL-2026"),
        // 2026-04-03 - T1 - IFUS-NOTICE-2026-GOODFRIDAY - Good Friday.
        (2026, 4, 3, Closed, T1, "IFUS-NOTICE-2026-GOODFRIDAY"),
        // 2026-04-06 - T1 - IFUS-NOTICE-2026-GOODFRIDAY - Easter Monday late
        // open at 07:30 NY; regular hours for every other contract.
        (2026, 4, 6, late_open(7 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2026-GOODFRIDAY"),
        // 2026-05-25 - T1 - IFUS-NOTICE-2026-MEMORIAL - Memorial Day.
        (2026, 5, 25, Closed, T1, "IFUS-NOTICE-2026-MEMORIAL"),
        // 2026-06-19 - T1 - IFUS-NOTICE-2026-JUNETEENTH - Juneteenth.
        (2026, 6, 19, Closed, T1, "IFUS-NOTICE-2026-JUNETEENTH"),
        // 2026-07-03 - T1 - IFUS-NOTICE-2026-INDEPENDENCE - Independence Day observed.
        (2026, 7, 3, Closed, T1, "IFUS-NOTICE-2026-INDEPENDENCE"),
        // 2026-09-07 - T1 - IFUS-NOTICE-2026-LABORDAY - Labor Day.
        (2026, 9, 7, Closed, T1, "IFUS-NOTICE-2026-LABORDAY"),
        // 2026-10-26 - T1 - IFUS-NOTICE-2026-DST-END - BST-end week, day 1 of
        // 5: open moves to 05:15 NY; the daily settlement window moves to
        // 1:23-1:25 pm, which is a calculation window, not a session boundary,
        // so no row states it; close, Pre-Open and everything else unchanged
        // as printed in NY local time.
        (2026, 10, 26, late_open(5 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-27 - T1 - IFUS-NOTICE-2026-DST-END - BST-end week, day 2 of 5.
        (2026, 10, 27, late_open(5 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-28 - T1 - IFUS-NOTICE-2026-DST-END - BST-end week, day 3 of 5.
        (2026, 10, 28, late_open(5 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-29 - T1 - IFUS-NOTICE-2026-DST-END - BST-end week, day 4 of 5.
        (2026, 10, 29, late_open(5 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-30 - T1 - IFUS-NOTICE-2026-DST-END - BST-end week, day 5 of
        // 5; the window reverts to the normal times afterwards.
        (2026, 10, 30, late_open(5 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-11-26 - T1 - IFUS-CAL-2026 - Thanksgiving Day.
        (2026, 11, 26, Closed, T1, "IFUS-CAL-2026"),
        // 2026-12-24 - T1 - IFUS-NOTICE-2026-CHRISTMAS - early close at
        // 1:05 pm NY, shared with Cotton, Cocoa and FCOJ; TAS trading for
        // Cotton and FCOJ ends at 1:00 pm.
        (2026, 12, 24, early_close(13 * 3_600 + 5 * 60), T1, "IFUS-NOTICE-2026-CHRISTMAS"),
        // 2026-12-25 - T1 - IFUS-CAL-2026 - Christmas Day.
        (2026, 12, 25, Closed, T1, "IFUS-CAL-2026"),
        // 2026-12-28 - T1 - IFUS-NOTICE-2026-CHRISTMAS - Monday matching and
        // the shortened Thursday queue, dated by the following session it feeds.
        (2026, 12, 28, ReplacementBlocks(&COFFEE_COCOA_CHRISTMAS_REOPEN_BLOCKS), T1, "IFUS-NOTICE-2026-CHRISTMAS"),
        // 2027-01-01 - T1 - IFUS-NOTICE-2027-NEWYEAR - New Year's Day.
        (2027, 1, 1, Closed, T1, "IFUS-NOTICE-2027-NEWYEAR"),
        // 2027-01-18 - T1 - IFUS-NOTICE-2027-MLK - Martin Luther King Day.
        (2027, 1, 18, Closed, T1, "IFUS-NOTICE-2027-MLK"),
        // 2027-02-15 - T1 - IFUS-CAL-2027 - Presidents Day.
        (2027, 2, 15, Closed, T1, "IFUS-CAL-2027"),
        // 2027-03-26 - T1 - IFUS-CAL-2027 - Good Friday.
        (2027, 3, 26, Closed, T1, "IFUS-CAL-2027"),
        // 2027-05-31 - T1 - IFUS-CAL-2027 - Memorial Day.
        (2027, 5, 31, Closed, T1, "IFUS-CAL-2027"),
        // 2027-06-18 - T1 - IFUS-CAL-2027 - Juneteenth.
        (2027, 6, 18, Closed, T1, "IFUS-CAL-2027"),
        // 2027-07-05 - T1 - IFUS-CAL-2027 - Independence Day observed.
        (2027, 7, 5, Closed, T1, "IFUS-CAL-2027"),
        // 2027-09-06 - T1 - IFUS-CAL-2027 - Labor Day.
        (2027, 9, 6, Closed, T1, "IFUS-CAL-2027"),
        // 2027-11-25 - T1 - IFUS-CAL-2027 - Thanksgiving Day.
        (2027, 11, 25, Closed, T1, "IFUS-CAL-2027"),
        // 2027-12-24 - T1 - IFUS-CAL-2027 - Christmas Day observed.
        (2027, 12, 24, Closed, T1, "IFUS-CAL-2027"),
    ],
};

/// Cocoa: the softs calendar group's common rows, plus its own 2026 DST-end
/// week at 05:45 NY.
// Evidence: docs/evidence/ice_us_cocoa.md
pub(crate) static COCOA: &HolidayTable = holidays! {
    coverage: [(2025, 1, 1) ..= (2028, 1, 3)],
    rows: [
        // 2025-01-01 - T1 - IFUS-CAL-2025 - New Year's Day.
        (2025, 1, 1, Closed, T1, "IFUS-CAL-2025"),
        // 2025-01-20 - T1 - IFUS-NOTICE-2025-MLK - Martin Luther King Day.
        (2025, 1, 20, Closed, T1, "IFUS-NOTICE-2025-MLK"),
        // 2025-02-17 - T1 - IFUS-NOTICE-2025-PRESIDENTS - Presidents Day.
        (2025, 2, 17, Closed, T1, "IFUS-NOTICE-2025-PRESIDENTS"),
        // 2025-04-18 - T1 - IFUS-NOTICE-2025-GOODFRIDAY - Good Friday.
        (2025, 4, 18, Closed, T1, "IFUS-NOTICE-2025-GOODFRIDAY"),
        // 2025-04-21 - T1 - IFUS-NOTICE-2025-GOODFRIDAY - Easter Monday late
        // open at 07:30 NY; regular hours for every other contract.
        (2025, 4, 21, late_open(7 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2025-GOODFRIDAY"),
        // 2025-05-05 - T1 - IFUS-NOTICE-2025-LBMA-MAY05 - London bank holiday:
        // late open at 07:30 NY.
        (2025, 5, 5, late_open(7 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2025-LBMA-MAY05"),
        // 2025-05-26 - T1 - IFUS-NOTICE-2025-MEMORIAL - Memorial Day.
        (2025, 5, 26, Closed, T1, "IFUS-NOTICE-2025-MEMORIAL"),
        // 2025-06-19 - T1 - IFUS-NOTICE-2025-JUNETEENTH - Juneteenth.
        (2025, 6, 19, Closed, T1, "IFUS-NOTICE-2025-JUNETEENTH"),
        // 2025-07-04 - T1 - IFUS-CAL-2025 - Independence Day.
        (2025, 7, 4, Closed, T1, "IFUS-CAL-2025"),
        // 2025-08-25 - T1 - IFUS-NOTICE-2025-LBMA-AUG25 - London bank holiday:
        // late open at 07:30 NY.
        (2025, 8, 25, late_open(7 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2025-LBMA-AUG25"),
        // 2025-09-01 - T1 - IFUS-NOTICE-2025-LABORDAY - Labor Day.
        (2025, 9, 1, Closed, T1, "IFUS-NOTICE-2025-LABORDAY"),
        // 2025-11-27 - T1 - IFUS-NOTICE-2025-THANKSGIVING - Thanksgiving Day.
        (2025, 11, 27, Closed, T1, "IFUS-NOTICE-2025-THANKSGIVING"),
        // 2025-12-24 - T1 - IFUS-NOTICE-2025-CHRISTMAS - early close at 1:05
        // pm NY, shared with Cotton, Coffee and FCOJ; TAS ends 1:00 pm.
        (2025, 12, 24, early_close(13 * 3_600 + 5 * 60), T1, "IFUS-NOTICE-2025-CHRISTMAS"),
        // 2025-12-25 - T1 - IFUS-CAL-2025 - Christmas Day.
        (2025, 12, 25, Closed, T1, "IFUS-CAL-2025"),
        // 2025-12-26 - T1 - IFUS-NOTICE-2025-CHRISTMAS - late open at 7:30 am
        // NY for Cocoa; regular close times for all products.
        (2025, 12, 26, late_open(7 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2025-CHRISTMAS"),
        // 2026-01-01 - T1 - IFUS-CAL-2026 - New Year's Day.
        (2026, 1, 1, Closed, T1, "IFUS-CAL-2026"),
        // 2026-01-19 - T1 - IFUS-CAL-2026 - Martin Luther King Day.
        (2026, 1, 19, Closed, T1, "IFUS-CAL-2026"),
        // 2026-02-16 - T1 - IFUS-CAL-2026 - Presidents Day.
        (2026, 2, 16, Closed, T1, "IFUS-CAL-2026"),
        // 2026-04-03 - T1 - IFUS-NOTICE-2026-GOODFRIDAY - Good Friday.
        (2026, 4, 3, Closed, T1, "IFUS-NOTICE-2026-GOODFRIDAY"),
        // 2026-04-06 - T1 - IFUS-NOTICE-2026-GOODFRIDAY - Easter Monday late
        // open at 07:30 NY; regular hours for every other contract.
        (2026, 4, 6, late_open(7 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2026-GOODFRIDAY"),
        // 2026-05-25 - T1 - IFUS-NOTICE-2026-MEMORIAL - Memorial Day.
        (2026, 5, 25, Closed, T1, "IFUS-NOTICE-2026-MEMORIAL"),
        // 2026-06-19 - T1 - IFUS-NOTICE-2026-JUNETEENTH - Juneteenth.
        (2026, 6, 19, Closed, T1, "IFUS-NOTICE-2026-JUNETEENTH"),
        // 2026-07-03 - T1 - IFUS-NOTICE-2026-INDEPENDENCE - Independence Day observed.
        (2026, 7, 3, Closed, T1, "IFUS-NOTICE-2026-INDEPENDENCE"),
        // 2026-09-07 - T1 - IFUS-NOTICE-2026-LABORDAY - Labor Day.
        (2026, 9, 7, Closed, T1, "IFUS-NOTICE-2026-LABORDAY"),
        // 2026-10-26 - T1 - IFUS-NOTICE-2026-DST-END - BST-end week, day 1 of
        // 5: open moves to 05:45 NY; the daily settlement window moves to
        // 12:48-12:50 pm, which is a calculation window, not a session
        // boundary, so no row states it; close, Pre-Open and everything else
        // unchanged as printed in NY local time.
        (2026, 10, 26, late_open(5 * 3_600 + 45 * 60), T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-27 - T1 - IFUS-NOTICE-2026-DST-END - BST-end week, day 2 of 5.
        (2026, 10, 27, late_open(5 * 3_600 + 45 * 60), T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-28 - T1 - IFUS-NOTICE-2026-DST-END - BST-end week, day 3 of 5.
        (2026, 10, 28, late_open(5 * 3_600 + 45 * 60), T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-29 - T1 - IFUS-NOTICE-2026-DST-END - BST-end week, day 4 of 5.
        (2026, 10, 29, late_open(5 * 3_600 + 45 * 60), T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-30 - T1 - IFUS-NOTICE-2026-DST-END - BST-end week, day 5 of
        // 5; the window reverts to the normal times afterwards.
        (2026, 10, 30, late_open(5 * 3_600 + 45 * 60), T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-11-26 - T1 - IFUS-CAL-2026 - Thanksgiving Day.
        (2026, 11, 26, Closed, T1, "IFUS-CAL-2026"),
        // 2026-12-24 - T1 - IFUS-NOTICE-2026-CHRISTMAS - early close at
        // 1:05 pm NY, shared with Cotton, Coffee and FCOJ; TAS trading for
        // Cotton and FCOJ ends at 1:00 pm.
        (2026, 12, 24, early_close(13 * 3_600 + 5 * 60), T1, "IFUS-NOTICE-2026-CHRISTMAS"),
        // 2026-12-25 - T1 - IFUS-CAL-2026 - Christmas Day.
        (2026, 12, 25, Closed, T1, "IFUS-CAL-2026"),
        // 2026-12-28 - T1 - IFUS-NOTICE-2026-CHRISTMAS - Monday matching and
        // the shortened Thursday queue, dated by the following session it feeds.
        (2026, 12, 28, ReplacementBlocks(&COFFEE_COCOA_CHRISTMAS_REOPEN_BLOCKS), T1, "IFUS-NOTICE-2026-CHRISTMAS"),
        // 2027-01-01 - T1 - IFUS-NOTICE-2027-NEWYEAR - New Year's Day.
        (2027, 1, 1, Closed, T1, "IFUS-NOTICE-2027-NEWYEAR"),
        // 2027-01-18 - T1 - IFUS-NOTICE-2027-MLK - Martin Luther King Day.
        (2027, 1, 18, Closed, T1, "IFUS-NOTICE-2027-MLK"),
        // 2027-02-15 - T1 - IFUS-CAL-2027 - Presidents Day.
        (2027, 2, 15, Closed, T1, "IFUS-CAL-2027"),
        // 2027-03-26 - T1 - IFUS-CAL-2027 - Good Friday.
        (2027, 3, 26, Closed, T1, "IFUS-CAL-2027"),
        // 2027-05-31 - T1 - IFUS-CAL-2027 - Memorial Day.
        (2027, 5, 31, Closed, T1, "IFUS-CAL-2027"),
        // 2027-06-18 - T1 - IFUS-CAL-2027 - Juneteenth.
        (2027, 6, 18, Closed, T1, "IFUS-CAL-2027"),
        // 2027-07-05 - T1 - IFUS-CAL-2027 - Independence Day observed.
        (2027, 7, 5, Closed, T1, "IFUS-CAL-2027"),
        // 2027-09-06 - T1 - IFUS-CAL-2027 - Labor Day.
        (2027, 9, 6, Closed, T1, "IFUS-CAL-2027"),
        // 2027-11-25 - T1 - IFUS-CAL-2027 - Thanksgiving Day.
        (2027, 11, 25, Closed, T1, "IFUS-CAL-2027"),
        // 2027-12-24 - T1 - IFUS-CAL-2027 - Christmas Day observed.
        (2027, 12, 24, Closed, T1, "IFUS-CAL-2027"),
    ],
};

/// FCOJ: the softs calendar group without the Easter Monday late open, which
/// the Good Friday notice gives to Sugar, Coffee and Cocoa only.
// Evidence: docs/evidence/ice_us_orange_juice.md
pub(crate) static ORANGE_JUICE: &HolidayTable = holidays! {
    coverage: [(2025, 1, 1) ..= (2028, 1, 3)],
    rows: [
        // 2025-01-01 - T1 - IFUS-CAL-2025 - New Year's Day.
        (2025, 1, 1, Closed, T1, "IFUS-CAL-2025"),
        // 2025-01-20 - T1 - IFUS-NOTICE-2025-MLK - Martin Luther King Day.
        (2025, 1, 20, Closed, T1, "IFUS-NOTICE-2025-MLK"),
        // 2025-02-17 - T1 - IFUS-NOTICE-2025-PRESIDENTS - Presidents Day.
        (2025, 2, 17, Closed, T1, "IFUS-NOTICE-2025-PRESIDENTS"),
        // 2025-04-18 - T1 - IFUS-NOTICE-2025-GOODFRIDAY - Good Friday.
        (2025, 4, 18, Closed, T1, "IFUS-NOTICE-2025-GOODFRIDAY"),
        // 2025-05-26 - T1 - IFUS-NOTICE-2025-MEMORIAL - Memorial Day.
        (2025, 5, 26, Closed, T1, "IFUS-NOTICE-2025-MEMORIAL"),
        // 2025-06-19 - T1 - IFUS-NOTICE-2025-JUNETEENTH - Juneteenth.
        (2025, 6, 19, Closed, T1, "IFUS-NOTICE-2025-JUNETEENTH"),
        // 2025-07-04 - T1 - IFUS-CAL-2025 - Independence Day.
        (2025, 7, 4, Closed, T1, "IFUS-CAL-2025"),
        // 2025-09-01 - T1 - IFUS-NOTICE-2025-LABORDAY - Labor Day.
        (2025, 9, 1, Closed, T1, "IFUS-NOTICE-2025-LABORDAY"),
        // 2025-11-27 - T1 - IFUS-NOTICE-2025-THANKSGIVING - Thanksgiving Day.
        (2025, 11, 27, Closed, T1, "IFUS-NOTICE-2025-THANKSGIVING"),
        // 2025-11-28 - T1 - IFUS-NOTICE-2025-THANKSGIVING - FCOJ early close
        // at 13:30 NY; Sugar, Coffee and Cocoa keep regular hours.
        (2025, 11, 28, early_close(13 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2025-THANKSGIVING"),
        // 2025-12-24 - T1 - IFUS-NOTICE-2025-CHRISTMAS - early close at 1:05
        // pm NY, shared with Cotton, Coffee and Cocoa; TAS ends 1:00 pm.
        (2025, 12, 24, early_close(13 * 3_600 + 5 * 60), T1, "IFUS-NOTICE-2025-CHRISTMAS"),
        // 2025-12-25 - T1 - IFUS-CAL-2025 - Christmas Day.
        (2025, 12, 25, Closed, T1, "IFUS-CAL-2025"),
        // 2025-12-26 - T1 - IFUS-NOTICE-2025-CHRISTMAS - the notice prints a
        // regular open for FCOJ and regular close times for all products, so
        // the date is audited normal and carries no row.
        // 2026-01-01 - T1 - IFUS-CAL-2026 - New Year's Day.
        (2026, 1, 1, Closed, T1, "IFUS-CAL-2026"),
        // 2026-01-19 - T1 - IFUS-CAL-2026 - Martin Luther King Day.
        (2026, 1, 19, Closed, T1, "IFUS-CAL-2026"),
        // 2026-02-16 - T1 - IFUS-CAL-2026 - Presidents Day.
        (2026, 2, 16, Closed, T1, "IFUS-CAL-2026"),
        // 2026-04-03 - T1 - IFUS-NOTICE-2026-GOODFRIDAY - Good Friday.
        (2026, 4, 3, Closed, T1, "IFUS-NOTICE-2026-GOODFRIDAY"),
        // 2026-05-25 - T1 - IFUS-NOTICE-2026-MEMORIAL - Memorial Day.
        (2026, 5, 25, Closed, T1, "IFUS-NOTICE-2026-MEMORIAL"),
        // 2026-06-19 - T1 - IFUS-NOTICE-2026-JUNETEENTH - Juneteenth.
        (2026, 6, 19, Closed, T1, "IFUS-NOTICE-2026-JUNETEENTH"),
        // 2026-07-03 - T1 - IFUS-NOTICE-2026-INDEPENDENCE - Independence Day observed.
        (2026, 7, 3, Closed, T1, "IFUS-NOTICE-2026-INDEPENDENCE"),
        // 2026-09-07 - T1 - IFUS-NOTICE-2026-LABORDAY - Labor Day.
        (2026, 9, 7, Closed, T1, "IFUS-NOTICE-2026-LABORDAY"),
        // 2026-11-26 - T1 - IFUS-CAL-2026 - Thanksgiving Day.
        (2026, 11, 26, Closed, T1, "IFUS-CAL-2026"),
        // 2026-11-27 - T1 - IFUS-NOTICE-2026-THANKSGIVING - early close at
        // 13:30 NY; regular hours otherwise.
        (2026, 11, 27, early_close(13 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2026-THANKSGIVING"),
        // 2026-12-24 - T1 - IFUS-NOTICE-2026-CHRISTMAS - early close at
        // 1:05 pm NY, shared with Cotton, Coffee and Cocoa; TAS trading for
        // Cotton and FCOJ ends at 1:00 pm.
        (2026, 12, 24, early_close(13 * 3_600 + 5 * 60), T1, "IFUS-NOTICE-2026-CHRISTMAS"),
        // 2026-12-25 - T1 - IFUS-CAL-2026 - Christmas Day.
        (2026, 12, 25, Closed, T1, "IFUS-CAL-2026"),
        // 2026-12-28 - T1 - IFUS-NOTICE-2026-CHRISTMAS - Monday matching and
        // the shortened Thursday queue, dated by the following session it feeds.
        (2026, 12, 28, ReplacementBlocks(&FCOJ_CHRISTMAS_REOPEN_BLOCKS), T1, "IFUS-NOTICE-2026-CHRISTMAS"),
        // 2027-01-01 - T1 - IFUS-NOTICE-2027-NEWYEAR - New Year's Day.
        (2027, 1, 1, Closed, T1, "IFUS-NOTICE-2027-NEWYEAR"),
        // 2027-01-18 - T1 - IFUS-NOTICE-2027-MLK - FCOJ closed on MLK Day.
        (2027, 1, 18, Closed, T1, "IFUS-NOTICE-2027-MLK"),
        // 2027-02-15 - T1 - IFUS-CAL-2027 - Presidents Day `open1`.
        (2027, 2, 15, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-03-26 - T1 - IFUS-CAL-2027 - Good Friday `open1`.
        (2027, 3, 26, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-05-31 - T1 - IFUS-CAL-2027 - Memorial Day `open1`.
        (2027, 5, 31, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-06-18 - T1 - IFUS-CAL-2027 - Juneteenth `open1`.
        (2027, 6, 18, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-07-05 - T1 - IFUS-CAL-2027 - Independence Day observed `open1`.
        (2027, 7, 5, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-09-06 - T1 - IFUS-CAL-2027 - Labor Day `open1`.
        (2027, 9, 6, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-11-25 - T1 - IFUS-CAL-2027 - Thanksgiving Day `open1`.
        (2027, 11, 25, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-12-24 - T1 - IFUS-CAL-2027 - Christmas Day observed.
        (2027, 12, 24, Closed, T1, "IFUS-CAL-2027"),
    ],
};

/// Cotton No. 2 holiday matching sessions and prior-business-day order-entry queues.
// Evidence: docs/evidence/ice_us_cotton.md
pub(crate) static COTTON: &HolidayTable = holidays! {
    coverage: [(2025, 1, 1) ..= (2028, 1, 3)],
    rows: [
        // 2025-01-01 - T1 - IFUS-CAL-2025 - New Year's Day.
        (2025, 1, 1, Closed, T1, "IFUS-CAL-2025"),
        // 2025-01-02 - T1 - IFUS-NOTICE-2025-NEWYEAR - prior business day’s post-close queue.
        (2025, 1, 2, ReplacementBlocks(&COTTON_MIDWEEK_REOPEN_BLOCKS), T1, "IFUS-NOTICE-2025-NEWYEAR"),
        // 2025-01-20 - T1 - IFUS-NOTICE-2025-MLK - Martin Luther King Day.
        (2025, 1, 20, Closed, T1, "IFUS-NOTICE-2025-MLK"),
        // 2025-01-21 - T1 - IFUS-NOTICE-2025-MLK - prior business day’s post-close queue.
        (2025, 1, 21, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-NOTICE-2025-MLK"),
        // 2025-02-17 - T1 - IFUS-NOTICE-2025-PRESIDENTS - Presidents Day.
        (2025, 2, 17, Closed, T1, "IFUS-NOTICE-2025-PRESIDENTS"),
        // 2025-02-18 - T1 - IFUS-NOTICE-2025-PRESIDENTS - prior business day’s post-close queue.
        (2025, 2, 18, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-NOTICE-2025-PRESIDENTS"),
        // 2025-04-18 - T1 - IFUS-NOTICE-2025-GOODFRIDAY - Good Friday.
        (2025, 4, 18, Closed, T1, "IFUS-NOTICE-2025-GOODFRIDAY"),
        // 2025-04-21 - T1 - IFUS-NOTICE-2025-GOODFRIDAY - prior business day’s post-close queue.
        (2025, 4, 21, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-NOTICE-2025-GOODFRIDAY"),
        // 2025-05-26 - T1 - IFUS-NOTICE-2025-MEMORIAL - Memorial Day.
        (2025, 5, 26, Closed, T1, "IFUS-NOTICE-2025-MEMORIAL"),
        // 2025-05-27 - T1 - IFUS-NOTICE-2025-MEMORIAL - prior business day’s post-close queue.
        (2025, 5, 27, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-NOTICE-2025-MEMORIAL"),
        // 2025-06-19 - T1 - IFUS-NOTICE-2025-JUNETEENTH - Juneteenth.
        (2025, 6, 19, Closed, T1, "IFUS-NOTICE-2025-JUNETEENTH"),
        // 2025-06-20 - T1 - IFUS-NOTICE-2025-JUNETEENTH - prior business day’s post-close queue.
        (2025, 6, 20, ReplacementBlocks(&COTTON_MIDWEEK_REOPEN_BLOCKS), T1, "IFUS-NOTICE-2025-JUNETEENTH"),
        // 2025-07-04 - T1 - IFUS-CAL-2025 - Independence Day.
        (2025, 7, 4, Closed, T1, "IFUS-CAL-2025"),
        // 2025-07-07 - T1 - IFUS-NOTICE-2025-INDEPENDENCE - prior business day’s post-close queue.
        (2025, 7, 7, ReplacementBlocks(&COTTON_INDEPENDENCE_REOPEN_BLOCKS), T1, "IFUS-NOTICE-2025-INDEPENDENCE"),
        // 2025-09-01 - T1 - IFUS-NOTICE-2025-LABORDAY - Labor Day.
        (2025, 9, 1, Closed, T1, "IFUS-NOTICE-2025-LABORDAY"),
        // 2025-09-02 - T1 - IFUS-NOTICE-2025-LABORDAY - prior business day’s post-close queue.
        (2025, 9, 2, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-NOTICE-2025-LABORDAY"),
        // 2025-11-27 - T1 - IFUS-NOTICE-2025-THANKSGIVING - Thanksgiving Day.
        (2025, 11, 27, Closed, T1, "IFUS-NOTICE-2025-THANKSGIVING"),
        // 2025-11-28 - T1 - IFUS-NOTICE-2025-THANKSGIVING - Cotton late open
        // at 08:00 NY and early close at 13:30 NY.
        (2025, 11, 28, ReplacementBlocks(&COTTON_THANKSGIVING_FRIDAY), T1, "IFUS-NOTICE-2025-THANKSGIVING"),
        // 2025-12-01 - T1 - IFUS-NOTICE-2025-THANKSGIVING - Friday post-close queue for Monday.
        (2025, 12, 1, ReplacementBlocks(&COTTON_AFTER_THANKSGIVING_BLOCKS), T1, "IFUS-NOTICE-2025-THANKSGIVING"),
        // 2025-12-24 - T1 - IFUS-NOTICE-2025-CHRISTMAS - early close at 1:05
        // pm NY; the notice also starts this eve's Post-Close Pre-Open 30
        // minutes after the close and ends it at 3:30 pm, an order-entry
        // instant the evidence file records beside this row.
        (2025, 12, 24, early_close(13 * 3_600 + 5 * 60), T1, "IFUS-NOTICE-2025-CHRISTMAS"),
        // 2025-12-25 - T1 - IFUS-CAL-2025 - Christmas Day.
        (2025, 12, 25, Closed, T1, "IFUS-CAL-2025"),
        // 2025-12-26 - T1 - IFUS-NOTICE-2025-CHRISTMAS - late open at 7:30 am
        // NY; regular close times for all products.
        (2025, 12, 26, ReplacementBlocks(&COTTON_CHRISTMAS_2025_REOPEN), T1, "IFUS-NOTICE-2025-CHRISTMAS"),
        // 2026-01-01 - T1 - IFUS-CAL-2026 - New Year's Day.
        (2026, 1, 1, Closed, T1, "IFUS-CAL-2026"),
        // 2026-01-02 - T1 - IFUS-NOTICE-2026-NEWYEAR - prior business day’s post-close queue.
        (2026, 1, 2, ReplacementBlocks(&COTTON_MIDWEEK_REOPEN_BLOCKS), T1, "IFUS-NOTICE-2026-NEWYEAR"),
        // 2026-01-19 - T1 - IFUS-CAL-2026 - Martin Luther King Day.
        (2026, 1, 19, Closed, T1, "IFUS-CAL-2026"),
        // 2026-01-20 - T1 - IFUS-NOTICE-2026-MLK - prior business day’s post-close queue.
        (2026, 1, 20, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-NOTICE-2026-MLK"),
        // 2026-02-16 - T1 - IFUS-CAL-2026 - Presidents Day.
        (2026, 2, 16, Closed, T1, "IFUS-CAL-2026"),
        // 2026-02-17 - T1 - IFUS-NOTICE-2026-PRESIDENTS - prior business day’s post-close queue.
        (2026, 2, 17, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-NOTICE-2026-PRESIDENTS"),
        // 2026-04-03 - T1 - IFUS-NOTICE-2026-GOODFRIDAY - Good Friday.
        (2026, 4, 3, Closed, T1, "IFUS-NOTICE-2026-GOODFRIDAY"),
        // 2026-04-06 - T1 - IFUS-NOTICE-2026-GOODFRIDAY - prior business day’s post-close queue.
        (2026, 4, 6, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-NOTICE-2026-GOODFRIDAY"),
        // 2026-05-25 - T1 - IFUS-NOTICE-2026-MEMORIAL - Memorial Day.
        (2026, 5, 25, Closed, T1, "IFUS-NOTICE-2026-MEMORIAL"),
        // 2026-05-26 - T1 - IFUS-NOTICE-2026-MEMORIAL - prior business day’s post-close queue.
        (2026, 5, 26, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-NOTICE-2026-MEMORIAL"),
        // 2026-06-19 - T1 - IFUS-NOTICE-2026-JUNETEENTH - Juneteenth.
        (2026, 6, 19, Closed, T1, "IFUS-NOTICE-2026-JUNETEENTH"),
        // 2026-06-22 - T1 - IFUS-NOTICE-2026-JUNETEENTH - prior business day’s post-close queue.
        (2026, 6, 22, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-NOTICE-2026-JUNETEENTH"),
        // 2026-07-03 - T1 - IFUS-NOTICE-2026-INDEPENDENCE - Independence Day observed.
        (2026, 7, 3, Closed, T1, "IFUS-NOTICE-2026-INDEPENDENCE"),
        // 2026-07-06 - T1 - IFUS-NOTICE-2026-INDEPENDENCE - prior business day’s post-close queue.
        (2026, 7, 6, ReplacementBlocks(&COTTON_INDEPENDENCE_REOPEN_BLOCKS), T1, "IFUS-NOTICE-2026-INDEPENDENCE"),
        // 2026-09-07 - T1 - IFUS-NOTICE-2026-LABORDAY - Labor Day.
        (2026, 9, 7, Closed, T1, "IFUS-NOTICE-2026-LABORDAY"),
        // 2026-09-08 - T1 - IFUS-NOTICE-2026-LABORDAY - prior business day’s post-close queue.
        (2026, 9, 8, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-NOTICE-2026-LABORDAY"),
        // 2026-11-26 - T1 - IFUS-CAL-2026 - Thanksgiving Day.
        (2026, 11, 26, Closed, T1, "IFUS-CAL-2026"),
        // 2026-11-27 - T1 - IFUS-NOTICE-2026-THANKSGIVING - late open at
        // 08:00 NY and early close at 13:30 NY; the notice also ends this
        // Friday's post-close pre-open at 15:30 NY, an order-entry instant
        // the evidence file records beside this row.
        (2026, 11, 27, ReplacementBlocks(&COTTON_THANKSGIVING_FRIDAY), T1, "IFUS-NOTICE-2026-THANKSGIVING"),
        // 2026-11-30 - T1 - IFUS-NOTICE-2026-THANKSGIVING - Friday post-close queue for Monday.
        (2026, 11, 30, ReplacementBlocks(&COTTON_AFTER_THANKSGIVING_BLOCKS), T1, "IFUS-NOTICE-2026-THANKSGIVING"),
        // 2026-12-24 - T1 - IFUS-NOTICE-2026-CHRISTMAS - early close at
        // 1:05 pm NY, shared with Coffee, Cocoa and FCOJ; the notice also
        // starts this eve's Post-Close Pre-Open 30 minutes after the close
        // and ends it at 3:30 pm, an order-entry instant the evidence file
        // records beside this row.
        (2026, 12, 24, early_close(13 * 3_600 + 5 * 60), T1, "IFUS-NOTICE-2026-CHRISTMAS"),
        // 2026-12-25 - T1 - IFUS-CAL-2026 - Christmas Day.
        (2026, 12, 25, Closed, T1, "IFUS-CAL-2026"),
        // 2026-12-28 - T1 - IFUS-NOTICE-2026-CHRISTMAS - Monday matching and
        // the shortened Thursday queue, dated by the following session it feeds.
        (2026, 12, 28, ReplacementBlocks(&COTTON_CHRISTMAS_REOPEN_BLOCKS), T1, "IFUS-NOTICE-2026-CHRISTMAS"),
        // 2027-01-01 - T1 - IFUS-NOTICE-2027-NEWYEAR - New Year's Day.
        (2027, 1, 1, Closed, T1, "IFUS-NOTICE-2027-NEWYEAR"),
        // 2027-01-04 - T1 - IFUS-NOTICE-2027-NEWYEAR - prior business day’s post-close queue (Dec 31 & Jan 4 Regular Hours).
        (2027, 1, 4, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-NOTICE-2027-NEWYEAR"),
        // 2027-01-18 - T1 - IFUS-NOTICE-2027-MLK - Martin Luther King Day.
        (2027, 1, 18, Closed, T1, "IFUS-NOTICE-2027-MLK"),
        // 2027-01-19 - T1 - IFUS-NOTICE-2027-MLK - prior business day’s post-close queue (Jan 15 & Jan 19 Regular Hours).
        (2027, 1, 19, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-NOTICE-2027-MLK"),
        // 2027-02-15 - T1 - IFUS-CAL-2027 - Presidents Day.
        (2027, 2, 15, Closed, T1, "IFUS-CAL-2027"),
        // 2027-02-16 - T1 - IFUS-CAL-2027 - prior business day’s post-close queue.
        (2027, 2, 16, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-CAL-2027"),
        // 2027-03-26 - T1 - IFUS-CAL-2027 - Good Friday.
        (2027, 3, 26, Closed, T1, "IFUS-CAL-2027"),
        // 2027-03-29 - T1 - IFUS-CAL-2027 - prior business day’s post-close queue.
        (2027, 3, 29, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-CAL-2027"),
        // 2027-05-31 - T1 - IFUS-CAL-2027 - Memorial Day.
        (2027, 5, 31, Closed, T1, "IFUS-CAL-2027"),
        // 2027-06-01 - T1 - IFUS-CAL-2027 - prior business day’s post-close queue.
        (2027, 6, 1, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-CAL-2027"),
        // 2027-06-18 - T1 - IFUS-CAL-2027 - Juneteenth.
        (2027, 6, 18, Closed, T1, "IFUS-CAL-2027"),
        // 2027-06-21 - T1 - IFUS-CAL-2027 - prior business day’s post-close queue.
        (2027, 6, 21, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-CAL-2027"),
        // 2027-07-05 - T1 - IFUS-CAL-2027 - Independence Day observed.
        (2027, 7, 5, Closed, T1, "IFUS-CAL-2027"),
        // 2027-07-06 - T1 - IFUS-CAL-2027 - prior business day’s post-close queue.
        (2027, 7, 6, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-CAL-2027"),
        // 2027-09-06 - T1 - IFUS-CAL-2027 - Labor Day.
        (2027, 9, 6, Closed, T1, "IFUS-CAL-2027"),
        // 2027-09-07 - T1 - IFUS-CAL-2027 - prior business day’s post-close queue.
        (2027, 9, 7, ReplacementBlocks(&COTTON_HOLIDAY_WEEKEND_BLOCKS), T1, "IFUS-CAL-2027"),
        // 2027-11-24 - T1 - IFUS-CAL-2027 - Thanksgiving post-close queue timetable pending.
        (2027, 11, 24, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-11-25 - T1 - IFUS-CAL-2027 - Thanksgiving Day.
        (2027, 11, 25, Closed, T1, "IFUS-CAL-2027"),
        // 2027-11-26 - T1 - IFUS-CAL-2027 - Thanksgiving Friday timetable pending.
        (2027, 11, 26, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-11-29 - T1 - IFUS-CAL-2027 - prior Cotton post-close queue timetable pending.
        (2027, 11, 29, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-12-23 - T1 - IFUS-CAL-2027 - Christmas post-close queue timetable pending.
        (2027, 12, 23, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-12-24 - T1 - IFUS-CAL-2027 - Christmas Day observed.
        (2027, 12, 24, Closed, T1, "IFUS-CAL-2027"),
        // 2027-12-27 - T1 - IFUS-CAL-2027 - Boxing Day reopening time pending.
        (2027, 12, 27, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-12-28 - T1 - IFUS-CAL-2027 - prior Cotton post-close queue timetable pending.
        (2027, 12, 28, Unsourced, T1, "IFUS-CAL-2027"),
    ],
};

/// NYSE FANG+ Index futures, the family the `ice_us` key names.
///
/// ICE prints FANG+ inside an `NYSE ... Index` bullet, at the same instant as
/// NYSE Stock Index, on every notice that names it at all; the interpretive
/// step that carries that reading to the notices which do not spell it out is
/// recorded per year in the evidence file. Five 2025 notices name it
/// explicitly — Juneteenth, Labor Day, Independence Day, the revised
/// Thanksgiving notice and the 2024-12-30 National Day of Mourning notice —
/// the 2025 Christmas notice names it in its `MSCI Stock Index, NYSE FANG+TM
/// Index` bullet, and the 2026 New Year's notice names it in the 2025-12-31
/// column. The mourning notice is also the one that names the crate's own
/// contract, `Micro NYSE FANG+` / `FNG`, which is why its 09:30 NY close is
/// this family's row rather than the group header's.
// Evidence: docs/evidence/ice_us.md
pub(crate) static FANG: &HolidayTable = holidays! {
    coverage: [(2025, 1, 1) ..= (2028, 1, 3)],
    rows: [
        // 2025-01-01 - T1 - IFUS-CAL-2025 - New Year's Day.
        (2025, 1, 1, Closed, T1, "IFUS-CAL-2025"),
        // 2025-01-09 - T1 - IFUS-NOTICE-2025-MOMENT-OF-SILENCE - National Day of
        // Mourning: Micro NYSE FANG+, contract symbol FNG, ends at 09:30 NY; the
        // notice's 13:15 NY list is SOFR and mortgage, which no crate identity
        // models. No parentheses in these comments: the evidence fence parses
        // every parenthesised group in this block as a holiday row.
        (2025, 1, 9, early_close(9 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2025-MOMENT-OF-SILENCE"),
        // 2025-01-20 - T1 - IFUS-NOTICE-2025-MLK - early close 13:00 NY.
        (2025, 1, 20, early_close(13 * 3_600), T1, "IFUS-NOTICE-2025-MLK"),
        // 2025-02-17 - T1 - IFUS-NOTICE-2025-PRESIDENTS - early close 13:00 NY.
        (2025, 2, 17, early_close(13 * 3_600), T1, "IFUS-NOTICE-2025-PRESIDENTS"),
        // 2025-04-18 - T1 - IFUS-NOTICE-2025-GOODFRIDAY - closed, where 2026-04-03
        // is a late open and an early close.
        (2025, 4, 18, Closed, T1, "IFUS-NOTICE-2025-GOODFRIDAY"),
        // 2025-05-26 - T1 - IFUS-NOTICE-2025-MEMORIAL - early close 13:00 NY.
        (2025, 5, 26, early_close(13 * 3_600), T1, "IFUS-NOTICE-2025-MEMORIAL"),
        // 2025-06-19 - T1 - IFUS-NOTICE-2025-JUNETEENTH - early close 13:00 NY.
        (2025, 6, 19, early_close(13 * 3_600), T1, "IFUS-NOTICE-2025-JUNETEENTH"),
        // 2025-07-03 - T1 - IFUS-NOTICE-2025-INDEPENDENCE - Early close 13:15
        // NY in the notice's own `NYSE FANG+TM Index` bullet; TAS ends 1:00 pm.
        (2025, 7, 3, early_close(13 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2025-INDEPENDENCE"),
        // 2025-07-04 - T1 - IFUS-NOTICE-2025-INDEPENDENCE - Early close 13:00 NY.
        (2025, 7, 4, early_close(13 * 3_600), T1, "IFUS-NOTICE-2025-INDEPENDENCE"),
        // 2025-09-01 - T1 - IFUS-NOTICE-2025-LABORDAY - early close 13:00 NY.
        (2025, 9, 1, early_close(13 * 3_600), T1, "IFUS-NOTICE-2025-LABORDAY"),
        // 2025-11-27 - T1 - IFUS-NOTICE-2025-THANKSGIVING - early close 13:00 NY.
        (2025, 11, 27, early_close(13 * 3_600), T1, "IFUS-NOTICE-2025-THANKSGIVING"),
        // 2025-11-28 - T1 - IFUS-NOTICE-2025-THANKSGIVING - early close 13:15 NY.
        (2025, 11, 28, early_close(13 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2025-THANKSGIVING"),
        // 2025-12-24 - T1 - IFUS-NOTICE-2025-CHRISTMAS - Early close 13:15 NY
        // in the notice's own `MSCI Stock Index, NYSE FANG+TM Index` bullet;
        // TAS ends 1:00 pm.
        (2025, 12, 24, early_close(13 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2025-CHRISTMAS"),
        // 2025-12-25 - T1 - IFUS-CAL-2025 - Christmas Day.
        (2025, 12, 25, Closed, T1, "IFUS-CAL-2025"),
        // 2025-12-26 - T1 - IFUS-NOTICE-2025-CHRISTMAS - the notice prints
        // `Regular Hours` for the family's bullet, so the date is audited
        // normal and carries no row.
        // 2026-01-01 - T1 - IFUS-CAL-2026 - New Year's Day.
        (2026, 1, 1, Closed, T1, "IFUS-CAL-2026"),
        // 2026-01-19 - T1 - IFUS-NOTICE-2026-MLK - early close 13:00 NY, the
        // `NYSE Stock Index` group's instant (interpretive step in the evidence
        // file; the `MSCI Stock Index` bullet prints the same 13:00).
        (2026, 1, 19, early_close(13 * 3_600), T1, "IFUS-NOTICE-2026-MLK"),
        // 2026-02-16 - T1 - IFUS-NOTICE-2026-PRESIDENTS - early close 13:00 NY,
        // the same bullet shape.
        (2026, 2, 16, early_close(13 * 3_600), T1, "IFUS-NOTICE-2026-PRESIDENTS"),
        // 2026-04-03 - T1 - IFUS-NOTICE-2026-GOODFRIDAY - late open 05:00 NY,
        // early close 09:15 NY, so the Thursday-evening leg does not run.
        (2026, 4, 3, late_open_and_early_close(5 * 3_600, 9 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2026-GOODFRIDAY"),
        // 2026-05-25 - T1 - IFUS-NOTICE-2026-MEMORIAL - early close 13:00 NY.
        (2026, 5, 25, early_close(13 * 3_600), T1, "IFUS-NOTICE-2026-MEMORIAL"),
        // 2026-06-19 - T1 - IFUS-NOTICE-2026-JUNETEENTH - early close 13:00 NY.
        (2026, 6, 19, early_close(13 * 3_600), T1, "IFUS-NOTICE-2026-JUNETEENTH"),
        // 2026-07-03 - T1 - IFUS-NOTICE-2026-INDEPENDENCE - early close 13:00 NY.
        (2026, 7, 3, early_close(13 * 3_600), T1, "IFUS-NOTICE-2026-INDEPENDENCE"),
        // 2026-09-07 - T1 - IFUS-NOTICE-2026-LABORDAY - early close 13:00 NY,
        // the one 2026 notice that names `NYSE FANG+` in that bullet.
        (2026, 9, 7, early_close(13 * 3_600), T1, "IFUS-NOTICE-2026-LABORDAY"),
        // 2026-11-26 - T1 - IFUS-NOTICE-2026-THANKSGIVING - early close 13:00
        // NY, the `NYSE Stock Index` group's instant.
        (2026, 11, 26, early_close(13 * 3_600), T1, "IFUS-NOTICE-2026-THANKSGIVING"),
        // 2026-11-27 - T1 - IFUS-NOTICE-2026-THANKSGIVING - early close 13:15 NY.
        (2026, 11, 27, early_close(13 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2026-THANKSGIVING"),
        // 2026-12-24 - T1 - IFUS-NOTICE-2026-CHRISTMAS - early close 13:15
        // NY, the NYSE Stock Indexes, FTSE Stock Index and MSCI Stock
        // Indexes bullet; TAS ends at 1:00 pm.
        (2026, 12, 24, early_close(13 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2026-CHRISTMAS"),
        // 2026-12-25 - T1 - IFUS-CAL-2026 - Christmas Day.
        (2026, 12, 25, Closed, T1, "IFUS-CAL-2026"),
        // 2026-12-28 - T1 - IFUS-NOTICE-2026-CHRISTMAS - the notice prints
        // Regular Hours for the stock-index bullet, so Boxing Day is audited
        // normal and carries no row.
        // 2027-01-01 - T1 - IFUS-NOTICE-2027-NEWYEAR - New Year's Day.
        (2027, 1, 1, Closed, T1, "IFUS-NOTICE-2027-NEWYEAR"),
        // 2027-01-18 - T1 - IFUS-NOTICE-2027-MLK - NYSE Stock Indexes early close 1:00 pm NY (TAS not held).
        (2027, 1, 18, early_close(13 * 3_600), T1, "IFUS-NOTICE-2027-MLK"),
        // 2027-02-15 - T1 - IFUS-CAL-2027 - Presidents Day `open1`.
        (2027, 2, 15, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-03-26 - T1 - IFUS-CAL-2027 - Good Friday `open1`.
        (2027, 3, 26, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-05-31 - T1 - IFUS-CAL-2027 - Memorial Day `open1`.
        (2027, 5, 31, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-06-18 - T1 - IFUS-CAL-2027 - Juneteenth `open1`.
        (2027, 6, 18, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-07-05 - T1 - IFUS-CAL-2027 - Independence Day observed `open1`.
        (2027, 7, 5, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-09-06 - T1 - IFUS-CAL-2027 - Labor Day `open1`.
        (2027, 9, 6, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-11-25 - T1 - IFUS-CAL-2027 - Thanksgiving Day `open1`.
        (2027, 11, 25, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-12-24 - T1 - IFUS-CAL-2027 - Christmas Day observed.
        (2027, 12, 24, Closed, T1, "IFUS-CAL-2027"),
        // 2027-12-27 - T1 - IFUS-CAL-2027 - Boxing Day observed `open1`.
        (2027, 12, 27, Unsourced, T1, "IFUS-CAL-2027"),
    ],
};

/// US Dollar Index futures, the family the `ice_us_dollar_index` key names.
///
/// ICE names `U.S. Dollar Index` in its own bullet on every 2025 and 2026
/// per-holiday notice, so no interpretive step carries these rows — including the rows that
/// are absent because ICE published regular hours for the family: Easter Monday
/// 2025, the July 3 eve 2025, Boxing Day 2025, MLK, Presidents Day, Memorial
/// Day, Juneteenth and Labor Day 2025, and MLK, Presidents Day and Labor Day
/// 2026. The 2026 MLK and Presidents Day bullets read `Regular Hours, TAS
/// trading will not be held`; the TAS suspension is a trade-type restriction,
/// not a session boundary (LAW-SESSION-NOT-EXPIRY).
// Evidence: docs/evidence/ice_us_dollar_index.md
pub(crate) static DOLLAR_INDEX: &HolidayTable = holidays! {
    coverage: [(2025, 1, 1) ..= (2028, 1, 3)],
    rows: [
        // 2025-01-01 - T1 - IFUS-CAL-2025 - New Year's Day.
        (2025, 1, 1, Closed, T1, "IFUS-CAL-2025"),
        // 2025-04-18 - T1 - IFUS-NOTICE-2025-GOODFRIDAY - closed; regular on
        // Easter Monday, where Sugar, Coffee and Cocoa open late.
        (2025, 4, 18, Closed, T1, "IFUS-NOTICE-2025-GOODFRIDAY"),
        // 2025-07-03 - T1 - IFUS-NOTICE-2025-INDEPENDENCE - the notice prints
        // `Regular Hours` for the family's Thursday column, so the eve is
        // audited normal and carries no row.
        // 2025-07-04 - T1 - IFUS-NOTICE-2025-INDEPENDENCE - Early close
        // 1:00 pm, TAS trading will not be held — 13:00 NY.
        (2025, 7, 4, early_close(13 * 3_600), T1, "IFUS-NOTICE-2025-INDEPENDENCE"),
        // 2025-11-27 - T1 - IFUS-NOTICE-2025-THANKSGIVING - early close 13:15 NY.
        (2025, 11, 27, early_close(13 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2025-THANKSGIVING"),
        // 2025-11-28 - T1 - IFUS-NOTICE-2025-THANKSGIVING - early close 13:15 NY.
        (2025, 11, 28, early_close(13 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2025-THANKSGIVING"),
        // 2025-12-24 - T1 - IFUS-NOTICE-2025-CHRISTMAS - Early close at
        // 1:45 pm, TAS ends at 1:00 pm — 13:45 NY.
        (2025, 12, 24, early_close(13 * 3_600 + 45 * 60), T1, "IFUS-NOTICE-2025-CHRISTMAS"),
        // 2025-12-25 - T1 - IFUS-CAL-2025 - Christmas Day.
        (2025, 12, 25, Closed, T1, "IFUS-CAL-2025"),
        // 2025-12-26 - T1 - IFUS-NOTICE-2025-CHRISTMAS - the notice prints
        // `Regular Hours` for the family's bullet, so the date is audited
        // normal and carries no row.
        // 2026-01-01 - T1 - IFUS-CAL-2026 - New Year's Day.
        (2026, 1, 1, Closed, T1, "IFUS-CAL-2026"),
        // 2026-01-19 - T1 - IFUS-NOTICE-2026-MLK - the notice prints `Regular
        // Hours, TAS trading will not be held`; no row.
        // 2026-02-16 - T1 - IFUS-NOTICE-2026-PRESIDENTS - `Regular Hours, TAS
        // trading will not be held`; no row.
        // 2026-04-03 - T1 - IFUS-NOTICE-2026-GOODFRIDAY - late open 05:00 NY,
        // early close 11:15 NY.
        (2026, 4, 3, late_open_and_early_close(5 * 3_600, 11 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2026-GOODFRIDAY"),
        // 2026-05-25 - T1 - IFUS-NOTICE-2026-MEMORIAL - early close 14:30 NY.
        (2026, 5, 25, early_close(14 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2026-MEMORIAL"),
        // 2026-06-19 - T1 - IFUS-NOTICE-2026-JUNETEENTH - early close 14:30 NY.
        (2026, 6, 19, early_close(14 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2026-JUNETEENTH"),
        // 2026-07-03 - T1 - IFUS-NOTICE-2026-INDEPENDENCE - early close 14:30 NY.
        (2026, 7, 3, early_close(14 * 3_600 + 30 * 60), T1, "IFUS-NOTICE-2026-INDEPENDENCE"),
        // 2026-11-26 - T1 - IFUS-NOTICE-2026-THANKSGIVING - early close 13:15
        // NY, TAS trading not held; the family's own group bullet.
        (2026, 11, 26, early_close(13 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2026-THANKSGIVING"),
        // 2026-11-27 - T1 - IFUS-NOTICE-2026-THANKSGIVING - early close 13:15 NY.
        (2026, 11, 27, early_close(13 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2026-THANKSGIVING"),
        // 2026-12-24 - T1 - IFUS-NOTICE-2026-CHRISTMAS - early close 13:15
        // NY, TAS ends at 1:00 pm — the year's own instant, earlier than
        // 2025's 1:45 pm.
        (2026, 12, 24, early_close(13 * 3_600 + 15 * 60), T1, "IFUS-NOTICE-2026-CHRISTMAS"),
        // 2026-12-25 - T1 - IFUS-CAL-2026 - Christmas Day.
        (2026, 12, 25, Closed, T1, "IFUS-CAL-2026"),
        // 2026-12-28 - T1 - IFUS-NOTICE-2026-CHRISTMAS - the notice prints
        // Regular Hours for the U.S. Dollar Index bullet, so Boxing Day is
        // audited normal and carries no row.
        // 2027-01-01 - T1 - IFUS-NOTICE-2027-NEWYEAR - New Year's Day.
        (2027, 1, 1, Closed, T1, "IFUS-NOTICE-2027-NEWYEAR"),
        // 2027-01-18 - T1 - IFUS-NOTICE-2027-MLK - U.S. Dollar Index prints "Regular Hours, TAS trading will not be held"; audited normal.
        // 2027-02-15 - T1 - IFUS-CAL-2027 - Presidents Day `open1`.
        (2027, 2, 15, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-03-26 - T1 - IFUS-CAL-2027 - Good Friday `open1`.
        (2027, 3, 26, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-05-31 - T1 - IFUS-CAL-2027 - Memorial Day `open1`.
        (2027, 5, 31, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-06-18 - T1 - IFUS-CAL-2027 - Juneteenth `open1`.
        (2027, 6, 18, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-07-05 - T1 - IFUS-CAL-2027 - Independence Day observed `open1`.
        (2027, 7, 5, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-09-06 - T1 - IFUS-CAL-2027 - Labor Day `open1`.
        (2027, 9, 6, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-11-25 - T1 - IFUS-CAL-2027 - Thanksgiving Day `open1`.
        (2027, 11, 25, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-12-24 - T1 - IFUS-CAL-2027 - Christmas Day observed.
        (2027, 12, 24, Closed, T1, "IFUS-CAL-2027"),
        // 2027-12-27 - T1 - IFUS-CAL-2027 - Boxing Day observed `open1`.
        (2027, 12, 27, Unsourced, T1, "IFUS-CAL-2027"),
    ],
};

/// The `iceus` venue table: the intersection of the seven ICE Futures U.S.
/// families the crate routes to the venue (design memo D17).
///
/// A date ships a scheduling row only where all seven tables those seven keys
/// select agree. In this window that is the seven full closures — 2025-01-01,
/// 2025-04-18, 2025-12-25, 2026-01-01, 2026-12-25, 2027-01-01 and 2027-12-24.
/// On every other special date the families disagree — the softs close while
/// the index families trade shortened hours, FANG+ closes early while every
/// other family trades a full session, and so on — so the venue ships
/// `Unsourced` rather than a row it cannot state or the silence that would
/// claim the date was audited normal.
// Evidence: docs/evidence/iceus.md
pub(crate) static VENUE: &HolidayTable = holidays! {
    coverage: [(2025, 1, 1) ..= (2028, 1, 3)],
    rows: [
        // 2025-01-01 - T1 - IFUS-CAL-2025 - New Year's Day, every family closed.
        (2025, 1, 1, Closed, T1, "IFUS-CAL-2025"),
        // 2025-01-02 - T1 - IFUS-NOTICE-2025-NEWYEAR - prior business day’s post-close queue.
        (2025, 1, 2, Unsourced, T1, "IFUS-NOTICE-2025-NEWYEAR"),
        // 2025-01-09 - T1 - IFUS-NOTICE-2025-MOMENT-OF-SILENCE - FANG+ ends at
        // 09:30 NY, the softs and the dollar index keep regular hours, so the
        // venue states no instant.
        (2025, 1, 9, Unsourced, T1, "IFUS-NOTICE-2025-MOMENT-OF-SILENCE"),
        // 2025-01-20 - T1 - IFUS-NOTICE-2025-MLK - softs closed, FANG+ early,
        // the dollar index regular.
        (2025, 1, 20, Unsourced, T1, "IFUS-NOTICE-2025-MLK"),
        // 2025-01-21 - T1 - IFUS-NOTICE-2025-MLK - Cotton carries its prior business day’s queue.
        (2025, 1, 21, Unsourced, T1, "IFUS-NOTICE-2025-MLK"),
        // 2025-02-17 - T1 - IFUS-NOTICE-2025-PRESIDENTS - softs closed, FANG+ early, the dollar index regular.
        (2025, 2, 17, Unsourced, T1, "IFUS-NOTICE-2025-PRESIDENTS"),
        // 2025-02-18 - T1 - IFUS-NOTICE-2025-PRESIDENTS - Cotton carries its prior business day’s queue.
        (2025, 2, 18, Unsourced, T1, "IFUS-NOTICE-2025-PRESIDENTS"),
        // 2025-04-18 - T1 - IFUS-NOTICE-2025-GOODFRIDAY - Good Friday, every family closed.
        (2025, 4, 18, Closed, T1, "IFUS-NOTICE-2025-GOODFRIDAY"),
        // 2025-04-21 - T1 - IFUS-NOTICE-2025-GOODFRIDAY - three softs late; Cotton carries Thursday’s queue.
        (2025, 4, 21, Unsourced, T1, "IFUS-NOTICE-2025-GOODFRIDAY"),
        // 2025-05-05 - T1 - IFUS-NOTICE-2025-LBMA-MAY05 - three softs late, the rest regular.
        (2025, 5, 5, Unsourced, T1, "IFUS-NOTICE-2025-LBMA-MAY05"),
        // 2025-05-26 - T1 - IFUS-NOTICE-2025-MEMORIAL - softs closed, FANG+ early, the dollar index regular.
        (2025, 5, 26, Unsourced, T1, "IFUS-NOTICE-2025-MEMORIAL"),
        // 2025-05-27 - T1 - IFUS-NOTICE-2025-MEMORIAL - Cotton carries its prior business day’s queue.
        (2025, 5, 27, Unsourced, T1, "IFUS-NOTICE-2025-MEMORIAL"),
        // 2025-06-19 - T1 - IFUS-NOTICE-2025-JUNETEENTH - softs closed, FANG+ early, the dollar index regular.
        (2025, 6, 19, Unsourced, T1, "IFUS-NOTICE-2025-JUNETEENTH"),
        // 2025-06-20 - T1 - IFUS-NOTICE-2025-JUNETEENTH - prior business day’s post-close queue.
        (2025, 6, 20, Unsourced, T1, "IFUS-NOTICE-2025-JUNETEENTH"),
        // 2025-07-03 - T1 - IFUS-NOTICE-2025-INDEPENDENCE - FANG+ early 13:15,
        // every other family regular.
        (2025, 7, 3, Unsourced, T1, "IFUS-NOTICE-2025-INDEPENDENCE"),
        // 2025-07-04 - T1 - IFUS-NOTICE-2025-INDEPENDENCE - softs and FCOJ
        // closed, the index families early at 13:00.
        (2025, 7, 4, Unsourced, T1, "IFUS-NOTICE-2025-INDEPENDENCE"),
        // 2025-07-07 - T1 - IFUS-NOTICE-2025-INDEPENDENCE - Cotton late at
        // 08:00, every other family regular.
        (2025, 7, 7, Unsourced, T1, "IFUS-NOTICE-2025-INDEPENDENCE"),
        // 2025-08-25 - T1 - IFUS-NOTICE-2025-LBMA-AUG25 - three softs late, the rest regular.
        (2025, 8, 25, Unsourced, T1, "IFUS-NOTICE-2025-LBMA-AUG25"),
        // 2025-09-01 - T1 - IFUS-NOTICE-2025-LABORDAY - softs closed, FANG+ early,
        // the dollar index regular.
        (2025, 9, 1, Unsourced, T1, "IFUS-NOTICE-2025-LABORDAY"),
        // 2025-09-02 - T1 - IFUS-NOTICE-2025-LABORDAY - Cotton carries its prior business day’s queue.
        (2025, 9, 2, Unsourced, T1, "IFUS-NOTICE-2025-LABORDAY"),
        // 2025-11-27 - T1 - IFUS-NOTICE-2025-THANKSGIVING - softs closed, FANG+ 13:00,
        // the dollar index 13:15.
        (2025, 11, 27, Unsourced, T1, "IFUS-NOTICE-2025-THANKSGIVING"),
        // 2025-11-28 - T1 - IFUS-NOTICE-2025-THANKSGIVING - Cotton late and early,
        // FCOJ early, the index families early at their own instants.
        (2025, 11, 28, Unsourced, T1, "IFUS-NOTICE-2025-THANKSGIVING"),
        // 2025-12-01 - T1 - IFUS-NOTICE-2025-THANKSGIVING - Friday post-close queue for Monday.
        (2025, 12, 1, Unsourced, T1, "IFUS-NOTICE-2025-THANKSGIVING"),
        // 2025-12-24 - T1 - IFUS-NOTICE-2025-CHRISTMAS - Cotton, Coffee, Cocoa
        // and FCOJ early at 13:05, Sugar 11/16 regular, FANG+ 13:15, the
        // dollar index 13:45.
        (2025, 12, 24, Unsourced, T1, "IFUS-NOTICE-2025-CHRISTMAS"),
        // 2025-12-25 - T1 - IFUS-CAL-2025 - Christmas Day, every family closed.
        (2025, 12, 25, Closed, T1, "IFUS-CAL-2025"),
        // 2025-12-26 - T1 - IFUS-NOTICE-2025-CHRISTMAS - Coffee, Cocoa, Cotton
        // and Sugar 11 late at 07:30, FCOJ and Sugar 16 and the index families
        // regular.
        (2025, 12, 26, Unsourced, T1, "IFUS-NOTICE-2025-CHRISTMAS"),
        // 2026-01-01 - T1 - IFUS-CAL-2026 - New Year's Day, every family closed.
        (2026, 1, 1, Closed, T1, "IFUS-CAL-2026"),
        // 2026-01-02 - T1 - IFUS-NOTICE-2026-NEWYEAR - prior business day’s post-close queue.
        (2026, 1, 2, Unsourced, T1, "IFUS-NOTICE-2026-NEWYEAR"),
        // 2026-01-19 - T1 - IFUS-NOTICE-2026-MLK - softs closed, FANG+ early
        // 13:00, the dollar index regular.
        (2026, 1, 19, Unsourced, T1, "IFUS-NOTICE-2026-MLK"),
        // 2026-01-20 - T1 - IFUS-NOTICE-2026-MLK - Cotton carries its prior business day’s queue.
        (2026, 1, 20, Unsourced, T1, "IFUS-NOTICE-2026-MLK"),
        // 2026-02-16 - T1 - IFUS-NOTICE-2026-PRESIDENTS - softs and Canola
        // closed, FANG+ early 13:00, the dollar index regular.
        (2026, 2, 16, Unsourced, T1, "IFUS-NOTICE-2026-PRESIDENTS"),
        // 2026-02-17 - T1 - IFUS-NOTICE-2026-PRESIDENTS - Cotton carries its prior business day’s queue.
        (2026, 2, 17, Unsourced, T1, "IFUS-NOTICE-2026-PRESIDENTS"),
        // 2026-04-03 - T1 - IFUS-NOTICE-2026-GOODFRIDAY - softs closed, index
        // families on a late open and an early close.
        (2026, 4, 3, Unsourced, T1, "IFUS-NOTICE-2026-GOODFRIDAY"),
        // 2026-04-06 - T1 - IFUS-NOTICE-2026-GOODFRIDAY - three softs late; Cotton carries Thursday’s queue.
        (2026, 4, 6, Unsourced, T1, "IFUS-NOTICE-2026-GOODFRIDAY"),
        // 2026-05-25 - T1 - IFUS-NOTICE-2026-MEMORIAL - softs closed, index families early.
        (2026, 5, 25, Unsourced, T1, "IFUS-NOTICE-2026-MEMORIAL"),
        // 2026-05-26 - T1 - IFUS-NOTICE-2026-MEMORIAL - Cotton carries its prior business day’s queue.
        (2026, 5, 26, Unsourced, T1, "IFUS-NOTICE-2026-MEMORIAL"),
        // 2026-06-19 - T1 - IFUS-NOTICE-2026-JUNETEENTH - softs closed, index families early.
        (2026, 6, 19, Unsourced, T1, "IFUS-NOTICE-2026-JUNETEENTH"),
        // 2026-06-22 - T1 - IFUS-NOTICE-2026-JUNETEENTH - Cotton carries its prior business day’s queue.
        (2026, 6, 22, Unsourced, T1, "IFUS-NOTICE-2026-JUNETEENTH"),
        // 2026-07-03 - T1 - IFUS-NOTICE-2026-INDEPENDENCE - softs closed, index families early.
        (2026, 7, 3, Unsourced, T1, "IFUS-NOTICE-2026-INDEPENDENCE"),
        // 2026-07-06 - T1 - IFUS-NOTICE-2026-INDEPENDENCE - Cotton late, the rest regular.
        (2026, 7, 6, Unsourced, T1, "IFUS-NOTICE-2026-INDEPENDENCE"),
        // 2026-09-07 - T1 - IFUS-NOTICE-2026-LABORDAY - softs closed, FANG+ early,
        // the dollar index regular.
        (2026, 9, 7, Unsourced, T1, "IFUS-NOTICE-2026-LABORDAY"),
        // 2026-09-08 - T1 - IFUS-NOTICE-2026-LABORDAY - Cotton carries its prior business day’s queue.
        (2026, 9, 8, Unsourced, T1, "IFUS-NOTICE-2026-LABORDAY"),
        // 2026-10-26 - T1 - IFUS-NOTICE-2026-DST-END - the three softs open
        // late at three different instants, the rest regular.
        (2026, 10, 26, Unsourced, T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-27 - T1 - IFUS-NOTICE-2026-DST-END - the three softs open late, the rest regular.
        (2026, 10, 27, Unsourced, T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-28 - T1 - IFUS-NOTICE-2026-DST-END - the three softs open late, the rest regular.
        (2026, 10, 28, Unsourced, T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-29 - T1 - IFUS-NOTICE-2026-DST-END - the three softs open late, the rest regular.
        (2026, 10, 29, Unsourced, T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-10-30 - T1 - IFUS-NOTICE-2026-DST-END - the three softs open late, the rest regular.
        (2026, 10, 30, Unsourced, T1, "IFUS-NOTICE-2026-DST-END"),
        // 2026-11-26 - T1 - IFUS-NOTICE-2026-THANKSGIVING - softs and Cotton and
        // FCOJ closed, FANG+ 13:00, the dollar index 13:15.
        (2026, 11, 26, Unsourced, T1, "IFUS-NOTICE-2026-THANKSGIVING"),
        // 2026-11-27 - T1 - IFUS-NOTICE-2026-THANKSGIVING - Cotton late and
        // early, FCOJ early, the softs regular, the index families early at
        // their own instants.
        (2026, 11, 27, Unsourced, T1, "IFUS-NOTICE-2026-THANKSGIVING"),
        // 2026-11-30 - T1 - IFUS-NOTICE-2026-THANKSGIVING - Friday post-close queue for Monday.
        (2026, 11, 30, Unsourced, T1, "IFUS-NOTICE-2026-THANKSGIVING"),
        // 2026-12-24 - T1 - IFUS-NOTICE-2026-CHRISTMAS - Coffee, Cotton,
        // Cocoa and FCOJ early at 13:05, Sugar 11/16 regular, FANG+ and the
        // dollar index early at 13:15.
        (2026, 12, 24, Unsourced, T1, "IFUS-NOTICE-2026-CHRISTMAS"),
        // 2026-12-25 - T1 - IFUS-CAL-2026 - Christmas Day, every family closed.
        (2026, 12, 25, Closed, T1, "IFUS-CAL-2026"),
        // 2026-12-28 - T1 - IFUS-NOTICE-2026-CHRISTMAS - Coffee, Cocoa,
        // Cotton and Sugar 11 open late at 08:00, FCOJ, Sugar 16 and the
        // index families regular.
        (2026, 12, 28, Unsourced, T1, "IFUS-NOTICE-2026-CHRISTMAS"),
        // 2027-01-01 - T1 - IFUS-NOTICE-2027-NEWYEAR - New Year's Day, every family closed.
        (2027, 1, 1, Closed, T1, "IFUS-NOTICE-2027-NEWYEAR"),
        // 2027-01-04 - T1 - IFUS-NOTICE-2027-NEWYEAR - Cotton carries its prior business day’s queue.
        (2027, 1, 4, Unsourced, T1, "IFUS-NOTICE-2027-NEWYEAR"),
        // 2027-01-18 - T1 - IFUS-NOTICE-2027-MLK - softs closed, NYSE Stock Indexes early close 13:00 NY, Dollar Index regular.
        (2027, 1, 18, Unsourced, T1, "IFUS-NOTICE-2027-MLK"),
        // 2027-01-19 - T1 - IFUS-NOTICE-2027-MLK - Cotton carries its prior business day’s queue.
        (2027, 1, 19, Unsourced, T1, "IFUS-NOTICE-2027-MLK"),
        // 2027-02-15 - T1 - IFUS-CAL-2027 - softs closed, index families `open1`.
        (2027, 2, 15, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-02-16 - T1 - IFUS-CAL-2027 - Cotton carries its prior business day’s queue.
        (2027, 2, 16, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-03-26 - T1 - IFUS-CAL-2027 - softs closed, index families `open1`.
        (2027, 3, 26, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-03-29 - T1 - IFUS-CAL-2027 - Cotton carries its prior business day’s queue.
        (2027, 3, 29, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-05-31 - T1 - IFUS-CAL-2027 - softs closed, index families `open1`.
        (2027, 5, 31, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-06-01 - T1 - IFUS-CAL-2027 - Cotton carries its prior business day’s queue.
        (2027, 6, 1, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-06-18 - T1 - IFUS-CAL-2027 - softs closed, index families `open1`.
        (2027, 6, 18, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-06-21 - T1 - IFUS-CAL-2027 - Cotton carries its prior business day’s queue.
        (2027, 6, 21, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-07-05 - T1 - IFUS-CAL-2027 - softs closed, index families `open1`.
        (2027, 7, 5, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-07-06 - T1 - IFUS-CAL-2027 - Cotton carries its prior business day’s queue.
        (2027, 7, 6, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-09-06 - T1 - IFUS-CAL-2027 - softs closed, index families `open1`.
        (2027, 9, 6, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-09-07 - T1 - IFUS-CAL-2027 - Cotton carries its prior business day’s queue.
        (2027, 9, 7, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-11-24 - T1 - IFUS-CAL-2027 - Thanksgiving post-close queue timetable pending.
        (2027, 11, 24, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-11-25 - T1 - IFUS-CAL-2027 - softs closed, index families `open1`.
        (2027, 11, 25, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-11-26 - T1 - IFUS-CAL-2027 - Thanksgiving Friday timetable pending.
        (2027, 11, 26, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-11-29 - T1 - IFUS-CAL-2027 - prior Cotton post-close queue timetable pending.
        (2027, 11, 29, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-12-23 - T1 - IFUS-CAL-2027 - Christmas post-close queue timetable pending.
        (2027, 12, 23, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-12-24 - T1 - IFUS-CAL-2027 - Christmas observed, every family closed.
        (2027, 12, 24, Closed, T1, "IFUS-CAL-2027"),
        // 2027-12-27 - T1 - IFUS-CAL-2027 - softs regular, index families `open1`.
        (2027, 12, 27, Unsourced, T1, "IFUS-CAL-2027"),
        // 2027-12-28 - T1 - IFUS-CAL-2027 - prior Cotton post-close queue timetable pending.
        (2027, 12, 28, Unsourced, T1, "IFUS-CAL-2027"),
    ],
};
