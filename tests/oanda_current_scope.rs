// SPDX-License-Identifier: MIT-0

//! Witnessed TRY sessions within OANDA's published Forex holiday scope.

mod support;

use crate::support::date_opt;
use exchange_hours::{ExchangeCalendar, MarketHoursKey, SessionKind, SessionState};
use jiff::{SignedDuration, Timestamp};

fn utc(value: &str) -> Timestamp {
    value.parse().expect("valid UTC fixture")
}

#[test]
fn current_try_queries_answer_the_daily_grid_across_the_european_clock_change() {
    let calendar = ExchangeCalendar::for_market_hours_key(MarketHoursKey::OandaTryFx);
    for (day, open, close) in [
        (12, "2026-10-12T06:00:00Z", "2026-10-12T15:00:00Z"),
        (23, "2026-10-23T06:00:00Z", "2026-10-23T15:00:00Z"),
        (26, "2026-10-26T07:00:00Z", "2026-10-26T16:00:00Z"),
        (30, "2026-10-30T07:00:00Z", "2026-10-30T16:00:00Z"),
    ] {
        let date = date_opt(2026, 10, day).expect("valid date");
        assert_eq!(calendar.is_open(utc(open)), Ok(true));
        assert_eq!(
            calendar.session_bounds(utc(open)),
            Ok(Some((utc(open), utc(close))))
        );
        assert_eq!(calendar.trade_date(utc(open)), Ok(Some(date)));
        assert_eq!(
            calendar.is_closed_trade_date(date, SessionKind::Both),
            Ok(false)
        );
        assert_eq!(
            calendar.is_open(utc(close) - SignedDuration::from_secs(1)),
            Ok(true)
        );
        assert_eq!(calendar.session_state(utc(close)), Ok(SessionState::Closed));
        assert_eq!(calendar.is_maintenance(utc(close)), Ok(false));
    }
}

#[test]
fn current_try_next_open_answers_without_turning_its_overnight_gap_into_maintenance() {
    let calendar = ExchangeCalendar::for_market_hours_key(MarketHoursKey::OandaTryFx);
    let before_open = utc("2026-10-12T00:00:00Z");
    assert_eq!(calendar.is_open(before_open), Ok(false));
    assert_eq!(
        calendar.next_session_open_after(before_open),
        Ok(Some(utc("2026-10-12T06:00:00Z")))
    );
    let overnight = utc("2026-10-12T18:00:00Z");
    assert_eq!(calendar.is_open(overnight), Ok(false));
    assert_eq!(calendar.session_state(overnight), Ok(SessionState::Closed));
    assert_eq!(
        calendar.next_session_open_after(overnight),
        Ok(Some(utc("2026-10-13T06:00:00Z")))
    );
}

#[test]
fn try_coverage_refuses_dates_before_the_witness_and_after_publication() {
    let calendar = ExchangeCalendar::for_market_hours_key(MarketHoursKey::OandaTryFx);
    for date in ["2025-11-14T12:00:00Z", "2027-01-27T12:00:00Z"] {
        assert!(calendar.is_open(utc(date)).is_err());
    }
    assert!(
        calendar
            .next_session_open_after(utc("2027-01-26T17:00:00Z"))
            .is_err()
    );
}

#[test]
fn archived_try_grid_answers_from_the_first_witnessed_opening_day() {
    let calendar = ExchangeCalendar::for_market_hours_key(MarketHoursKey::OandaTryFx);
    assert_eq!(
        calendar.session_bounds(utc("2025-11-17T07:00:00Z")),
        Ok(Some((
            utc("2025-11-17T07:00:00Z"),
            utc("2025-11-17T16:00:00Z")
        )))
    );
}

#[test]
fn try_forex_holiday_reopens_leave_no_session_on_christmas_or_new_years_day() {
    let calendar = ExchangeCalendar::for_market_hours_key(MarketHoursKey::OandaTryFx);
    for (eve, holiday, midday, next_open) in [
        (
            (2025, 12, 24),
            (2025, 12, 25),
            "2025-12-25T12:00:00Z",
            "2025-12-26T07:00:00Z",
        ),
        (
            (2025, 12, 31),
            (2026, 1, 1),
            "2026-01-01T12:00:00Z",
            "2026-01-02T07:00:00Z",
        ),
    ] {
        let (year, month, day) = eve;
        assert_eq!(
            calendar.is_closed_trade_date(date_opt(year, month, day).unwrap(), SessionKind::Both),
            Ok(false)
        );
        let (year, month, day) = holiday;
        assert_eq!(
            calendar.is_closed_trade_date(date_opt(year, month, day).unwrap(), SessionKind::Both),
            Ok(true)
        );
        assert_eq!(calendar.is_open(utc(midday)), Ok(false));
        assert_eq!(
            calendar.next_session_open_after(utc(midday)),
            Ok(Some(utc(next_open)))
        );
    }
}

#[test]
fn uk_fx_year_end_closures_preserve_the_eve_bounds_and_next_open() {
    let fx = ExchangeCalendar::for_market_hours_key(MarketHoursKey::OandaFx);
    let try_fx = ExchangeCalendar::for_market_hours_key(MarketHoursKey::OandaTryFx);
    for (
        holiday,
        midday,
        sunday_fx_open,
        monday_try_open,
        eve_fx_last,
        eve_fx_close,
        eve_try_last,
        eve_try_close,
    ) in [
        (
            (2026, 12, 25),
            "2026-12-25T12:00:00Z",
            "2026-12-27T22:05:00Z",
            "2026-12-28T07:00:00Z",
            "2026-12-24T21:58:59Z",
            "2026-12-24T21:59:00Z",
            "2026-12-24T15:59:59Z",
            "2026-12-24T16:00:00Z",
        ),
        (
            (2027, 1, 1),
            "2027-01-01T12:00:00Z",
            "2027-01-03T22:05:00Z",
            "2027-01-04T07:00:00Z",
            "2026-12-31T21:58:59Z",
            "2026-12-31T21:59:00Z",
            "2026-12-31T15:59:59Z",
            "2026-12-31T16:00:00Z",
        ),
    ] {
        let date = date_opt(holiday.0, holiday.1, holiday.2).expect("valid trade date");
        for (calendar, eve_last, eve_close, next_open) in [
            (fx, eve_fx_last, eve_fx_close, sunday_fx_open),
            (try_fx, eve_try_last, eve_try_close, monday_try_open),
        ] {
            assert_eq!(calendar.is_open(utc(eve_last)), Ok(true));
            assert_eq!(calendar.is_open(utc(eve_close)), Ok(false));
            assert_eq!(
                calendar.is_closed_trade_date(date, SessionKind::Both),
                Ok(true)
            );
            assert_eq!(
                calendar.session_state(utc(midday)),
                Ok(SessionState::Closed)
            );
            assert_eq!(
                calendar.next_session_open_after(utc(midday)),
                Ok(Some(utc(next_open)))
            );
        }
    }
}

#[test]
fn uk_treasury_cfds_follow_the_explicit_thanksgiving_closes() {
    let calendar = ExchangeCalendar::for_market_hours_key(MarketHoursKey::OandaUsBondCfd);
    for (open, close) in [
        ("2026-11-25T23:01:00Z", "2026-11-26T17:59:00Z"),
        ("2026-11-26T23:01:00Z", "2026-11-27T18:14:00Z"),
    ] {
        assert_eq!(
            calendar.session_bounds(utc(open)),
            Ok(Some((utc(open), utc(close))))
        );
        assert_eq!(
            calendar.is_open(utc(close) - SignedDuration::from_secs(1)),
            Ok(true)
        );
        assert_eq!(calendar.is_open(utc(close)), Ok(false));
    }
    assert_eq!(calendar.is_open(utc("2026-12-23T12:00:00Z")), Ok(true));
    assert!(calendar.is_open(utc("2026-12-24T12:00:00Z")).is_err());
}

#[test]
fn uk_us_commodity_cfds_keep_the_published_holiday_bounds() {
    let calendar = ExchangeCalendar::for_market_hours_key(MarketHoursKey::OandaUsCommodityCfd);
    for (open, close) in [
        ("2026-11-25T23:01:00Z", "2026-11-26T19:29:00Z"),
        ("2026-11-26T23:01:00Z", "2026-11-27T19:44:00Z"),
        ("2026-12-23T23:01:00Z", "2026-12-24T18:44:00Z"),
        ("2026-12-30T23:01:00Z", "2026-12-31T21:59:00Z"),
        ("2027-01-17T23:01:00Z", "2027-01-18T19:29:00Z"),
        ("2027-01-18T23:01:00Z", "2027-01-19T21:59:00Z"),
    ] {
        assert_eq!(
            calendar.session_bounds(utc(open)),
            Ok(Some((utc(open), utc(close))))
        );
        assert_eq!(
            calendar.is_open(utc(close) - SignedDuration::from_secs(1)),
            Ok(true)
        );
        assert_eq!(calendar.is_open(utc(close)), Ok(false));
    }
    for (year, month, day) in [(2026, 12, 25), (2027, 1, 1)] {
        let date = date_opt(year, month, day).expect("valid trade date");
        assert_eq!(
            calendar.is_closed_trade_date(date, SessionKind::Both),
            Ok(true)
        );
    }
}

#[test]
fn uk_spot_metals_and_us_indices_have_distinct_holiday_sessions() {
    let metals = ExchangeCalendar::for_market_hours_key(MarketHoursKey::OandaMetals);
    let indices = ExchangeCalendar::for_market_hours_key(MarketHoursKey::OandaUsIndexCfd);
    for (calendar, open, close) in [
        (metals, "2026-11-25T23:05:00Z", "2026-11-26T19:29:00Z"),
        (metals, "2026-11-26T23:01:00Z", "2026-11-27T19:44:00Z"),
        (metals, "2026-12-23T23:05:00Z", "2026-12-24T18:44:00Z"),
        (metals, "2027-01-17T23:05:00Z", "2027-01-18T19:29:00Z"),
        (metals, "2027-01-18T23:01:00Z", "2027-01-19T21:59:00Z"),
        (indices, "2026-11-25T23:01:00Z", "2026-11-26T17:59:00Z"),
        (indices, "2026-11-26T23:01:00Z", "2026-11-27T18:14:00Z"),
        (indices, "2026-12-23T23:01:00Z", "2026-12-24T18:14:00Z"),
        (indices, "2027-01-17T23:01:00Z", "2027-01-18T17:59:00Z"),
    ] {
        assert_eq!(
            calendar.session_bounds(utc(open)),
            Ok(Some((utc(open), utc(close))))
        );
        assert_eq!(
            calendar.is_open(utc(close) - SignedDuration::from_secs(1)),
            Ok(true)
        );
        assert_eq!(calendar.is_open(utc(close)), Ok(false));
    }
    for calendar in [metals, indices] {
        for (year, month, day) in [(2026, 12, 25), (2027, 1, 1)] {
            let date = date_opt(year, month, day).expect("valid trade date");
            assert_eq!(
                calendar.is_closed_trade_date(date, SessionKind::Both),
                Ok(true)
            );
        }
    }
}
