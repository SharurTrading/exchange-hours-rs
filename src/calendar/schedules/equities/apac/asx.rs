// SPDX-License-Identifier: MIT-0

//! Australian Securities Exchange cash equities.

use crate::calendar::time_zones::{Australia, SelectionInstant};

use super::super::StaticHoursProfile;
use crate::calendar::SessionRule;
use crate::calendar::rule::MON_FRI;

// Evidence: docs/evidence/asx.md.
static ASX_REGULAR_PRE_2025_06_23: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 10 * 3_600,
    close_ssm: 16 * 3_600,
}];

static ASX_REGULAR_CURRENT: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 9 * 3_600 + 59 * 60 + 45,
    close_ssm: 16 * 3_600,
}];

static ASX_EXTENDED_CURRENT: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 9 * 3_600 + 59 * 60,
        close_ssm: 9 * 3_600 + 59 * 60 + 15,
    },
    SessionRule {
        days: MON_FRI,
        open_ssm: 16 * 3_600 + 10 * 60,
        close_ssm: 16 * 3_600 + 10 * 60 + 30,
    },
    SessionRule {
        days: MON_FRI,
        open_ssm: 16 * 3_600 + 11 * 60,
        close_ssm: 16 * 3_600 + 21 * 60 + 30,
    },
];

static ASX_ORDER_ENTRY_CURRENT: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 7 * 3_600,
        close_ssm: 9 * 3_600 + 59 * 60,
    },
    PRE_CSPA,
];

const PRE_CSPA: SessionRule = SessionRule {
    days: MON_FRI,
    open_ssm: 16 * 3_600,
    close_ssm: 16 * 3_600 + 10 * 60,
};

static ASX_EXTENDED_PRE_2025_06_23: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 9 * 3_600 + 59 * 60 + 45,
        close_ssm: 10 * 3_600 + 9 * 60 + 15,
    },
    SessionRule {
        days: MON_FRI,
        open_ssm: 16 * 3_600 + 10 * 60,
        close_ssm: 16 * 3_600 + 11 * 60,
    },
];

static ASX_ORDER_ENTRY_PRE_2025_06_23: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 7 * 3_600,
        close_ssm: 9 * 3_600 + 59 * 60 + 45,
    },
    PRE_CSPA,
];

pub(crate) static ASX_PROFILE_CURRENT: StaticHoursProfile = StaticHoursProfile {
    tz: Australia::Sydney,
    regular: ASX_REGULAR_CURRENT,
    extended: ASX_EXTENDED_CURRENT,
    order_entry: ASX_ORDER_ENTRY_CURRENT,
    has_daily_close: true,
    has_weekend_close: true,
};

pub(crate) static ASX_PROFILE_PRE_2025_06_23: StaticHoursProfile = StaticHoursProfile {
    tz: Australia::Sydney,
    regular: ASX_REGULAR_PRE_2025_06_23,
    extended: ASX_EXTENDED_PRE_2025_06_23,
    order_entry: ASX_ORDER_ENTRY_PRE_2025_06_23,
    has_daily_close: true,
    has_weekend_close: true,
};

use crate::calendar::schedules::timeline::{Revision, local_date, revisions, select_revision};

pub(crate) const CURRENT: &StaticHoursProfile = &ASX_PROFILE_CURRENT;

// Evidence: docs/evidence/asx.md
static REVISIONS: &[Revision] = revisions![(
    2025,
    6,
    23,
    &ASX_PROFILE_CURRENT,
    "ASX SR15 notice 0473.25.05"
),];

pub(crate) fn profile_at(as_of: SelectionInstant<'_>) -> &'static StaticHoursProfile {
    select_revision(
        local_date(as_of, CURRENT.tz),
        &ASX_PROFILE_PRE_2025_06_23,
        REVISIONS,
    )
}
