// SPDX-License-Identifier: MIT-0

//! OANDA Asia CFD books. Evidence: `docs/evidence/oanda_china50_cfd.md`
//! and `docs/evidence/oanda_singapore30_cfd.md`.

use crate::calendar::SessionRule;
use crate::calendar::schedules::StaticHoursProfile;
use crate::calendar::schedules::timeline::{effective_date, local_date};
use crate::calendar::time_zones::Asia::Singapore;
use crate::calendar::time_zones::SelectionInstant;
use jiff::civil::Date;

const MON_FRI: [bool; 7] = [true, true, true, true, true, false, false];

// 2023-06-06 — T1 — OANDA-UK-HOURS-2023-JUN-WAYBACK — observation bound, docs/evidence/oanda_china50_cfd.md.
const SINGAPORE_INTERSECTION_FIRST_OPEN_DAY: Date = effective_date(2023, 6, 6);
// 2026-12-09 — T1 — OANDA-UK-HOURS-2026-12-08 / OANDA-UK-HOURS-2026-12-19 — observation bound, docs/evidence/oanda_singapore30_cfd.md.
const SINGAPORE30_INTERSECTION_2026_FIRST_OPEN_DAY: Date = effective_date(2026, 12, 9);

// No separately declared regular session; the published executable blocks are extended.
// Evidence: docs/evidence/oanda_china50_cfd.md
pub(crate) static OANDA_CHINA50_EXTENDED: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 9 * 3600 + 60,
        close_ssm: 16 * 3600 + 29 * 60,
    },
    SessionRule {
        days: MON_FRI,
        open_ssm: 17 * 3600 + 60,
        close_ssm: 4 * 3600 + 44 * 60,
    },
];

// Evidence: docs/evidence/oanda_china50_cfd.md
pub(crate) static OANDA_CHINA50_LEGACY_EXTENDED: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 9 * 3600,
        close_ssm: 16 * 3600 + 30 * 60,
    },
    SessionRule {
        days: MON_FRI,
        open_ssm: 17 * 3600,
        close_ssm: 4 * 3600 + 45 * 60,
    },
];

// No separately declared regular session; the published executable blocks are extended.
// Evidence: docs/evidence/oanda_singapore30_cfd.md (OANDA-UK-HOURS-2026-12-19, T1).
pub(crate) static OANDA_SINGAPORE30_EXTENDED: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 8 * 3600 + 31 * 60,
        close_ssm: 17 * 3600 + 19 * 60,
    },
    SessionRule {
        days: MON_FRI,
        open_ssm: 17 * 3600 + 51 * 60,
        close_ssm: 4 * 3600 + 44 * 60,
    },
];

// Evidence: docs/evidence/oanda_singapore30_cfd.md
pub(crate) static OANDA_SINGAPORE30_2024_EXTENDED: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 8 * 3600 + 31 * 60,
        close_ssm: 17 * 3600 + 19 * 60,
    },
    SessionRule {
        days: MON_FRI,
        open_ssm: 17 * 3600 + 51 * 60,
        close_ssm: 5 * 3600 + 14 * 60,
    },
];

// Evidence: docs/evidence/oanda_singapore30_cfd.md
pub(crate) static OANDA_SINGAPORE30_LEGACY_EXTENDED: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 8 * 3600 + 30 * 60,
        close_ssm: 17 * 3600 + 20 * 60,
    },
    SessionRule {
        days: MON_FRI,
        open_ssm: 17 * 3600 + 50 * 60,
        close_ssm: 4 * 3600 + 45 * 60,
    },
];

// Evidence: docs/evidence/oanda_singapore30_cfd.md
pub(crate) static OANDA_SINGAPORE30_INTERSECTION_EXTENDED: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 8 * 3600 + 31 * 60,
        close_ssm: 17 * 3600 + 19 * 60,
    },
    SessionRule {
        days: MON_FRI,
        open_ssm: 17 * 3600 + 51 * 60,
        close_ssm: 4 * 3600 + 45 * 60,
    },
];

static CHINA50: StaticHoursProfile = StaticHoursProfile {
    tz: Singapore,
    regular: &[],
    extended: OANDA_CHINA50_EXTENDED,
    order_entry: &[],
    has_daily_close: true,
    has_weekend_close: true,
};
static CHINA50_LEGACY: StaticHoursProfile = StaticHoursProfile {
    tz: Singapore,
    regular: &[],
    extended: OANDA_CHINA50_LEGACY_EXTENDED,
    order_entry: &[],
    has_daily_close: true,
    has_weekend_close: true,
};
static SINGAPORE30: StaticHoursProfile = StaticHoursProfile {
    tz: Singapore,
    regular: &[],
    extended: OANDA_SINGAPORE30_EXTENDED,
    order_entry: &[],
    has_daily_close: true,
    has_weekend_close: true,
};
static SINGAPORE30_2024: StaticHoursProfile = StaticHoursProfile {
    tz: Singapore,
    regular: &[],
    extended: OANDA_SINGAPORE30_2024_EXTENDED,
    order_entry: &[],
    has_daily_close: true,
    has_weekend_close: true,
};
static SINGAPORE30_LEGACY: StaticHoursProfile = StaticHoursProfile {
    tz: Singapore,
    regular: &[],
    extended: OANDA_SINGAPORE30_LEGACY_EXTENDED,
    order_entry: &[],
    has_daily_close: true,
    has_weekend_close: true,
};
static SINGAPORE30_INTERSECTION: StaticHoursProfile = StaticHoursProfile {
    tz: Singapore,
    regular: &[],
    extended: OANDA_SINGAPORE30_INTERSECTION_EXTENDED,
    order_entry: &[],
    has_daily_close: true,
    has_weekend_close: true,
};

pub(crate) fn oanda_china50_profile_at(as_of: SelectionInstant<'_>) -> &'static StaticHoursProfile {
    let day = local_date(as_of, Singapore);
    if day >= SINGAPORE_INTERSECTION_FIRST_OPEN_DAY {
        &CHINA50
    } else {
        &CHINA50_LEGACY
    }
}
pub(crate) fn oanda_singapore30_profile_at(
    as_of: SelectionInstant<'_>,
) -> &'static StaticHoursProfile {
    const SINGAPORE_CURRENT_FIRST_OPEN_DAY: Date = effective_date(2024, 2, 21);
    let day = local_date(as_of, Singapore);
    if day >= SINGAPORE30_INTERSECTION_2026_FIRST_OPEN_DAY {
        &SINGAPORE30
    } else if day >= SINGAPORE_CURRENT_FIRST_OPEN_DAY {
        &SINGAPORE30_2024
    } else if day >= SINGAPORE_INTERSECTION_FIRST_OPEN_DAY {
        &SINGAPORE30_INTERSECTION
    } else {
        &SINGAPORE30_LEGACY
    }
}
