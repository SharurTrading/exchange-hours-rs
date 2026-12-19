// SPDX-License-Identifier: MIT-0

//! Broker-native Asia CFD boundaries and current publication coverage.
mod support;

use crate::support::zones::SINGAPORE;
use crate::support::{date_opt, elapsed_days};
use exchange_hours::{
    CalendarQueryErrorKind, CalendarResolution, DateCoverage, ExchangeCalendar,
    MarketHoursKey as K, SessionKind, SessionState, session_profile,
};
use jiff::{SignedDuration, Timestamp};

fn utc(s: &str) -> Timestamp {
    s.parse().expect("valid UTC fixture")
}

#[test]
fn broker_day_night_boundaries_and_friday_wrap_are_exact() {
    for (key, day_open, day_close, night_open, night_close) in [
        (
            K::OandaChina50Cfd,
            "2026-10-12T01:01:00Z",
            "2026-10-12T08:29:00Z",
            "2026-10-12T09:01:00Z",
            "2026-10-12T20:44:00Z",
        ),
        (
            K::OandaSingapore30Cfd,
            "2026-10-12T00:31:00Z",
            "2026-10-12T09:19:00Z",
            "2026-10-12T09:51:00Z",
            "2026-10-12T21:14:00Z",
        ),
    ] {
        let c = ExchangeCalendar::for_market_hours_key(key);
        assert_eq!(session_profile(key).tz, &SINGAPORE);
        assert_eq!(session_profile(key).regular, []);
        assert_eq!(session_profile(key).order_entry, []);
        for (open, close) in [
            (utc(day_open), utc(day_close)),
            (utc(night_open), utc(night_close)),
        ] {
            assert_eq!(c.is_open(open - SignedDuration::from_secs(1)), Ok(false));
            assert_eq!(c.is_open(open), Ok(true));
            assert_eq!(c.is_open_regular(open), Ok(false));
            assert_eq!(c.is_open_extended(open), Ok(true));
            assert_eq!(
                c.candle_end(open, CalendarResolution::Minutes(1)),
                Ok(Some(open + SignedDuration::from_mins(1)))
            );
            assert_eq!(c.session_state(open), Ok(SessionState::OpenExtended));
            assert_eq!(c.is_order_entry_only(open), Ok(false));
            assert_eq!(c.is_open(close - SignedDuration::from_secs(1)), Ok(true));
            assert_eq!(c.is_open(close), Ok(false));
        }
        let friday_open = utc(night_open) + elapsed_days(4);
        // Singapore 30 switches from 05:14 SGT (21:14Z) on Monday 2026-10-12 to
        // the 04:44 SGT (20:44Z) sourced intersection starting opening day
        // 2026-10-13, so Friday 2026-10-16 wraps to 20:44Z Saturday.
        let friday_close = if key == K::OandaSingapore30Cfd {
            utc("2026-10-12T20:44:00Z")
        } else {
            utc(night_close)
        };
        let saturday_close = friday_close + elapsed_days(4);
        assert_eq!(c.is_open(friday_open), Ok(true));
        assert_eq!(
            c.trade_date(friday_open),
            Ok(Some(date_opt(2026, 10, 17).expect("Saturday")))
        );
        assert_eq!(
            c.session_bounds(friday_open),
            Ok(Some((friday_open, saturday_close)))
        );
        assert_eq!(c.is_open(saturday_close), Ok(false));
        assert_eq!(c.is_open(utc("2026-10-17T10:00:00Z")), Ok(false));
        assert_eq!(c.is_open(utc("2026-10-18T10:00:00Z")), Ok(false));
        assert_eq!(
            c.next_session_open_after(saturday_close),
            Ok(Some(utc(day_open) + elapsed_days(7)))
        );
        assert_eq!(key.as_str().parse::<K>(), Ok(key));
        assert_eq!(
            serde_json::from_str::<K>(&serde_json::to_string(&key).expect("serialize key"))
                .expect("deserialize key"),
            key
        );
    }
}

#[test]
fn night_and_next_day_have_closing_civil_trade_date_but_separate_bounds() {
    for (key, open, close) in [
        (
            K::OandaChina50Cfd,
            "2026-10-12T09:01:00Z",
            "2026-10-12T20:44:00Z",
        ),
        (
            K::OandaSingapore30Cfd,
            "2026-10-12T09:51:00Z",
            "2026-10-12T21:14:00Z",
        ),
    ] {
        let c = ExchangeCalendar::for_market_hours_key(key);
        assert_eq!(
            c.trade_date(utc(open)),
            Ok(Some(date_opt(2026, 10, 13).expect("Tuesday")))
        );
        assert_eq!(
            c.session_bounds(utc(open)),
            Ok(Some((utc(open), utc(close))))
        );
    }
}

#[test]
fn only_the_witnessed_current_publication_window_claims_coverage() {
    for key in [K::OandaChina50Cfd, K::OandaSingapore30Cfd] {
        let c = ExchangeCalendar::for_market_hours_key(key);
        assert_eq!(
            c.coverage()
                .coverage_on(date_opt(2026, 10, 12).expect("current date")),
            DateCoverage::Covered
        );
        let unaudited = date_opt(2026, 10, 9).expect("unaudited holiday date");
        assert_eq!(
            c.coverage().coverage_on(unaudited),
            DateCoverage::OutsideCoveredRange
        );
        assert_eq!(c.is_open(utc("2026-10-09T02:00:00Z")), Ok(true));
        assert!(matches!(
            c.is_closed_trade_date(unaudited, SessionKind::Both)
                .map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::UnresolvedGap { .. })
        ));
        assert!(matches!(
            c.is_open(utc("2021-02-15T02:00:00Z"))
                .map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::OutsideCoveredRange { .. })
        ));
        assert!(matches!(c.is_open(utc("2026-11-02T02:00:00Z")), Ok(true)));
        assert!(matches!(
            c.is_open(utc("2027-01-27T02:00:00Z"))
                .map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::OutsideCoveredRange { .. })
        ));
        assert!(
            c.holiday_on(date_opt(2026, 10, 19).expect("HK-only holiday"))
                .is_none()
        );
    }
}

#[test]
fn last_audited_tuesday_returns_complete_bounds_but_wednesday_queries_refuse() {
    for (key, open, close) in [
        (
            K::OandaChina50Cfd,
            "2027-01-26T09:01:00Z",
            "2027-01-26T20:44:00Z",
        ),
        (
            K::OandaSingapore30Cfd,
            "2027-01-26T09:51:00Z",
            "2027-01-26T20:44:00Z",
        ),
    ] {
        let c = ExchangeCalendar::for_market_hours_key(key);
        let past = date_opt(2027, 1, 27).expect("closing civil date past horizon");
        for instant in [utc(open), utc("2027-01-26T15:59:59Z")] {
            assert_eq!(c.is_open(instant), Ok(true));
            assert_eq!(c.session_bounds(instant), Ok(Some((utc(open), utc(close)))));
            assert!(
                matches!(c.trade_date(instant).map_err(|error| error.kind()), Err(CalendarQueryErrorKind::OutsideCoveredRange { date, .. }) if date == past)
            );
        }
        for instant in [
            utc("2027-01-26T16:00:00Z"),
            utc(close) - SignedDuration::from_secs(1),
            utc(close),
        ] {
            assert!(
                matches!(c.is_open(instant).map_err(|error| error.kind()), Err(CalendarQueryErrorKind::OutsideCoveredRange { date, .. }) if date == past)
            );
            assert!(
                matches!(c.session_bounds(instant).map_err(|error| error.kind()), Err(CalendarQueryErrorKind::OutsideCoveredRange { date, .. }) if date == past)
            );
        }
        assert!(
            matches!(c.candle_end(utc("2027-01-12T02:00:00Z"), CalendarResolution::Monthly).map_err(|error| error.kind()), Err(CalendarQueryErrorKind::OutsideCoveredRange { date, .. }) if date == past)
        );
    }
}

#[test]
fn witnessed_eras_answer_on_their_own_opening_days() {
    for (key, legacy, intersection_open_day_close, current) in [
        (
            K::OandaChina50Cfd,
            // Legacy `09:00 - 16:30; 17:00 - 04:45`, witnessed
            // 2021-03-03..2023-06-05.
            ("2022-06-07T01:00:00Z", "2022-06-07T08:30:00Z"),
            "2023-08-09T08:29:00Z",
            // The current grid nests inside the legacy print, so it is also
            // the undated changeover's sourced intersection.
            ("2023-08-08T01:01:00Z", "2023-08-09T08:44:00Z"),
        ),
        (
            K::OandaSingapore30Cfd,
            // Legacy `08:30 - 17:20; 17:50 - 04:45`.
            ("2022-06-07T00:30:00Z", "2022-06-07T09:20:00Z"),
            // The intersection keeps the earlier night close: 04:45, not the
            // current 05:14 (04:45 SGT on Aug 9 = 20:45 UTC on Aug 8).
            "2023-08-08T20:45:00Z",
            ("2023-08-08T00:31:00Z", "2023-08-09T09:19:00Z"),
        ),
    ] {
        let c = ExchangeCalendar::for_market_hours_key(key);
        let (legacy_open, legacy_close) = legacy;
        assert_eq!(
            c.is_open(utc(legacy_open)),
            Ok(true),
            "{key:?}: the legacy day open instant"
        );
        assert_eq!(
            c.is_open(utc(legacy_close)),
            Ok(false),
            "{key:?}: the legacy day close is end-exclusive"
        );
        let (current_open, current_close) = current;
        assert_eq!(
            c.is_open(utc(current_open)),
            Ok(true),
            "{key:?}: the intersection open instant"
        );
        assert_eq!(
            c.is_open(utc(current_close)),
            Ok(false),
            "{key:?}: the intersection close is end-exclusive"
        );
        assert_eq!(
            c.is_open(utc(intersection_open_day_close)),
            Ok(false),
            "{key:?}: the intersection day close instant stays closed"
        );
        // The witnessed span sits below the first audited window, so the
        // holiday classification refuses typed while sessions answer.
        let legacy_day = date_opt(2022, 6, 8).expect("valid date");
        assert!(matches!(
            c.is_closed_trade_date(legacy_day, SessionKind::Both)
                .map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::UnresolvedGap { .. })
        ));
    }
}

#[test]
fn books_refuse_below_their_2021_witness() {
    for key in [K::OandaChina50Cfd, K::OandaSingapore30Cfd] {
        let c = ExchangeCalendar::for_market_hours_key(key);
        let carried = date_opt(2021, 2, 15).expect("valid date");
        assert!(matches!(
            c.is_closed_trade_date(carried, SessionKind::Both)
                .map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::OutsideCoveredRange { .. })
        ));
    }
}
