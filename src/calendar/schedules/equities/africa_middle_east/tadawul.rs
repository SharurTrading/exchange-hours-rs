// SPDX-License-Identifier: MIT-0

//! Saudi Exchange (Tadawul) Main Market cash equities.
//! See [evidence](../../../../../docs/evidence/tadawul.md).

use crate::calendar::time_zones::{Asia, SelectionInstant};

use super::super::StaticHoursProfile;
use crate::calendar::SessionRule;

const SUN_THU: [bool; 7] = [true, true, true, true, false, false, true];
const SAT_WED: [bool; 7] = [true, true, true, false, false, true, true];

static REGULAR_CURRENT: &[SessionRule] = &[SessionRule {
    days: SUN_THU,
    open_ssm: 10 * 3600,
    close_ssm: 15 * 3600,
}];
static ORDER_ENTRY_CURRENT: &[SessionRule] = &[SessionRule {
    days: SUN_THU,
    open_ssm: 9 * 3600 + 30 * 60,
    close_ssm: 10 * 3600,
}];
static EXTENDED_POST_2019: &[SessionRule] = &[SessionRule {
    days: SUN_THU,
    open_ssm: 15 * 3600,
    close_ssm: 15 * 3600 + 20 * 60,
}];
static EXTENDED_CURRENT: &[SessionRule] = &[
    EXTENDED_POST_2019[0],
    SessionRule {
        days: SUN_THU,
        open_ssm: 15 * 3600 + 20 * 60,
        close_ssm: 16 * 3600,
    },
];
static EXTENDED_POST_2018: &[SessionRule] = &[SessionRule {
    days: SUN_THU,
    open_ssm: 15 * 3600,
    close_ssm: 15 * 3600 + 10 * 60,
}];
static REGULAR_OLD_SUN_THU: &[SessionRule] = &[SessionRule {
    days: SUN_THU,
    open_ssm: 11 * 3600,
    close_ssm: 15 * 3600 + 30 * 60,
}];
static REGULAR_OLD_SAT_WED: &[SessionRule] = &[SessionRule {
    days: SAT_WED,
    open_ssm: 11 * 3600,
    close_ssm: 15 * 3600 + 30 * 60,
}];
static REGULAR_PANDEMIC: &[SessionRule] = &[SessionRule {
    days: SUN_THU,
    open_ssm: 10 * 3600,
    close_ssm: 13 * 3600,
}];
static EXTENDED_PANDEMIC: &[SessionRule] = &[SessionRule {
    days: SUN_THU,
    open_ssm: 13 * 3600,
    close_ssm: 13 * 3600 + 20 * 60,
}];

pub(crate) static TADAWUL_PROFILE_CURRENT: StaticHoursProfile = StaticHoursProfile {
    tz: Asia::Riyadh,
    regular: REGULAR_CURRENT,
    extended: EXTENDED_CURRENT,
    order_entry: ORDER_ENTRY_CURRENT,
    has_daily_close: true,
    has_weekend_close: true,
};

static TADAWUL_PROFILE_POST_2019: StaticHoursProfile = StaticHoursProfile {
    extended: EXTENDED_POST_2019,
    ..TADAWUL_PROFILE_CURRENT
};

pub(crate) static TADAWUL_PROFILE_POST_2018_05_27: StaticHoursProfile = StaticHoursProfile {
    tz: Asia::Riyadh,
    regular: REGULAR_CURRENT,
    extended: EXTENDED_POST_2018,
    order_entry: ORDER_ENTRY_CURRENT,
    has_daily_close: true,
    has_weekend_close: true,
};
pub(crate) static TADAWUL_PROFILE_POST_2016_04_03: StaticHoursProfile = StaticHoursProfile {
    tz: Asia::Riyadh,
    regular: REGULAR_CURRENT,
    extended: &[],
    order_entry: &[],
    has_daily_close: true,
    has_weekend_close: true,
};
pub(crate) static TADAWUL_PROFILE_POST_2013_06_29: StaticHoursProfile = StaticHoursProfile {
    tz: Asia::Riyadh,
    regular: REGULAR_OLD_SUN_THU,
    extended: &[],
    order_entry: &[],
    has_daily_close: true,
    has_weekend_close: true,
};
pub(crate) static TADAWUL_PROFILE_PRE_2013_06_29: StaticHoursProfile = StaticHoursProfile {
    tz: Asia::Riyadh,
    regular: REGULAR_OLD_SAT_WED,
    extended: &[],
    order_entry: &[],
    has_daily_close: true,
    has_weekend_close: true,
};

pub(crate) static TADAWUL_PROFILE_PANDEMIC: StaticHoursProfile = StaticHoursProfile {
    tz: Asia::Riyadh,
    regular: REGULAR_PANDEMIC,
    extended: EXTENDED_PANDEMIC,
    order_entry: ORDER_ENTRY_CURRENT,
    has_daily_close: true,
    has_weekend_close: true,
};

use crate::calendar::schedules::timeline::{Revision, local_date, revisions, select_revision};

pub(crate) const CURRENT: &StaticHoursProfile = &TADAWUL_PROFILE_CURRENT;

// Evidence: docs/evidence/tadawul.md
static REVISIONS: &[Revision] = revisions![
    (
        2013,
        6,
        29,
        &TADAWUL_PROFILE_POST_2013_06_29,
        "SPA news 7e453de27d"
    ),
    (
        2016,
        4,
        3,
        &TADAWUL_PROFILE_POST_2016_04_03,
        "SPA news 1484000"
    ),
    (
        2018,
        5,
        27,
        &TADAWUL_PROFILE_POST_2018_05_27,
        "Tadawul Statistical Report H1 2018"
    ),
    (
        2019,
        5,
        12,
        &TADAWUL_PROFILE_POST_2019,
        "Tadawul Statistical Report 2019"
    ),
    (
        2020,
        3,
        26,
        &TADAWUL_PROFILE_PANDEMIC,
        "Saudi Exchange issuer news 6262"
    ),
    (
        2020,
        5,
        31,
        &TADAWUL_PROFILE_POST_2019,
        "Saudi Exchange resumption notice"
    ),
    // 2025-03-23 — T1 — TADAWUL-PROCEDURES-25-2024 — negotiated deals to 16:00.
    (
        2025,
        3,
        23,
        &TADAWUL_PROFILE_CURRENT,
        "TADAWUL-PROCEDURES-25-2024"
    ),
];

pub(crate) fn profile_at(as_of: SelectionInstant<'_>) -> &'static StaticHoursProfile {
    select_revision(
        local_date(as_of, CURRENT.tz),
        &TADAWUL_PROFILE_PRE_2013_06_29,
        REVISIONS,
    )
}
