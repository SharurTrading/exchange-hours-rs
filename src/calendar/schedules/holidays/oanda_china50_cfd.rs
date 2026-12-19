// SPDX-License-Identifier: MIT-0

//! OANDA CFD holidays, 2026-10-10..2027-01-26. Evidence: `docs/evidence/oanda_china50_cfd.md`.
use crate::calendar::ExceptionBlock;

use super::{
    EvidenceTier::T1,
    HolidayKind::{Closed, ReplacementBlocks},
    HolidayTable, holidays,
};

// Thursday night leg (17:01 SGT Thu to 04:44 SGT Fri = 15:44 ET Thu) concludes
// ahead of the Friday full holiday closure; Friday day is closed by this row
// and Friday night (17:01 SGT Fri to 04:44 SGT Sat, closing-day trade date
// Saturday) is closed by the following Saturday `Closed` row.
#[rustfmt::skip]
static PRIOR_NIGHT_ONLY: [ExceptionBlock; 1] = [
    ExceptionBlock::extended(-1, 17 * 3_600 + 60, 4 * 3_600 + 44 * 60),
];

/// The current broker publication window and year-end closures for this scope.
// Evidence: docs/evidence/oanda_china50_cfd.md
pub(crate) static TABLE: &HolidayTable = holidays! {
    coverage: [(2026, 10, 10) ..= (2027, 1, 26)],
    rows: [
        // 2026-12-25 - T1 - OANDA-UK-HOLIDAYS-CURRENT-2026-12-19 - CN50: 12/24 "Early close at 15:44" ET (04:44 SGT 12/25), 12/25 "Closed".
        (2026, 12, 25, ReplacementBlocks(&PRIOR_NIGHT_ONLY), T1, "OANDA-UK-HOLIDAYS-CURRENT-2026-12-19"),
        // 2026-12-26 - T1 - OANDA-UK-HOLIDAYS-CURRENT-2026-12-19 - Friday night leg (17:01 SGT 12/25 - 04:44 SGT 12/26 = 04:01 - 15:44 ET 12/25) closed for Christmas Day.
        (2026, 12, 26, Closed, T1, "OANDA-UK-HOLIDAYS-CURRENT-2026-12-19"),
        // 2027-01-01 - T1 - OANDA-UK-HOLIDAYS-CURRENT-2026-12-19 - CN50: 12/31 "Early close at 15:44" ET (04:44 SGT 01/01), 01/01 "Closed".
        (2027, 1, 1, ReplacementBlocks(&PRIOR_NIGHT_ONLY), T1, "OANDA-UK-HOLIDAYS-CURRENT-2026-12-19"),
        // 2027-01-02 - T1 - OANDA-UK-HOLIDAYS-CURRENT-2026-12-19 - Friday night leg (17:01 SGT 01/01 - 04:44 SGT 01/02 = 04:01 - 15:44 ET 01/01) closed for New Year's Day.
        (2027, 1, 2, Closed, T1, "OANDA-UK-HOLIDAYS-CURRENT-2026-12-19"),
    ],
};
