// SPDX-License-Identifier: MIT-0

//! Cboe BZX and Investors Exchange equity exceptions, in New York time.

use super::prelude::*;
use jiff::{SignedDuration, civil::date};

#[test]
fn each_equity_calendar_has_its_own_audited_horizon() {
    for (exchange, first, last, expected) in [
        (
            Exchange::Iex,
            date(2016, 8, 19),
            date(2028, 12, 31),
            [118, 26, 0],
        ),
        (
            Exchange::CboeBzx,
            date(2010, 1, 1),
            date(2027, 12, 31),
            [170, 36, 1],
        ),
    ] {
        let cal = calendar_for_exchange(exchange);
        let coverage = cal.holiday_coverage().unwrap();
        assert_eq!((coverage.first(), coverage.last()), (first, last));
        let mut counts = [0; 3];
        let mut day = first;
        while day <= last {
            match cal.holiday_on(day).map(Holiday::kind) {
                None => {}
                Some(HolidayKind::Closed) => {
                    counts[0] += 1;
                    let noon = et((day.year(), day.month(), day.day()), (12, 0, 0));
                    assert_eq!(cal.is_accepting_orders(noon), Ok(false), "{exchange} {day}");
                }
                Some(HolidayKind::ReplacementBlocks(_)) => counts[1] += 1,
                Some(HolidayKind::Unsourced) => counts[2] += 1,
                Some(other) => panic!("{exchange} {day} unexpected {other:?}"),
            }
            day = day.tomorrow().unwrap();
        }
        assert_eq!(counts, expected, "{exchange}");
        let later = et((last.year() + 1, 1, 3), (12, 0, 0));
        assert_refused(
            cal.is_open(later),
            DateCoverage::OutsideCoveredRange,
            cal,
            later,
        );
    }
}

#[test]
fn iex_equity_holidays_begin_with_the_exchange() {
    let iex = calendar_for_exchange(Exchange::Iex);
    assert_eq!(iex.is_open(et((2016, 8, 18), (10, 0, 0))), Ok(false));
    assert_refused_variant(
        &iex.is_closed_trade_date(date(2016, 8, 18), SessionKind::Both),
        DateCoverage::UnresolvedGap,
        "predecessor ATS lies outside the IEX exchange identity",
    );
    assert_eq!(iex.is_open(et((2016, 8, 19), (10, 0, 0))), Ok(true));
    assert_eq!(iex.is_open(et((2016, 9, 5), (10, 0, 0))), Ok(false));
}

#[test]
fn exceptional_closures_and_unobserved_new_years() {
    for exchange in [Exchange::CboeBzx, Exchange::Iex] {
        let cal = calendar_for_exchange(exchange);
        for day in [
            (2018, 12, 5),
            (2022, 6, 20),
            (2025, 1, 9),
            (2026, 7, 3),
            (2027, 6, 18),
            (2027, 7, 5),
            (2027, 12, 24),
        ] {
            assert_eq!(
                cal.is_closed_trade_date(date(day.0, day.1, day.2), SessionKind::Both),
                Ok(true)
            );
            assert_eq!(cal.is_accepting_orders(et(day, (8, 0, 0))), Ok(false));
        }
        for day in [(2021, 6, 18), (2021, 12, 31), (2027, 12, 31)] {
            assert_eq!(cal.is_open_regular(et(day, (10, 0, 0))), Ok(true));
        }
    }
    let bzx = calendar_for_exchange(Exchange::CboeBzx);
    for day in [(2010, 4, 2), (2012, 10, 29), (2012, 10, 30)] {
        assert_eq!(bzx.is_open(et(day, (12, 0, 0))), Ok(false));
    }
    for day in [(2010, 12, 31), (2012, 10, 31)] {
        assert_eq!(bzx.is_open(et(day, (12, 0, 0))), Ok(true));
    }
}

fn shortened(cal: ExchangeCalendar, day: (i16, i8, i8), start: u32, close: u32) {
    let second = SignedDuration::from_secs(1);
    let open = et(day, (start, 0, 0));
    let regular = et(day, (9, 30, 0));
    let afternoon = et(day, (13, 0, 0));
    let end = et(day, (close, 0, 0));
    assert_eq!(cal.is_open(open - second), Ok(false));
    assert_eq!(cal.session_state(open), Ok(SessionState::OpenExtended));
    assert_eq!(
        cal.session_state(regular - second),
        Ok(SessionState::OpenExtended)
    );
    assert_eq!(cal.session_state(regular), Ok(SessionState::OpenRegular));
    assert_eq!(
        cal.session_state(afternoon - second),
        Ok(SessionState::OpenRegular)
    );
    assert_eq!(cal.session_state(afternoon), Ok(SessionState::OpenExtended));
    assert_eq!(
        cal.session_state(end - second),
        Ok(SessionState::OpenExtended)
    );
    assert_eq!(cal.is_accepting_orders(end), Ok(false));
    assert_eq!(
        cal.session_bounds_with(regular, SessionKind::Regular),
        Ok(Some((regular, afternoon)))
    );
}

#[test]
fn bzx_short_days_follow_the_era_and_the_specific_extended_close() {
    let bzx = calendar_for_exchange(Exchange::CboeBzx);
    for (day, queue, start, close) in [
        ((2010, 11, 26), None, 8, 14),
        ((2012, 11, 23), None, 8, 16),
        ((2012, 12, 24), None, 8, 14),
        ((2014, 11, 28), None, 8, 14),
        ((2014, 12, 24), Some((6, 0, 0)), 8, 14),
        ((2016, 11, 25), Some((6, 0, 0)), 7, 14),
        ((2018, 7, 3), Some((6, 0, 0)), 7, 14),
        ((2018, 11, 23), Some((6, 0, 0)), 7, 17),
        ((2024, 12, 24), Some((6, 0, 0)), 7, 17),
        ((2025, 7, 3), Some((2, 30, 0)), 4, 17),
        ((2026, 11, 27), Some((2, 30, 0)), 4, 17),
        ((2026, 12, 24), Some((2, 30, 0)), 4, 17),
    ] {
        let first = et(day, queue.unwrap_or((start, 0, 0)));
        assert_eq!(
            bzx.is_accepting_orders(first - SignedDuration::from_secs(1)),
            Ok(false)
        );
        assert_eq!(bzx.is_order_entry_only(first), Ok(queue.is_some()));
        shortened(bzx, day, start, close);
    }
    let withheld = et((2027, 11, 26), (12, 0, 0));
    assert_refused(
        bzx.is_open(withheld),
        DateCoverage::UnresolvedGap,
        bzx,
        withheld,
    );
}

#[test]
fn iex_short_days_keep_one_hour_of_post_market_trading() {
    let iex = calendar_for_exchange(Exchange::Iex);
    for day in [
        (2016, 11, 25),
        (2018, 7, 3),
        (2023, 7, 3),
        (2026, 11, 27),
        (2026, 12, 24),
        (2027, 11, 26),
        (2028, 7, 3),
        (2028, 11, 24),
    ] {
        shortened(iex, day, 8, 14);
    }
    assert_eq!(iex.is_open(et((2028, 7, 4), (12, 0, 0))), Ok(false));
}
