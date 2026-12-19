// SPDX-License-Identifier: MIT-0

//! OANDA CFD holidays, 2026-10-10..2027-01-26. Evidence: `docs/evidence/oanda_singapore30_cfd.md`.
use crate::calendar::ExceptionBlock;

use super::{
    EvidenceTier::T1,
    HolidayKind::{Closed, ReplacementBlocks},
    HolidayTable, holidays,
};

// Sourced intersection of the live 04:44 SGT night close (hours page) and the
// holiday page's "Early close at 16:14" ET (= 05:14 SGT next day): Thursday
// night runs 17:51 SGT Thu to 04:44 SGT Fri; Friday day is closed by this row
// and Friday night (17:51 SGT Fri to 04:44 SGT Sat, closing-day trade date
// Saturday) is closed by the following Saturday `Closed` row.
#[rustfmt::skip]
static PRIOR_NIGHT_ONLY: [ExceptionBlock; 1] = [
    ExceptionBlock::extended(-1, 17 * 3_600 + 51 * 60, 4 * 3_600 + 44 * 60),
];

/// The current broker publication window and year-end closures for this scope.
// Evidence: docs/evidence/oanda_singapore30_cfd.md
pub(crate) static TABLE: &HolidayTable = holidays! {
    coverage: [(2026, 10, 10) ..= (2027, 1, 26)],
    rows: [
        // 2026-12-25 - T1 - OANDA-UK-HOLIDAYS-CURRENT-2026-12-19 - SG30: 12/24 "Early close at 16:14" ET (05:14 SGT 12/25) vs 04:44 SGT hours page; intersection serves 04:44; 12/25 "Closed".
        (2026, 12, 25, ReplacementBlocks(&PRIOR_NIGHT_ONLY), T1, "OANDA-UK-HOLIDAYS-CURRENT-2026-12-19"),
        // 2026-12-26 - T1 - OANDA-UK-HOLIDAYS-CURRENT-2026-12-19 - Friday night leg (17:51 SGT 12/25 - 04:44 SGT 12/26 = 04:51 - 15:44 ET 12/25) closed for Christmas Day.
        (2026, 12, 26, Closed, T1, "OANDA-UK-HOLIDAYS-CURRENT-2026-12-19"),
        // 2027-01-01 - T1 - OANDA-UK-HOLIDAYS-CURRENT-2026-12-19 - SG30: 12/31 "Early close at 16:14" ET (05:14 SGT 01/01) vs 04:44 SGT hours page; intersection serves 04:44; 01/01 "Closed".
        (2027, 1, 1, ReplacementBlocks(&PRIOR_NIGHT_ONLY), T1, "OANDA-UK-HOLIDAYS-CURRENT-2026-12-19"),
        // 2027-01-02 - T1 - OANDA-UK-HOLIDAYS-CURRENT-2026-12-19 - Friday night leg (17:51 SGT 01/01 - 04:44 SGT 01/02 = 04:51 - 15:44 ET 01/01) closed for New Year's Day.
        (2027, 1, 2, Closed, T1, "OANDA-UK-HOLIDAYS-CURRENT-2026-12-19"),
    ],
};
