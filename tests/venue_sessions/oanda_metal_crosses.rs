// SPDX-License-Identifier: MIT-0

//! OANDA's gold and silver crosses: the later 18:10 open they kept while the
//! USD pairs opened at 18:03, and the grid both have shared since 2024-02-11.

use super::prelude::*;
use crate::support::date_opt;
use crate::support::zones::NEW_YORK;
use exchange_hours::{ExchangeCalendar, SessionState};
use jiff::SignedDuration;

fn crosses() -> ExchangeCalendar {
    calendar_for_market_hours_key(MarketHoursKey::OandaMetalCrosses)
}

#[test]
fn earlier_crosses_open_at_1810_while_the_usd_pairs_open_at_1803() {
    let usd = calendar_for_market_hours_key(MarketHoursKey::OandaMetals);
    // A winter and a summer opening day, and a Sunday.
    for (open_day, close_day) in [
        ((2022, 1, 11), (2022, 1, 12)),
        ((2023, 8, 8), (2023, 8, 9)),
        ((2023, 11, 5), (2023, 11, 6)),
    ] {
        let open = et(open_day, (18, 10, 0));
        let close = et(close_day, (16, 58, 0));
        assert_eq!(
            usd.is_open(et(open_day, (18, 3, 0))),
            Ok(true),
            "{open_day:?}"
        );
        assert_eq!(
            crosses().is_open(et(open_day, (18, 3, 0))),
            Ok(false),
            "{open_day:?}: the crosses are still closed at the USD open"
        );
        assert_eq!(
            crosses().is_open(open - SignedDuration::from_secs(1)),
            Ok(false)
        );
        assert_eq!(crosses().is_open(open), Ok(true));
        assert_eq!(crosses().session_bounds(open), Ok(Some((open, close))));
        assert_eq!(
            crosses().is_open(close - SignedDuration::from_secs(1)),
            Ok(true)
        );
        assert_eq!(crosses().is_open(close), Ok(false));
    }
}

#[test]
fn earlier_daily_gap_is_maintenance_and_the_weekend_is_closed() {
    let friday_close = et((2023, 8, 11), (16, 58, 0));
    assert_eq!(
        crosses().session_state(et((2023, 8, 9), (17, 30, 0))),
        Ok(SessionState::Maintenance)
    );
    assert_eq!(
        crosses().session_state(friday_close),
        Ok(SessionState::Closed)
    );
    assert_eq!(
        crosses().next_session_open_after(friday_close),
        Ok(Some(et((2023, 8, 13), (18, 10, 0))))
    );
}

#[test]
fn crosses_change_to_the_shared_grid_on_opening_day_2024_02_11() {
    assert_eq!(
        crosses().session_bounds(et((2024, 2, 9), (12, 0, 0))),
        Ok(Some((
            et((2024, 2, 8), (18, 10, 0)),
            et((2024, 2, 9), (16, 58, 0))
        ))),
        "the last session on the earlier grid"
    );
    assert_eq!(
        crosses().next_session_open_after(et((2024, 2, 9), (16, 58, 0))),
        Ok(Some(et((2024, 2, 11), (18, 5, 0)))),
    );
    assert_eq!(
        crosses().session_bounds(et((2024, 2, 12), (12, 0, 0))),
        Ok(Some((
            et((2024, 2, 11), (18, 5, 0)),
            et((2024, 2, 12), (16, 59, 0))
        ))),
        "the first session on the shared grid"
    );
}

#[test]
fn crosses_answer_as_the_usd_pairs_do_from_the_change_to_the_holiday_horizon() {
    let usd = calendar_for_market_hours_key(MarketHoursKey::OandaMetals);
    let last = date_opt(2027, 1, 26).expect("valid date");
    let mut date = date_opt(2024, 2, 12).expect("valid date");
    while date <= last {
        assert_eq!(crosses().holiday_on(date), usd.holiday_on(date), "{date}");
        assert_eq!(
            crosses().is_closed_trade_date(date, SessionKind::Both).ok(),
            usd.is_closed_trade_date(date, SessionKind::Both).ok(),
            "{date}"
        );
        date = date.tomorrow().expect("in range");
    }
    let mut cursor = et((2024, 2, 9), (17, 0, 0));
    let mut sessions = 0;
    while let Ok(Some(open)) = usd.next_session_open_after(cursor) {
        assert_eq!(crosses().next_session_open_after(cursor), Ok(Some(open)));
        assert_eq!(crosses().session_bounds(open), usd.session_bounds(open));
        cursor = open;
        sessions += 1;
    }
    assert!(sessions > 700, "the walk covered {sessions} sessions");
}

#[test]
fn crosses_refuse_below_the_first_page_that_prints_them() {
    assert_refused(
        crosses().is_open(et((2021, 12, 13), (12, 0, 0))),
        DateCoverage::OutsideCoveredRange,
        crosses(),
        et((2021, 12, 13), (12, 0, 0)),
    );
    assert_eq!(
        crosses().is_open(et((2021, 12, 14), (18, 10, 0))),
        Ok(true),
        "the first witnessed opening day answers"
    );
}

#[test]
fn crosses_have_their_own_stable_wire_name() {
    let key = MarketHoursKey::OandaMetalCrosses;
    assert_eq!(key.as_str(), "oanda_metal_crosses");
    assert_eq!("oanda_metal_crosses".parse(), Ok(key));
    assert_eq!(crosses().tz(), NEW_YORK);
}

#[test]
fn static_profile_states_the_current_printed_grid() {
    let profile = session_profile(MarketHoursKey::OandaMetalCrosses);
    assert_eq!(*profile.tz, NEW_YORK);
    // Sunday to Thursday, 18:05 to 16:59 the next day.
    assert_eq!(
        profile.regular,
        [
            SessionRule::new([true, true, true, true, false, false, true], 65_100, 61_140)
                .expect("a valid rule")
        ]
    );
    assert_eq!(profile.extended, []);
    assert_eq!(profile.order_entry, []);
}
