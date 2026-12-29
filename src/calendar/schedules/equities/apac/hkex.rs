// SPDX-License-Identifier: MIT-0

//! Hong Kong Exchanges and Clearing securities market.

use crate::calendar::time_zones::{Asia, SelectionInstant};

use super::super::StaticHoursProfile;
use crate::calendar::SessionRule;
use crate::calendar::rule::MON_FRI;

static HKEX_REGULAR_CURRENT: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 9 * 3600 + 30 * 60,
    close_ssm: 16 * 3600,
}];
static HKEX_REGULAR_PRE_2011: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 10 * 3600,
    close_ssm: 16 * 3600,
}];
static HKEX_PREOPEN_MATCH_2011: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 9 * 3600 + 20 * 60,
    close_ssm: 9 * 3600 + 28 * 60,
}];
static HKEX_PREOPEN_ENTRY: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 9 * 3600,
    close_ssm: 9 * 3600 + 20 * 60,
}];
static HKEX_PREOPEN_ENTRY_OLD: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 9 * 3600 + 30 * 60,
    close_ssm: 9 * 3600 + 50 * 60,
}];
static HKEX_PREOPEN_MATCH_OLD: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 9 * 3600 + 50 * 60,
    close_ssm: 9 * 3600 + 58 * 60,
}];

// 2016-07-25 — T1 — HKEX-CAS-MECHANISM — closing auction. See docs/evidence/hkex.md.
static HKEX_ORDER_ENTRY_CURRENT: &[SessionRule] = &[
    HKEX_PREOPEN_ENTRY[0],
    SessionRule {
        days: MON_FRI,
        open_ssm: 16 * 3600 + 60,
        close_ssm: 16 * 3600 + 8 * 60,
    },
];
static HKEX_EXTENDED_2016: &[SessionRule] = &[
    HKEX_PREOPEN_MATCH_2011[0],
    SessionRule {
        days: MON_FRI,
        open_ssm: 16 * 3600 + 8 * 60,
        close_ssm: 16 * 3600 + 10 * 60,
    },
];

// 2020-10-19 — T1 — HKEX-POS-2020 — random opening match. See docs/evidence/hkex.md.
static HKEX_EXTENDED_CURRENT: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 9 * 3600 + 20 * 60,
        close_ssm: 9 * 3600 + 22 * 60,
    },
    HKEX_EXTENDED_2016[1],
];

pub(crate) static HKEX_PROFILE_CURRENT: StaticHoursProfile = StaticHoursProfile {
    tz: Asia::Hong_Kong,
    regular: HKEX_REGULAR_CURRENT,
    extended: HKEX_EXTENDED_CURRENT,
    order_entry: HKEX_ORDER_ENTRY_CURRENT,
    has_daily_close: true,
    has_weekend_close: true,
};

static HKEX_PROFILE_POST_2016_07_25: StaticHoursProfile = StaticHoursProfile {
    extended: HKEX_EXTENDED_2016,
    ..HKEX_PROFILE_CURRENT
};

pub(crate) static HKEX_PROFILE_POST_2011_03_07: StaticHoursProfile = StaticHoursProfile {
    tz: Asia::Hong_Kong,
    regular: HKEX_REGULAR_CURRENT,
    extended: HKEX_PREOPEN_MATCH_2011,
    order_entry: HKEX_PREOPEN_ENTRY,
    has_daily_close: true,
    has_weekend_close: true,
};
pub(crate) static HKEX_PROFILE_PRE_2011_03_07: StaticHoursProfile = StaticHoursProfile {
    tz: Asia::Hong_Kong,
    regular: HKEX_REGULAR_PRE_2011,
    extended: HKEX_PREOPEN_MATCH_OLD,
    order_entry: HKEX_PREOPEN_ENTRY_OLD,
    has_daily_close: true,
    has_weekend_close: true,
};

use crate::calendar::schedules::timeline::{Revision, local_date, revisions, select_revision};

pub(crate) const CURRENT: &StaticHoursProfile = &HKEX_PROFILE_CURRENT;

// Evidence: docs/evidence/hkex.md
static REVISIONS: &[Revision] = revisions![
    // 2011-03-07 — T1 — HKEX-NEWS-PHASE1 — morning open.
    (
        2011,
        3,
        7,
        &HKEX_PROFILE_POST_2011_03_07,
        "HKEX-NEWS-PHASE1"
    ),
    // 2016-07-25 — T1 — HKEX-CAS-START — first closing auction.
    (2016, 7, 25, &HKEX_PROFILE_POST_2016_07_25, "HKEX-CAS-START"),
    // 2020-10-19 — T1 — HKEX-POS-2020 — random opening match.
    (2020, 10, 19, &HKEX_PROFILE_CURRENT, "HKEX-POS-2020"),
];

pub(crate) fn profile_at(as_of: SelectionInstant<'_>) -> &'static StaticHoursProfile {
    select_revision(
        local_date(as_of, CURRENT.tz),
        &HKEX_PROFILE_PRE_2011_03_07,
        REVISIONS,
    )
}
