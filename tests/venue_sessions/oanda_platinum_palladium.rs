// SPDX-License-Identifier: MIT-0

//! OANDA UK platinum and palladium, including the undated December change.

use super::prelude::*;
use crate::support::date_opt;
use jiff::SignedDuration;

const KEY: MarketHoursKey = MarketHoursKey::OandaPlatinumPalladium;

#[test]
fn platinum_and_palladium_keep_the_commodity_history() {
    let calendar = calendar_for_market_hours_key(KEY);
    let too_early = et((2021, 3, 2), (18, 0, 0));
    assert_refused(
        calendar.is_open(too_early),
        DateCoverage::OutsideCoveredRange,
        calendar,
        too_early,
    );
    for (day, time, next, close) in [
        ((2021, 3, 3), (18, 0, 0), (2021, 3, 4), (17, 0, 0)),
        ((2023, 6, 4), (18, 0, 0), (2023, 6, 5), (17, 0, 0)),
        ((2023, 6, 5), (18, 1, 0), (2023, 6, 6), (16, 59, 0)),
        ((2024, 2, 20), (18, 1, 0), (2024, 2, 21), (16, 59, 0)),
        ((2026, 5, 25), (18, 1, 0), (2026, 5, 26), (16, 59, 0)),
        ((2026, 11, 26), (18, 1, 0), (2026, 11, 27), (14, 44, 0)),
        ((2026, 12, 7), (18, 1, 0), (2026, 12, 8), (16, 59, 0)),
    ] {
        let open = et(day, time);
        assert_eq!(
            calendar.session_bounds(open),
            Ok(Some((open, et(next, close)))),
            "{day:?}"
        );
    }
}

#[test]
fn only_the_overlap_is_served_between_the_december_witnesses() {
    let calendar = calendar_for_market_hours_key(KEY);
    let energy = calendar_for_market_hours_key(MarketHoursKey::OandaUsCommodityCfd);
    let gold = calendar_for_market_hours_key(MarketHoursKey::OandaMetals);
    let second = SignedDuration::from_secs(1);
    assert_eq!(gold.is_open(et((2026, 12, 7), (18, 1, 0))), Ok(false));
    // The morning page still prints the old grid. A running session is intact.
    assert_eq!(
        calendar.session_bounds(et((2026, 12, 8), (7, 21, 37))),
        Ok(Some((
            et((2026, 12, 7), (18, 1, 0)),
            et((2026, 12, 8), (16, 59, 0))
        )))
    );
    for day in [8, 9, 10, 13] {
        let open = et((2026, 12, day), (18, 5, 0));
        let close = et((2026, 12, day + 1), (16, 59, 0));
        assert_eq!(energy.is_open(et((2026, 12, day), (18, 1, 0))), Ok(true));
        assert_eq!(calendar.is_accepting_orders(open - second), Ok(false));
        assert_eq!(calendar.session_state(open), Ok(SessionState::OpenRegular));
        assert_eq!(calendar.session_bounds(open), Ok(Some((open, close))));
        assert_eq!(calendar.trade_date(open), Ok(date_opt(2026, 12, day + 1)));
        assert_eq!(calendar.is_open(close - second), Ok(true));
        assert_eq!(calendar.is_open(close), Ok(false));
    }
    assert_eq!(
        calendar.session_state(et((2026, 12, 10), (18, 4, 59))),
        Ok(SessionState::Maintenance)
    );
    let friday = et((2026, 12, 11), (16, 59, 0));
    assert_eq!(calendar.session_state(friday), Ok(SessionState::Closed));
    assert_eq!(
        calendar.next_session_open_after(friday),
        Ok(Some(et((2026, 12, 13), (18, 5, 0))))
    );
}

#[test]
fn dated_closes_and_the_mlk_reopen_override_the_platinum_week() {
    let calendar = calendar_for_market_hours_key(KEY);
    for (day, start, next, end) in [
        ((2026, 12, 23), (18, 5, 0), (2026, 12, 24), (13, 44, 0)),
        ((2027, 1, 17), (18, 5, 0), (2027, 1, 18), (14, 29, 0)),
        ((2027, 1, 18), (18, 1, 0), (2027, 1, 19), (16, 59, 0)),
        ((2027, 1, 19), (18, 5, 0), (2027, 1, 20), (16, 59, 0)),
    ] {
        let open = et(day, start);
        let close = et(next, end);
        assert_eq!(
            calendar.is_open(open - SignedDuration::from_secs(1)),
            Ok(false)
        );
        assert_eq!(calendar.session_bounds(open), Ok(Some((open, close))));
        assert_eq!(calendar.is_open(close), Ok(false));
    }
    for day in [(2026, 12, 25), (2027, 1, 1)] {
        assert_eq!(calendar.is_open(et(day, (10, 0, 0))), Ok(false));
    }
    let view = calendar.with_last_known_week();
    let future = date_opt(2027, 7, 12).expect("valid summer date");
    assert_eq!(
        view.coverage().coverage_on(future),
        DateCoverage::NormalWeekOnly
    );
    assert_eq!(view.is_open(et((2027, 7, 11), (18, 1, 0))), Ok(false));
    assert_eq!(view.is_open(et((2027, 7, 11), (18, 5, 0))), Ok(true));
}
