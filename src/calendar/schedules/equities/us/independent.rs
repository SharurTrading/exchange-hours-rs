// SPDX-License-Identifier: MIT-0

//! Independent US cash-equity exchange profiles and launch history.

use crate::calendar::time_zones::{America, SelectionInstant};

use super::StaticHoursProfile;
use super::equities::{US_EQUITY_EXTENDED, US_EQUITY_OVERNIGHT, equity_profile};
use crate::calendar::SessionRule;
use crate::calendar::rule::MON_FRI;
use crate::calendar::schedules::CLOSED_NEW_YORK;
use crate::calendar::schedules::timeline::{Revision, local_date, revisions, select_revision};

static LTSE_EXTENDED: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 8 * 3600,
        close_ssm: 9 * 3600 + 30 * 60,
    },
    SessionRule {
        days: MON_FRI,
        open_ssm: 16 * 3600,
        close_ssm: 17 * 3600,
    },
];

pub(crate) static LTSE_PROFILE: StaticHoursProfile = equity_profile(LTSE_EXTENDED);

// 2020-08-28 — T1 — SEC 34-89766 — LTSE commences operations.
// Evidence: docs/evidence/ltse.md
static LTSE_REVISIONS: &[Revision] = revisions![(2020, 8, 28, &LTSE_PROFILE, "SEC 34-89766"),];

pub(crate) fn ltse_profile_at(as_of: SelectionInstant<'_>) -> &'static StaticHoursProfile {
    select_revision(
        local_date(as_of, America::New_York),
        &CLOSED_NEW_YORK,
        LTSE_REVISIONS,
    )
}

static TWENTY_FOUR_X_DAYTIME: StaticHoursProfile = equity_profile(US_EQUITY_EXTENDED);
pub(crate) static TWENTY_FOUR_X_PROFILE: StaticHoursProfile = equity_profile(US_EQUITY_OVERNIGHT);

// 2025-10-14 — T1 — SEC 34-106061 — 24X commences trading.
// Evidence: docs/evidence/24x.md
static TWENTY_FOUR_X_REVISIONS: &[Revision] =
    revisions![(2025, 10, 14, &TWENTY_FOUR_X_DAYTIME, "SEC 34-106061"),];

// 2026-12-06 — T1 — 24X-RULE-11.16 — 21:00 ET first availability.
// Dated boundary 2026-12-06: docs/evidence/24x.md
const TWENTY_FOUR_X_OVERNIGHT_START: i64 = 1_796_608_800;

pub(crate) fn twenty_four_x_profile_at(as_of: SelectionInstant<'_>) -> &'static StaticHoursProfile {
    if as_of.instant.as_second() >= TWENTY_FOUR_X_OVERNIGHT_START {
        return &TWENTY_FOUR_X_PROFILE;
    }
    select_revision(
        local_date(as_of, America::New_York),
        &CLOSED_NEW_YORK,
        TWENTY_FOUR_X_REVISIONS,
    )
}

static TXSE_EXTENDED: &[SessionRule] = &[
    SessionRule {
        days: MON_FRI,
        open_ssm: 8 * 3600,
        close_ssm: 9 * 3600 + 30 * 60,
    },
    SessionRule {
        days: MON_FRI,
        open_ssm: 16 * 3600,
        close_ssm: 17 * 3600,
    },
];

pub(crate) static TXSE_PROFILE: StaticHoursProfile = equity_profile(TXSE_EXTENDED);

// 2026-07-10 — T1 — TXSE production launch alert — first live NMS production.
// Evidence: docs/evidence/txse.md
static TXSE_REVISIONS: &[Revision] =
    revisions![(2026, 7, 10, &TXSE_PROFILE, "TXSE production launch alert"),];

pub(crate) fn txse_profile_at(as_of: SelectionInstant<'_>) -> &'static StaticHoursProfile {
    select_revision(
        local_date(as_of, America::New_York),
        &CLOSED_NEW_YORK,
        TXSE_REVISIONS,
    )
}
