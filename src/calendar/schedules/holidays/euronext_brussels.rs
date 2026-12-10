// SPDX-License-Identifier: MIT-0

//! Euronext Brussels cash holidays, 2026–2027.
//! See [evidence](../../../../../docs/evidence/euronext_brussels.md).

use super::EvidenceTier::T1;
use super::HolidayKind::{Closed, ReplacementBlocks, Unsourced};
use super::euronext_half_days::CENTRAL;
use super::{HolidayTable, holidays};

/// Brussels column of the operator cash-market calendar.
// Evidence: docs/evidence/euronext_brussels.md
pub(crate) static TABLE: &HolidayTable = holidays! {
    coverage: [(2026, 1, 1) ..= (2027, 12, 31)],
    rows: [
        // 2026-01-01 - T1 - EURONEXT-CASH-CALENDAR-CURRENT-2026-10-12 - Brussels cash calendar.
        (2026, 1, 1, Closed, T1, "EURONEXT-CASH-CALENDAR-CURRENT-2026-10-12"),
        // 2026-04-03 - T1 - EURONEXT-CASH-CALENDAR-CURRENT-2026-10-12 - Brussels cash calendar.
        (2026, 4, 3, Closed, T1, "EURONEXT-CASH-CALENDAR-CURRENT-2026-10-12"),
        // 2026-04-06 - T1 - EURONEXT-CASH-CALENDAR-CURRENT-2026-10-12 - Brussels cash calendar.
        (2026, 4, 6, Closed, T1, "EURONEXT-CASH-CALENDAR-CURRENT-2026-10-12"),
        // 2026-05-01 - T1 - EURONEXT-CASH-CALENDAR-CURRENT-2026-10-12 - Brussels cash calendar.
        (2026, 5, 1, Closed, T1, "EURONEXT-CASH-CALENDAR-CURRENT-2026-10-12"),
        // 2026-12-24 - T1 - EURONEXT-CASH-YEAR-END-2026 - principal-share half day.
        (2026, 12, 24, ReplacementBlocks(&CENTRAL), T1, "EURONEXT-CASH-YEAR-END-2026"),
        // 2026-12-25 - T1 - EURONEXT-CASH-CALENDAR-CURRENT-2026-10-12 - Brussels cash calendar.
        (2026, 12, 25, Closed, T1, "EURONEXT-CASH-CALENDAR-CURRENT-2026-10-12"),
        // 2026-12-31 - T1 - EURONEXT-CASH-YEAR-END-2026 - principal-share half day.
        (2026, 12, 31, ReplacementBlocks(&CENTRAL), T1, "EURONEXT-CASH-YEAR-END-2026"),
        // 2027-01-01 - T1 - EURONEXT-IF-2027 - Brussels cash calendar.
        (2027, 1, 1, Closed, T1, "EURONEXT-IF-2027"),
        // 2027-03-26 - T1 - EURONEXT-IF-2027 - Brussels cash calendar.
        (2027, 3, 26, Closed, T1, "EURONEXT-IF-2027"),
        // 2027-03-29 - T1 - EURONEXT-IF-2027 - Brussels cash calendar.
        (2027, 3, 29, Closed, T1, "EURONEXT-IF-2027"),
        // 2027-12-24 - T1 - EURONEXT-IF-2027 - Brussels prints `*Half
        // Trading Day` and the appendix hours are announced but unstated.
        (2027, 12, 24, Unsourced, T1, "EURONEXT-IF-2027"),
        // 2027-12-31 - T1 - EURONEXT-IF-2027 - the same Brussels half-day
        // cell and unstated appendix instants.
        (2027, 12, 31, Unsourced, T1, "EURONEXT-IF-2027"),
    ],
};
