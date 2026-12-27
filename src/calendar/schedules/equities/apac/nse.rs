// SPDX-License-Identifier: MIT-0

//! National Stock Exchange of India cash equities.

use crate::calendar::time_zones::{Asia, SelectionInstant};

use super::super::StaticHoursProfile;
use crate::calendar::SessionRule;
use crate::calendar::rule::MON_FRI;

static REGULAR_0955_1530: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 9 * 3600 + 55 * 60,
    close_ssm: 15 * 3600 + 30 * 60,
}];
static REGULAR_0900_1530: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 9 * 3600,
    close_ssm: 15 * 3600 + 30 * 60,
}];
static REGULAR_0915_1530: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 9 * 3600 + 15 * 60,
    close_ssm: 15 * 3600 + 30 * 60,
}];

static NSE_EXTENDED_PRE_2010_10_18: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 15 * 3600 + 50 * 60,
    close_ssm: 16 * 3600,
}];

static NSE_PREOPEN_ORDER_ENTRY: SessionRule = SessionRule {
    days: MON_FRI,
    open_ssm: 9 * 3600,
    close_ssm: 9 * 3600 + 7 * 60,
};
static INDIA_ORDER_ENTRY_PREOPEN: &[SessionRule] = &[NSE_PREOPEN_ORDER_ENTRY];
static INDIA_PREOPEN_MATCH: SessionRule = SessionRule {
    days: MON_FRI,
    open_ssm: 9 * 3600 + 7 * 60,
    close_ssm: 9 * 3600 + 12 * 60,
};
static NSE_PREOPEN_ENTRY_FROM_2026_09_07: SessionRule = SessionRule {
    close_ssm: 9 * 3600 + 8 * 60,
    ..NSE_PREOPEN_ORDER_ENTRY
};
static NSE_PREOPEN_MATCH_FROM_2026_09_07: SessionRule = SessionRule {
    open_ssm: 9 * 3600 + 8 * 60,
    ..INDIA_PREOPEN_MATCH
};

static NSE_EXTENDED_POST_2010_10_18: &[SessionRule] = &[
    INDIA_PREOPEN_MATCH,
    SessionRule {
        days: MON_FRI,
        open_ssm: 15 * 3600 + 50 * 60,
        close_ssm: 16 * 3600,
    },
];
static NSE_POST_CLOSE_PRE_CAS: SessionRule = SessionRule {
    days: MON_FRI,
    open_ssm: 15 * 3600 + 40 * 60,
    close_ssm: 16 * 3600,
};
static INDIA_EXTENDED_PRE_CAS: &[SessionRule] = &[INDIA_PREOPEN_MATCH, NSE_POST_CLOSE_PRE_CAS];
static NSE_MORNING_BLOCK_DEAL: SessionRule = SessionRule {
    days: MON_FRI,
    open_ssm: 8 * 3600 + 45 * 60,
    close_ssm: 9 * 3600,
};
static NSE_EXTENDED_POST_2018_01_01: &[SessionRule] = &[
    NSE_MORNING_BLOCK_DEAL,
    INDIA_PREOPEN_MATCH,
    NSE_POST_CLOSE_PRE_CAS,
];
static NSE_POST_CLOSE_CAS: SessionRule = SessionRule {
    days: MON_FRI,
    open_ssm: 15 * 3600 + 50 * 60,
    close_ssm: 16 * 3600,
};
static NSE_INITIAL_CLOSING_AUCTION: SessionRule = SessionRule {
    days: MON_FRI,
    open_ssm: 15 * 3600 + 15 * 60,
    close_ssm: 15 * 3600 + 35 * 60,
};
static NSE_EXTENDED_FROM_2026_08_03: &[SessionRule] = &[
    NSE_MORNING_BLOCK_DEAL,
    INDIA_PREOPEN_MATCH,
    NSE_INITIAL_CLOSING_AUCTION,
    NSE_POST_CLOSE_CAS,
];
static NSE_EXTENDED_FROM_2026_09_07: &[SessionRule] = &[
    NSE_MORNING_BLOCK_DEAL,
    NSE_PREOPEN_MATCH_FROM_2026_09_07,
    NSE_INITIAL_CLOSING_AUCTION,
    NSE_POST_CLOSE_CAS,
];
static NSE_EXTENDED_FROM_2026_12_07: &[SessionRule] = &[
    NSE_MORNING_BLOCK_DEAL,
    NSE_PREOPEN_MATCH_FROM_2026_09_07,
    SessionRule {
        days: MON_FRI,
        open_ssm: 15 * 3600 + 38 * 60,
        close_ssm: 15 * 3600 + 45 * 60,
    },
    NSE_POST_CLOSE_CAS,
];
static NSE_ORDER_ENTRY_FROM_2026_12_07: &[SessionRule] = &[
    NSE_PREOPEN_ENTRY_FROM_2026_09_07,
    SessionRule {
        days: MON_FRI,
        open_ssm: 15 * 3600 + 31 * 60,
        close_ssm: 15 * 3600 + 38 * 60,
    },
];
// Evidence: docs/evidence/nse_india.md.
static NSE_PROFILE_FROM_2026_08_03: StaticHoursProfile = StaticHoursProfile {
    extended: NSE_EXTENDED_FROM_2026_08_03,
    ..NSE_PROFILE_POST_2018_01_01
};
static NSE_PROFILE_FROM_2026_09_07: StaticHoursProfile = StaticHoursProfile {
    extended: NSE_EXTENDED_FROM_2026_09_07,
    order_entry: &[NSE_PREOPEN_ENTRY_FROM_2026_09_07],
    ..NSE_PROFILE_FROM_2026_08_03
};
static NSE_PROFILE_FROM_2026_12_07: StaticHoursProfile = StaticHoursProfile {
    extended: NSE_EXTENDED_FROM_2026_12_07,
    order_entry: NSE_ORDER_ENTRY_FROM_2026_12_07,
    ..NSE_PROFILE_FROM_2026_09_07
};
static NSE_PROFILE_POST_2018_01_01: StaticHoursProfile = StaticHoursProfile {
    extended: NSE_EXTENDED_POST_2018_01_01,
    ..NSE_PROFILE_POST_2011_10_03
};
pub(crate) static NSE_PROFILE_POST_2011_10_03: StaticHoursProfile = StaticHoursProfile {
    tz: Asia::Kolkata,
    regular: REGULAR_0915_1530,
    extended: INDIA_EXTENDED_PRE_CAS,
    order_entry: INDIA_ORDER_ENTRY_PREOPEN,
    has_daily_close: true,
    has_weekend_close: true,
};
pub(crate) static NSE_PROFILE_POST_2010_10_18: StaticHoursProfile = StaticHoursProfile {
    tz: Asia::Kolkata,
    regular: REGULAR_0915_1530,
    extended: NSE_EXTENDED_POST_2010_10_18,
    order_entry: INDIA_ORDER_ENTRY_PREOPEN,
    has_daily_close: true,
    has_weekend_close: true,
};

pub(crate) static NSE_PROFILE_POST_2010_01_04: StaticHoursProfile = StaticHoursProfile {
    tz: Asia::Kolkata,
    regular: REGULAR_0900_1530,
    extended: NSE_EXTENDED_PRE_2010_10_18,
    order_entry: &[],
    has_daily_close: true,
    has_weekend_close: true,
};
pub(crate) static NSE_PROFILE_PRE_2010_01_04: StaticHoursProfile = StaticHoursProfile {
    tz: Asia::Kolkata,
    regular: REGULAR_0955_1530,
    extended: NSE_EXTENDED_PRE_2010_10_18,
    order_entry: &[],
    has_daily_close: true,
    has_weekend_close: true,
};

use crate::calendar::schedules::timeline::{Revision, local_date, revisions, select_revision};

pub(crate) const CURRENT: &StaticHoursProfile = &NSE_PROFILE_FROM_2026_12_07;

// Evidence: docs/evidence/nse_india.md
static REVISIONS: &[Revision] = revisions![
    (
        2010,
        1,
        4,
        &NSE_PROFILE_POST_2010_01_04,
        "NSE press release 17122009"
    ),
    (
        2010,
        10,
        18,
        &NSE_PROFILE_POST_2010_10_18,
        "NSE circular NSE/CMTR/15981"
    ),
    (
        2011,
        10,
        3,
        &NSE_PROFILE_POST_2011_10_03,
        "NSE circular NSE/CMTR/19013"
    ),
    (2018, 1, 1, &NSE_PROFILE_POST_2018_01_01, "NSE-CIRC-2017-77"),
    (
        2026,
        8,
        3,
        &NSE_PROFILE_FROM_2026_08_03,
        "SEBI circular 99122"
    ),
    // 2026-09-07 - T1 - NSE-CMTR-74969 - revised pre-open auction
    (2026, 9, 7, &NSE_PROFILE_FROM_2026_09_07, "NSE-CMTR-74969"),
    // 2026-12-07 - T1 - NSE-CAS-2-FAQ - revised closing auction phases
    (2026, 12, 7, &NSE_PROFILE_FROM_2026_12_07, "NSE-CAS-2-FAQ"),
];

pub(crate) fn profile_at(as_of: SelectionInstant<'_>) -> &'static StaticHoursProfile {
    select_revision(
        local_date(as_of, CURRENT.tz),
        &NSE_PROFILE_PRE_2010_01_04,
        REVISIONS,
    )
}
