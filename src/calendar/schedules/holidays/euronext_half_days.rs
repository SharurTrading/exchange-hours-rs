// SPDX-License-Identifier: MIT-0

//! Euronext principal continuous equity phases on the 2026 December half-days.

use crate::calendar::exceptions::ExceptionBlock;

// 2026-12-24 and 2026-12-31 - T1 - EURONEXT-CASH-YEAR-END-2026 - principal shares.
// Evidence: docs/evidence/euronext_paris.md, docs/evidence/euronext_lisbon.md.
pub(super) static CENTRAL: [ExceptionBlock; 4] = [
    ExceptionBlock::order_entry(0, 7 * 3_600 + 30 * 60, 9 * 3_600),
    ExceptionBlock::regular(0, 9 * 3_600, 13 * 3_600 + 55 * 60),
    ExceptionBlock::extended(0, 13 * 3_600 + 55 * 60, 14 * 3_600),
    ExceptionBlock::extended(0, 14 * 3_600, 14 * 3_600 + 5 * 60),
];

pub(super) static LISBON: [ExceptionBlock; 4] = [
    ExceptionBlock::order_entry(0, 6 * 3_600 + 30 * 60, 8 * 3_600),
    ExceptionBlock::regular(0, 8 * 3_600, 12 * 3_600 + 55 * 60),
    ExceptionBlock::extended(0, 12 * 3_600 + 55 * 60, 13 * 3_600),
    ExceptionBlock::extended(0, 13 * 3_600, 13 * 3_600 + 5 * 60),
];
