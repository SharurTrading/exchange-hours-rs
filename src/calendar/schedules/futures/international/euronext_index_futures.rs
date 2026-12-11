// SPDX-License-Identifier: MIT-0

//! Euronext CAC 40 and AEX index futures (one family, Paris/Amsterdam clock).
//!
//! Evidence: `docs/evidence/euronext_index_futures.md`.

use crate::calendar::time_zones::{Europe, SelectionInstant};

use crate::calendar::SessionRule;
use crate::calendar::rule::MON_FRI;
use crate::calendar::schedules::StaticHoursProfile;

// 2026-10-19 — T1 — EURONEXT-DERIV-HOURS-2026-10-19 — FCE and FTI COB and call.
pub(crate) static EURONEXT_INDEX_FUTURES_REGULAR: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 8 * 3600,
    close_ssm: 22 * 3600,
}];

pub(crate) static EURONEXT_INDEX_FUTURES_ORDER_ENTRY: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 7 * 3600 + 30 * 60,
    close_ssm: 8 * 3600,
}];

static EURONEXT_INDEX_FUTURES: StaticHoursProfile = StaticHoursProfile {
    tz: Europe::Paris,
    regular: EURONEXT_INDEX_FUTURES_REGULAR,
    extended: &[],
    order_entry: EURONEXT_INDEX_FUTURES_ORDER_ENTRY,
    has_daily_close: true,
    has_weekend_close: true,
};

pub(crate) fn euronext_index_futures_profile_at(
    _as_of: SelectionInstant<'_>,
) -> &'static StaticHoursProfile {
    &EURONEXT_INDEX_FUTURES
}
