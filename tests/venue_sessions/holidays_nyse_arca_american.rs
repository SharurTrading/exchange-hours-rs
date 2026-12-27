// SPDX-License-Identifier: MIT-0

//! NYSE Group equity holidays and the two venues' distinct short sessions.

use super::prelude::*;
use jiff::{SignedDuration, civil::date};

const BOOKS: [Exchange; 2] = [Exchange::NyseArca, Exchange::NyseAmerican];

#[test]
fn group_closures_include_both_national_days_of_mourning() {
    for book in BOOKS {
        let calendar = calendar_for_exchange(book);
        for day in [
            (2012, 10, 29),
            (2012, 10, 30),
            (2018, 12, 5),
            (2025, 1, 9),
            (2026, 7, 3),
            (2026, 12, 25),
            (2027, 12, 24),
            (2028, 7, 4),
            (2029, 3, 30),
            (2029, 12, 25),
        ] {
            let trade = date(day.0, day.1, day.2);
            assert_eq!(
                calendar.is_closed_trade_date(trade, SessionKind::Both),
                Ok(true)
            );
            assert_eq!(calendar.is_accepting_orders(et(day, (6, 30, 0))), Ok(false));
            assert_eq!(calendar.trade_date(et(day, (10, 0, 0))), Ok(None));
        }
        assert_eq!(calendar.is_open(et((2027, 12, 31), (19, 59, 59))), Ok(true));
        assert_refused_variant(
            &calendar.is_open(et((2030, 1, 2), (10, 0, 0))),
            DateCoverage::OutsideCoveredRange,
            "the 2029 calendar stops at year-end",
        );
    }
}

#[test]
fn both_books_move_from_core_to_late_at_one_on_short_days() {
    let tick = SignedDuration::from_nanos(1);
    for book in BOOKS {
        let calendar = calendar_for_exchange(book);
        for (day, end) in [
            ((2017, 11, 24), 16),
            ((2018, 7, 3), 16),
            ((2018, 11, 23), 17),
            ((2018, 12, 24), 17),
            ((2019, 7, 3), 17),
            ((2021, 11, 26), 17),
            ((2026, 11, 27), 17),
            ((2026, 12, 24), 17),
            ((2027, 11, 26), 17),
            ((2028, 7, 3), 17),
            ((2029, 7, 3), 17),
            ((2029, 11, 23), 17),
            ((2029, 12, 24), 17),
        ] {
            let core = et(day, (9, 30, 0));
            let late = et(day, (13, 0, 0));
            let close = et(day, (end, 0, 0));
            assert_eq!(
                calendar.session_state(core - tick),
                Ok(SessionState::OpenExtended)
            );
            assert_eq!(calendar.session_state(core), Ok(SessionState::OpenRegular));
            assert_eq!(
                calendar.session_state(late - tick),
                Ok(SessionState::OpenRegular)
            );
            assert_eq!(calendar.session_state(late), Ok(SessionState::OpenExtended));
            assert_eq!(calendar.session_bounds(late), Ok(Some((late, close))));
            assert_eq!(calendar.is_open(close - tick), Ok(true));
            assert_eq!(calendar.is_accepting_orders(close), Ok(false));
        }
    }
}

#[test]
fn abbreviated_sessions_preserve_each_venues_queue() {
    let tick = SignedDuration::from_nanos(1);
    for (day, arca_hour) in [
        ((2018, 11, 23), 3),
        ((2020, 12, 24), 3),
        ((2021, 11, 26), 2),
        ((2026, 11, 27), 2),
    ] {
        for (book, queue, first) in [
            (Exchange::NyseArca, arca_hour, 4),
            (Exchange::NyseAmerican, 6, 7),
        ] {
            let calendar = calendar_for_exchange(book);
            let start = et(day, (queue, 30, 0));
            let open = et(day, (first, 0, 0));
            assert_eq!(calendar.is_accepting_orders(start - tick), Ok(false));
            assert_eq!(calendar.is_order_entry_only(start), Ok(true));
            assert_eq!(calendar.is_open(open - tick), Ok(false));
            assert_eq!(calendar.session_state(open), Ok(SessionState::OpenExtended));
        }
    }
    let american = calendar_for_exchange(Exchange::NyseAmerican);
    assert_eq!(
        american.is_order_entry_only(et((2026, 12, 24), (6, 30, 0))),
        Ok(true)
    );
}

#[test]
fn arca_holiday_removes_the_previous_night_and_keeps_the_next_trade_date() {
    let arca = calendar_for_exchange(Exchange::NyseArca);
    for evening in [
        (2026, 12, 24),
        (2026, 12, 31),
        (2027, 1, 17),
        (2027, 11, 24),
        (2028, 7, 3),
        (2029, 3, 29),
    ] {
        assert_eq!(
            arca.is_accepting_orders(et(evening, (20, 59, 0))),
            Ok(false),
            "{evening:?}"
        );
        assert_eq!(
            arca.is_open(et(evening, (21, 0, 0))),
            Ok(false),
            "{evening:?}"
        );
    }
    for (evening, trade) in [
        ((2026, 12, 23), (2026, 12, 24)),
        ((2026, 12, 27), (2026, 12, 28)),
        ((2027, 1, 18), (2027, 1, 19)),
        ((2027, 11, 25), (2027, 11, 26)),
        ((2028, 7, 2), (2028, 7, 3)),
        ((2029, 4, 1), (2029, 4, 2)),
    ] {
        let queue = et(evening, (20, 59, 0));
        let open = et(evening, (21, 0, 0));
        assert_eq!(
            arca.is_accepting_orders(queue - SignedDuration::from_secs(1)),
            Ok(false)
        );
        assert_eq!(arca.is_order_entry_only(queue), Ok(true), "{evening:?}");
        assert_eq!(
            arca.trade_date(open),
            Ok(Some(date(trade.0, trade.1, trade.2)))
        );
        assert_eq!(
            arca.session_bounds(open),
            Ok(Some((open, et(trade, (4, 0, 0)))))
        );
    }
}

#[test]
fn pre_pillar_amex_closes_at_one_while_arca_gives_eligible_equities_three_more_hours() {
    let arca = calendar_for_exchange(Exchange::NyseArca);
    let american = calendar_for_exchange(Exchange::NyseAmerican);
    let tick = SignedDuration::from_nanos(1);
    for day in [
        (2010, 11, 26),
        (2011, 11, 25),
        (2012, 12, 24),
        (2013, 7, 3),
        (2014, 7, 3),
        (2015, 11, 27),
        (2016, 11, 25),
        (2017, 7, 3),
    ] {
        let core_end = et(day, (13, 0, 0));
        let late_end = et(day, (16, 0, 0));
        assert_eq!(american.is_open(core_end - tick), Ok(true));
        assert_eq!(american.is_open(core_end), Ok(false));
        assert_eq!(arca.is_order_entry_only(et(day, (3, 30, 0))), Ok(true));
        assert_eq!(
            arca.session_state(core_end - tick),
            Ok(SessionState::OpenRegular)
        );
        assert_eq!(arca.session_state(core_end), Ok(SessionState::OpenExtended));
        assert_eq!(arca.is_open(late_end - tick), Ok(true));
        assert_eq!(arca.is_open(late_end), Ok(false));
    }
}
