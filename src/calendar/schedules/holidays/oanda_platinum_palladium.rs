// SPDX-License-Identifier: MIT-0

//! OANDA platinum and palladium holidays, 2024-02-21..2027-01-26. Evidence: `docs/evidence/oanda_platinum_palladium.md`.

use super::fences::{early_close, late_open};
use crate::calendar::ExceptionBlock;

use super::{
    EvidenceTier::T1,
    HolidayKind::{Closed, ReplacementBlocks},
    HolidayTable, holidays,
};

// Evidence: docs/evidence/oanda_platinum_palladium.md
#[rustfmt::skip]
static GROUP_1800_REOPEN: [ExceptionBlock; 1] = [ExceptionBlock::regular(-1, 18 * 3_600, 16 * 3_600 + 59 * 60)];

#[rustfmt::skip]
static HOLY_THURSDAY: [ExceptionBlock; 1] = [ExceptionBlock::regular(-1, 18 * 3_600 + 60, 17 * 3_600)];

#[rustfmt::skip]
static THANKSGIVING_REOPEN: [ExceptionBlock; 1] = [ExceptionBlock::regular(-1, 18 * 3_600, 14 * 3_600 + 45 * 60)];

#[rustfmt::skip]
static MLK_2027_REOPEN: [ExceptionBlock; 1] = [ExceptionBlock::regular(-1, 18 * 3_600 + 60, 16 * 3_600 + 59 * 60)];

/// The book's built-in holiday rows and the window they were audited over.
// Evidence: docs/evidence/oanda_platinum_palladium.md
pub(crate) static TABLE: &HolidayTable = holidays! {
    coverage: [(2024, 2, 21) ..= (2027, 1, 26)],
    rows: [
        // 2024-03-29 - T1 - OANDA-UK-CARTER-2025-WAYBACK - Good Friday
        (2024, 3, 29, Closed, T1, "OANDA-UK-CARTER-2025-WAYBACK"),
        // 2024-05-27 - T1 - OANDA-UK-CARTER-2025-WAYBACK - Memorial Day 14:30 ET close
        (2024, 5, 27, early_close(14 * 3_600 + 30 * 60), T1, "OANDA-UK-CARTER-2025-WAYBACK"),
        // 2024-05-28 - T1 - OANDA-UK-CARTER-2025-WAYBACK - Memorial Day 18:00 ET reopen
        (2024, 5, 28, ReplacementBlocks(&GROUP_1800_REOPEN), T1, "OANDA-UK-CARTER-2025-WAYBACK"),
        // 2024-06-19 - T1 - OANDA-UK-CARTER-2025-WAYBACK - Juneteenth 14:30 ET close
        (2024, 6, 19, early_close(14 * 3_600 + 30 * 60), T1, "OANDA-UK-CARTER-2025-WAYBACK"),
        // 2024-06-20 - T1 - OANDA-UK-CARTER-2025-WAYBACK - Juneteenth 18:00 ET reopen
        (2024, 6, 20, ReplacementBlocks(&GROUP_1800_REOPEN), T1, "OANDA-UK-CARTER-2025-WAYBACK"),
        // 2024-07-04 - T1 - OANDA-UK-CARTER-2025-WAYBACK - Independence Day 14:30 ET close
        (2024, 7, 4, early_close(14 * 3_600 + 30 * 60), T1, "OANDA-UK-CARTER-2025-WAYBACK"),
        // 2024-07-05 - T1 - OANDA-UK-CARTER-2025-WAYBACK - Independence Day 18:00 ET reopen
        (2024, 7, 5, ReplacementBlocks(&GROUP_1800_REOPEN), T1, "OANDA-UK-CARTER-2025-WAYBACK"),
        // 2024-09-02 - T1 - OANDA-UK-CARTER-2025-WAYBACK - Labor Day 14:30 ET close
        (2024, 9, 2, early_close(14 * 3_600 + 30 * 60), T1, "OANDA-UK-CARTER-2025-WAYBACK"),
        // 2024-09-03 - T1 - OANDA-UK-CARTER-2025-WAYBACK - Labor Day 18:00 ET reopen
        (2024, 9, 3, ReplacementBlocks(&GROUP_1800_REOPEN), T1, "OANDA-UK-CARTER-2025-WAYBACK"),
        // 2024-11-28 - T1 - OANDA-UK-CARTER-2025-WAYBACK - Thanksgiving 14:30 ET close
        (2024, 11, 28, early_close(14 * 3_600 + 30 * 60), T1, "OANDA-UK-CARTER-2025-WAYBACK"),
        // 2024-11-29 - T1 - OANDA-UK-CARTER-2025-WAYBACK - Thanksgiving 18:00 ET reopen and 14:45 ET close
        (2024, 11, 29, ReplacementBlocks(&THANKSGIVING_REOPEN), T1, "OANDA-UK-CARTER-2025-WAYBACK"),
        // 2024-12-24 - T1 - OANDA-UK-CARTER-2025-WAYBACK - Christmas Eve 13:44 ET close
        (2024, 12, 24, early_close(13 * 3_600 + 44 * 60), T1, "OANDA-UK-CARTER-2025-WAYBACK"),
        // 2024-12-25 - T1 - OANDA-UK-CARTER-2025-WAYBACK - Christmas Day until evening reopen
        (2024, 12, 25, Closed, T1, "OANDA-UK-CARTER-2025-WAYBACK"),
        // 2024-12-26 - T1 - OANDA-UK-CARTER-2025-WAYBACK - Christmas Day 18:04 ET reopen
        (2024, 12, 26, late_open(18 * 3_600 + 4 * 60), T1, "OANDA-UK-CARTER-2025-WAYBACK"),
        // 2025-01-01 - T1 - OANDA-UK-HOLIDAYS - New Year's Day: US energies open late 18:04, Metals open late 18:04
        (2025, 1, 1, Closed, T1, "OANDA-UK-HOLIDAYS"),
        // 2025-01-02 - T1 - OANDA-UK-HOLIDAYS - New Year's Day evening reopen belongs to the following trade date
        (2025, 1, 2, late_open(18 * 3_600 + 4 * 60), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-01-20 - T1 - OANDA-UK-HOLIDAYS - MLK Day: printed group close
        (2025, 1, 20, early_close(14 * 3_600 + 30 * 60), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-01-21 - T1 - OANDA-UK-HOLIDAYS - Previous holiday reopens 18:00 ET
        (2025, 1, 21, ReplacementBlocks(&GROUP_1800_REOPEN), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-02-17 - T1 - OANDA-UK-HOLIDAYS - Presidents Day: closes 2.30 pm, reopens 6 pm
        (2025, 2, 17, early_close(14 * 3_600 + 30 * 60), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-02-18 - T1 - OANDA-UK-HOLIDAYS - Previous holiday reopens 18:00 ET
        (2025, 2, 18, ReplacementBlocks(&GROUP_1800_REOPEN), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-04-17 - T1 - OANDA-UK-HOLIDAYS - Holy Thursday: closes 17:00 ET
        (2025, 4, 17, ReplacementBlocks(&HOLY_THURSDAY), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-04-18 - T1 - OANDA-UK-HOLIDAYS - Good Friday: closed
        (2025, 4, 18, Closed, T1, "OANDA-UK-HOLIDAYS"),
        // 2025-05-26 - T1 - OANDA-UK-HOLIDAYS - Memorial Day: closes 2:30 PM, reopens 6:00 PM
        (2025, 5, 26, early_close(14 * 3_600 + 30 * 60), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-05-27 - T1 - OANDA-UK-HOLIDAYS - Previous holiday reopens 18:00 ET
        (2025, 5, 27, ReplacementBlocks(&GROUP_1800_REOPEN), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-06-19 - T1 - OANDA-UK-HOLIDAYS - Juneteenth: closes 2:30 PM, reopens 6:00 PM
        (2025, 6, 19, early_close(14 * 3_600 + 30 * 60), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-06-20 - T1 - OANDA-UK-HOLIDAYS - Previous holiday reopens 18:00 ET
        (2025, 6, 20, ReplacementBlocks(&GROUP_1800_REOPEN), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-07-04 - T1 - OANDA-UK-HOLIDAYS - Independence Day: closes 1 pm
        (2025, 7, 4, early_close(13 * 3_600), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-09-01 - T1 - OANDA-UK-HOLIDAYS - Labor Day: closes 2:30 PM, reopens 6:00 PM
        (2025, 9, 1, early_close(14 * 3_600 + 30 * 60), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-09-02 - T1 - OANDA-UK-HOLIDAYS - Previous holiday reopens 18:00 ET
        (2025, 9, 2, ReplacementBlocks(&GROUP_1800_REOPEN), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-11-27 - T1 - OANDA-UK-HOLIDAYS - Thanksgiving: closes 2:30 PM, reopens 6:00 PM
        (2025, 11, 27, early_close(14 * 3_600 + 30 * 60), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-11-28 - T1 - OANDA-UK-HOLIDAYS - Previous holiday reopens 18:00 ET; retain this trade date's printed close
        (2025, 11, 28, ReplacementBlocks(&THANKSGIVING_REOPEN), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-12-24 - T1 - OANDA-UK-HOLIDAYS - Christmas Eve: US energies close 13:44, Metals close 13:44
        (2025, 12, 24, early_close(13 * 3_600 + 44 * 60), T1, "OANDA-UK-HOLIDAYS"),
        // 2025-12-25 - T1 - OANDA-UK-HOLIDAYS - Christmas Day: US energies open 18:01, Metals open 18:01
        (2025, 12, 25, Closed, T1, "OANDA-UK-HOLIDAYS"),
        // 2026-01-01 - T1 - OANDA-UK-HOLIDAYS - New Year's Day: US energies open 18:01, Metals open 18:01
        (2026, 1, 1, Closed, T1, "OANDA-UK-HOLIDAYS"),
        // 2026-01-19 - T1 - OANDA-UK-HOLIDAYS - MLK Day: closes 14:29, reopens 18:01
        (2026, 1, 19, early_close(14 * 3_600 + 29 * 60), T1, "OANDA-UK-HOLIDAYS"),
        // 2026-02-16 - T1 - OANDA-UK-HOLIDAYS - Presidents Day: closes 14:29, reopens 18:01
        (2026, 2, 16, early_close(14 * 3_600 + 29 * 60), T1, "OANDA-UK-HOLIDAYS"),
        // 2026-04-03 - T1 - OANDA-UK-HOLIDAYS - Good Friday: US Energies and metals Closed
        (2026, 4, 3, Closed, T1, "OANDA-UK-HOLIDAYS"),
        // 2026-05-25 - T1 - OANDA-UK-HOLIDAYS - Memorial Day: closes 14:29, reopens 18:01
        (2026, 5, 25, early_close(14 * 3_600 + 29 * 60), T1, "OANDA-UK-HOLIDAYS"),
        // 2026-06-19 - T1 - OANDA-UK-HOLIDAYS - Juneteenth: closes 12:59
        (2026, 6, 19, early_close(12 * 3_600 + 59 * 60), T1, "OANDA-UK-HOLIDAYS"),
        // 2026-07-03 - T1 - OANDA-UK-HOLIDAYS - Independence Day: closes 12:59
        (2026, 7, 3, early_close(12 * 3_600 + 59 * 60), T1, "OANDA-UK-HOLIDAYS"),
        // 2026-09-07 - T1 - OANDA-UK-HOLIDAYS - Labor Day: closes 14:29, reopens 18:01
        (2026, 9, 7, early_close(14 * 3_600 + 29 * 60), T1, "OANDA-UK-HOLIDAYS"),
        // 2026-11-26 - T1 - OANDA-UK-HOLIDAYS-CURRENT-2026-12-11 - Closes at 14:29 ET
        (2026, 11, 26, early_close(14 * 3_600 + 29 * 60), T1, "OANDA-UK-HOLIDAYS-CURRENT-2026-12-11"),
        // 2026-11-27 - T1 - OANDA-UK-HOLIDAYS-CURRENT-2026-12-11 - Closes at 14:44 ET
        (2026, 11, 27, early_close(14 * 3_600 + 44 * 60), T1, "OANDA-UK-HOLIDAYS-CURRENT-2026-12-11"),
        // 2026-12-24 - T1 - OANDA-UK-HOLIDAYS-CURRENT-2026-12-11 - Closes at 13:44 ET
        (2026, 12, 24, early_close(13 * 3_600 + 44 * 60), T1, "OANDA-UK-HOLIDAYS-CURRENT-2026-12-11"),
        // 2026-12-25 - T1 - OANDA-UK-HOLIDAYS-CURRENT-2026-12-11 - Closed
        (2026, 12, 25, Closed, T1, "OANDA-UK-HOLIDAYS-CURRENT-2026-12-11"),
        // 2027-01-01 - T1 - OANDA-UK-HOLIDAYS-CURRENT-2026-12-11 - Closed
        (2027, 1, 1, Closed, T1, "OANDA-UK-HOLIDAYS-CURRENT-2026-12-11"),
        // 2027-01-18 - T1 - OANDA-UK-HOLIDAYS-CURRENT-2026-12-11 - Closes at 14:29 ET
        (2027, 1, 18, early_close(14 * 3_600 + 29 * 60), T1, "OANDA-UK-HOLIDAYS-CURRENT-2026-12-11"),
        // 2027-01-19 - T1 - OANDA-UK-HOLIDAYS-CURRENT-2026-12-11 - 18:01 ET reopening
        (2027, 1, 19, ReplacementBlocks(&MLK_2027_REOPEN), T1, "OANDA-UK-HOLIDAYS-CURRENT-2026-12-11"),
    ],
};
