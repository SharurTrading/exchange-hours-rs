// SPDX-License-Identifier: MIT-0

//! B3 cash-equity grids, including its New York reference-zone regime.

use crate::calendar::time_zones::{America, SelectionInstant};

use super::super::StaticHoursProfile;
use crate::calendar::SessionRule;
use crate::calendar::rule::MON_FRI;

static B3_REGULAR_SHORT: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 10 * 3600,
    close_ssm: 16 * 3600 + 55 * 60,
}];
static B3_REGULAR_INTERIM: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 10 * 3600,
    close_ssm: 17 * 3600 + 25 * 60,
}];
static B3_REGULAR_OLD_SHORT: &[SessionRule] = B3_REGULAR_SHORT;
static B3_REGULAR_OLD_LONG: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 11 * 3600,
    close_ssm: 17 * 3600 + 55 * 60,
}];
static B3_REGULAR_LONG: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 10 * 3600,
    close_ssm: 17 * 3600 + 55 * 60,
}];
// Evidence: docs/evidence/b3.md
static B3_ORDER_ENTRY_0945: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 9 * 3600 + 45 * 60,
    close_ssm: 10 * 3600,
}];
// Evidence: docs/evidence/b3.md
static B3_EXTENDED_SHORT: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 16 * 3600 + 55 * 60,
        close_ssm: 17 * 3600,
    },
    SessionRule {
        days: MON_FRI,
        open_ssm: 17 * 3600 + 30 * 60,
        close_ssm: 18 * 3600,
    },
];
static B3_EXTENDED_LONG: &[SessionRule] = &[SessionRule {
    days: MON_FRI,
    open_ssm: 17 * 3600 + 55 * 60,
    close_ssm: 18 * 3600,
}];
static B3_EXTENDED_INTERIM: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 17 * 3600 + 25 * 60,
        close_ssm: 17 * 3600 + 30 * 60,
    },
    SessionRule {
        days: MON_FRI,
        open_ssm: 18 * 3600,
        close_ssm: 19 * 3600 + 30 * 60,
    },
];
static B3_EXTENDED_OLD_SHORT: &[SessionRule] = &[
    B3_EXTENDED_SHORT[0],
    SessionRule {
        days: MON_FRI,
        open_ssm: 17 * 3600 + 30 * 60,
        close_ssm: 19 * 3600,
    },
];
static B3_EXTENDED_OLD_LONG: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 17 * 3600 + 55 * 60,
        close_ssm: 18 * 3600,
    },
    SessionRule {
        days: MON_FRI,
        open_ssm: 18 * 3600 + 30 * 60,
        close_ssm: 19 * 3600 + 30 * 60,
    },
];

// Evidence: docs/evidence/b3.md
pub(crate) static B3_PROFILE_OLD_SHORT: StaticHoursProfile = StaticHoursProfile {
    tz: America::Sao_Paulo,
    regular: B3_REGULAR_OLD_SHORT,
    extended: B3_EXTENDED_OLD_SHORT,
    order_entry: B3_ORDER_ENTRY_0945,
    has_daily_close: true,
    has_weekend_close: true,
};
pub(crate) static B3_PROFILE_OLD_LONG: StaticHoursProfile = StaticHoursProfile {
    tz: America::Sao_Paulo,
    regular: B3_REGULAR_OLD_LONG,
    extended: B3_EXTENDED_OLD_LONG,
    order_entry: &[],
    has_daily_close: true,
    has_weekend_close: true,
};

// Evidence: docs/evidence/b3.md
pub(crate) static B3_PROFILE_INTERIM: StaticHoursProfile = StaticHoursProfile {
    tz: America::Sao_Paulo,
    regular: B3_REGULAR_INTERIM,
    extended: B3_EXTENDED_INTERIM,
    order_entry: B3_ORDER_ENTRY_0945,
    has_daily_close: true,
    has_weekend_close: true,
};

// Evidence: docs/evidence/b3.md
pub(crate) static B3_PROFILE_SHORT: StaticHoursProfile = StaticHoursProfile {
    tz: America::Sao_Paulo,
    regular: B3_REGULAR_SHORT,
    extended: B3_EXTENDED_SHORT,
    order_entry: B3_ORDER_ENTRY_0945,
    has_daily_close: true,
    has_weekend_close: true,
};
static B3_RECURRING_SHORT: StaticHoursProfile = StaticHoursProfile {
    extended: &[B3_EXTENDED_SHORT[1]],
    order_entry: &[B3_ORDER_ENTRY_0945[0], B3_EXTENDED_SHORT[0]],
    ..B3_PROFILE_SHORT
};

static B3_RECURRING_LONG: StaticHoursProfile = StaticHoursProfile {
    regular: B3_REGULAR_LONG,
    extended: &[],
    order_entry: &[B3_ORDER_ENTRY_0945[0], B3_EXTENDED_LONG[0]],
    ..B3_PROFILE_SHORT
};

use crate::calendar::schedules::timeline::{
    Revision, effective_date, local_date, reference_delta_seconds, revisions, select_revision,
};

// Evidence: docs/evidence/b3.md
static EXPLICIT_REVISIONS: &[Revision] = revisions![
    // 2010-03-15 - T1 - B3 OC 009/2010-DP - published cash grid.
    (2010, 3, 15, &B3_PROFILE_OLD_SHORT, "B3 OC 009/2010-DP"),
    // 2010-10-18 - T1 - B3 OC 002/2010-DO - published cash grid.
    (2010, 10, 18, &B3_PROFILE_OLD_LONG, "B3 OC 002/2010-DO"),
    // 2011-03-14 - T1 - B3 OC 001/2011-DO - published cash grid.
    (2011, 3, 14, &B3_PROFILE_OLD_SHORT, "B3 OC 001/2011-DO"),
    // 2011-10-17 - T1 - B3 OC 009/2011-DO - published cash grid.
    (2011, 10, 17, &B3_PROFILE_OLD_LONG, "B3 OC 009/2011-DO"),
    // 2012-03-12 - T1 - B3 OC 009/2012-DP - published cash grid.
    (2012, 3, 12, &B3_PROFILE_OLD_SHORT, "B3 OC 009/2012-DP"),
    // 2012-12-03 - T1 - B3 OC 066/2012-DP - published cash grid.
    (2012, 12, 3, &B3_PROFILE_INTERIM, "B3 OC 066/2012-DP"),
    // 2013-07-08 - T1 - B3 OC 042/2013-DP - published cash grid.
    (2013, 7, 8, &B3_PROFILE_SHORT, "B3 OC 042/2013-DP"),
];

const REFERENCE_GRID: jiff::civil::Date = effective_date(2015, 12, 21);

/// Resolves B3's explicit old grids and its published recurring offset regime.
pub(crate) fn profile_at(as_of: SelectionInstant<'_>) -> &'static StaticHoursProfile {
    let day = local_date(as_of, America::Sao_Paulo);
    if day < REFERENCE_GRID {
        return select_revision(day, &B3_PROFILE_OLD_LONG, EXPLICIT_REVISIONS);
    }
    if reference_delta_seconds(as_of, America::Sao_Paulo, America::New_York) == -3600 {
        &B3_RECURRING_SHORT
    } else {
        &B3_RECURRING_LONG
    }
}
