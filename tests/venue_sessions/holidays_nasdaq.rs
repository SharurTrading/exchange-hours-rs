// SPDX-License-Identifier: MIT-0

//! Nasdaq Stock Market holiday dispositions and phase boundaries.

use crate::support::zones::NEW_YORK;
use crate::support::{date_opt, elapsed_days, local_opt};
use exchange_hours::{
    CalendarQueryErrorKind, Exchange, ExchangeCalendar, Holiday, HolidayKind, SessionKind,
    SessionState, calendar_for_exchange,
};
use jiff::SignedDuration;
use jiff::civil::Date;

fn nasdaq() -> ExchangeCalendar {
    calendar_for_exchange(Exchange::Nasdaq)
}

fn et(date: (i16, i8, i8), time: (u32, u32, u32)) -> jiff::Timestamp {
    local_opt(&NEW_YORK, date, time).expect("fixture must be an unambiguous New York instant")
}

fn day(cell: (i16, i8, i8)) -> Date {
    date_opt(cell.0, cell.1, cell.2).expect("fixture must be a valid date")
}

fn row_of(cell: (i16, i8, i8)) -> Option<HolidayKind> {
    nasdaq().holiday_on(day(cell)).map(Holiday::kind)
}

fn assert_closed(cell: (i16, i8, i8), label: &str) {
    let calendar = nasdaq();
    let date = day(cell);
    assert_eq!(
        row_of(cell),
        Some(HolidayKind::Closed),
        "{label}: {cell:?} carries the closure row"
    );
    // The normal week sources to the 2010-01-01 floor, so every closure date
    // inside the audited window answers through the date-aware surface.
    assert!(
        !calendar
            .is_open(et(cell, (10, 0, 0)))
            .expect("a covered closure date answers"),
        "{label}: {cell:?} is closed mid-morning"
    );
    assert!(
        calendar
            .is_closed_trade_date(date, SessionKind::Both)
            .expect("the closure date is inside the audited window"),
        "{label}: {cell:?} is a closed trade date"
    );
}

fn assert_early_close(cell: (i16, i8, i8), label: &str) {
    let calendar = nasdaq();
    let cutoff = et(cell, (13, 0, 0));
    assert_eq!(
        row_of(cell),
        Some(HolidayKind::EarlyClose {
            close_ssm: 13 * 3_600
        }),
        "{label}: {cell:?} carries the printed 1:00 p.m. close"
    );
    assert!(
        calendar
            .is_open(cutoff - SignedDuration::from_nanos(1))
            .expect("a covered early-close date answers"),
        "{label}: open one nanosecond before the close"
    );
    assert!(
        !calendar
            .is_open(cutoff)
            .expect("a covered early-close date answers"),
        "{label}: closed at the close (end-exclusive)"
    );
    assert!(
        !calendar
            .is_open(et(cell, (13, 30, 0)))
            .expect("a covered early-close date answers"),
        "{label}: the sheet states no post-close session, and none answers"
    );
    // The pre-market open (07:00 below 2013-03-18, 04:00 from it) is untouched
    // by a final-close clip.
    assert!(
        calendar
            .is_open(et(cell, (9, 0, 0)))
            .expect("a covered early-close date answers"),
        "{label}: the pre-market session runs to 09:30 as on any day"
    );
}

#[test]
fn the_2012_calendar_closures_and_remaining_scalar() {
    // The first year the sheet prints the cash market's early close times.
    assert_early_close((2012, 12, 24), "2012 Christmas Eve");
    assert_closed((2012, 7, 4), "2012 Independence Day");
    assert_closed((2012, 12, 25), "2012 Christmas");
}

#[test]
fn both_sandy_closures_are_sourced() {
    assert_closed((2012, 10, 29), "2012 Sandy Monday (ETA2012-44)");
    assert_closed((2012, 10, 30), "2012 Sandy Tuesday (ETA2012-45)");
    // The markets reopened Wednesday; the row fence answers and, since the
    // 2026-09-30 floor sourcing, so do the 2012 date-aware queries. Each
    // closure day places no trade date.
    assert_eq!(row_of((2012, 10, 31)), None, "2012-10-31 is audited normal");
    assert!(
        nasdaq()
            .trade_date(et((2012, 10, 29), (10, 0, 0)))
            .expect("the instant is inside the audited window")
            .is_none(),
        "a fully closed day places no trade date"
    );
    assert!(
        nasdaq()
            .trade_date(et((2012, 10, 30), (10, 0, 0)))
            .expect("the instant is inside the audited window")
            .is_none(),
        "the Sandy Tuesday places no trade date either"
    );
    assert!(
        nasdaq()
            .is_closed_trade_date(day((2012, 10, 29)), SessionKind::Both)
            .expect("the settlement walk stays inside sourced data"),
        "the Sandy Monday is a closed trade date"
    );
    assert!(
        nasdaq()
            .is_closed_trade_date(day((2012, 10, 30)), SessionKind::Both)
            .expect("the settlement walk stays inside sourced data"),
        "the Sandy Tuesday is a closed trade date"
    );
}

#[test]
fn pre_horizon_rows_fence_data_and_date_aware_queries_answer() {
    // The normal week sources to the 2010-01-01 floor (the operator's own SEC
    // filings and archived Trading Hours page), so a 2012 early-close date the
    // holiday table answers now answers through the date-aware contract too:
    // regular matching ends at 13:00, with extended matching until 17:00.
    let calendar = nasdaq();
    assert!(
        calendar
            .is_open(et((2012, 11, 23), (10, 0, 0)))
            .expect("2012-11-23 is inside the sourced span"),
        "the 2012 early close is open mid-morning"
    );
    assert!(
        !calendar
            .is_open_regular(et((2012, 11, 23), (13, 0, 0)))
            .expect("2012-11-23 is inside the sourced span"),
        "the printed 1:00 p.m. close is end-exclusive"
    );
}

#[test]
fn the_2025_2026_rows() {
    assert_closed((2025, 7, 4), "2025 Independence Day");
    assert_closed((2026, 12, 25), "2026 Christmas");
}

#[test]
fn the_mourning_day_is_sourced_from_the_operators_own_alert() {
    // The operator's own 2025 sheet omits 2025-01-09; Equity Trader Alert
    // 2025-1 (the Wayback replay of capture 20250122151135, retrieved
    // 2026-10-09 UTC) states the closure in the operator's own session
    // language, so the row is a sourced closure.
    assert_closed((2018, 12, 5), "2018 National Day of Mourning");
    assert_closed((2025, 1, 9), "2025 National Day of Mourning");
    assert_eq!(
        row_of((2025, 1, 20)),
        Some(HolidayKind::Closed),
        "MLK 2025 still ships"
    );
}

#[test]
fn every_scalar_early_close_is_the_printed_one_oclock() {
    let calendar = nasdaq();
    let coverage = calendar.holiday_coverage().expect("nasdaq ships a table");
    let mut date = coverage.first();
    let mut closed = 0_u32;
    let mut early = 0_u32;
    let mut unsourced = 0_u32;
    let mut replacements = 0_u32;
    while date <= coverage.last() {
        match calendar.holiday_on(date).map(Holiday::kind) {
            Some(HolidayKind::Closed) => closed += 1,
            Some(HolidayKind::EarlyClose { close_ssm }) => {
                early += 1;
                assert_eq!(
                    close_ssm,
                    13 * 3_600,
                    "every early close is 13:00 ET: {date}"
                );
            }
            Some(HolidayKind::Unsourced) => unsourced += 1,
            Some(HolidayKind::ReplacementBlocks(_)) => replacements += 1,
            Some(other) => panic!("{date} carries {other:?}: the table ships no other kind"),
            None => {}
        }
        date = date
            .checked_add(elapsed_days(1))
            .expect("the walk stays representable");
    }
    assert_eq!(closed + early + unsourced + replacements, 207);
    assert_eq!(unsourced, 0);
    assert_eq!(replacements, 36);
}

#[test]
fn the_window_ends_where_the_operator_stops_publishing() {
    let calendar = nasdaq();
    let coverage = calendar.holiday_coverage().expect("nasdaq ships a table");
    assert_eq!(
        coverage.last(),
        day((2027, 12, 31)),
        "the 2027 operator calendar supplies a complete year of disposition dates"
    );
    let error = calendar
        .is_open(et((2028, 1, 3), (10, 0, 0)))
        .expect_err("2028-01-03 is outside the audited window");
    assert!(
        matches!(
            error.kind(),
            CalendarQueryErrorKind::OutsideCoveredRange { .. }
        ),
        "the horizon refusal is OutsideCoveredRange, got {error:?}"
    );
}

fn assert_abbreviated_sessions(date: (i16, i8, i8), premarket_hour: u32) {
    let calendar = nasdaq();
    let premarket = et(date, (premarket_hour, 0, 0));
    let regular_open = et(date, (9, 30, 0));
    let regular_close = et(date, (13, 0, 0));
    let extended_close = et(date, (17, 0, 0));
    let tick = SignedDuration::from_nanos(1);
    assert!(matches!(
        row_of(date),
        Some(HolidayKind::ReplacementBlocks(_))
    ));
    assert_eq!(calendar.is_open(premarket - tick), Ok(false));
    assert_eq!(calendar.is_open(premarket), Ok(true));
    assert_eq!(
        calendar.session_state(regular_open),
        Ok(SessionState::OpenRegular)
    );
    assert_eq!(calendar.is_open(regular_close - tick), Ok(true));
    assert_eq!(
        calendar.session_state(regular_close),
        Ok(SessionState::OpenExtended)
    );
    assert_eq!(calendar.is_open(extended_close - tick), Ok(true));
    assert_eq!(calendar.is_open(extended_close), Ok(false));
    assert_eq!(calendar.trade_date(regular_close), Ok(Some(day(date))));
}

#[test]
fn dated_early_closes_keep_extended_matching_until_1700() {
    for date in [(2010, 11, 26), (2011, 11, 25)] {
        assert_abbreviated_sessions(date, 7);
    }
    for date in [
        (2013, 7, 3),
        (2014, 7, 3),
        (2018, 7, 3),
        (2018, 11, 23),
        (2019, 11, 29),
        (2019, 12, 24),
        (2020, 11, 27),
        (2020, 12, 24),
        (2022, 11, 25),
        (2023, 7, 3),
        (2023, 11, 24),
        (2024, 11, 29),
        (2024, 12, 24),
        (2025, 11, 28),
        (2026, 11, 27),
    ] {
        assert_abbreviated_sessions(date, 4);
    }
}

#[test]
fn recovered_historical_abbreviated_sessions_keep_matching_until_1700() {
    assert_abbreviated_sessions((2012, 7, 3), 7);
    assert_abbreviated_sessions((2012, 11, 23), 7);
    assert_abbreviated_sessions((2013, 11, 29), 4);
    assert_abbreviated_sessions((2013, 12, 24), 4);
    assert_abbreviated_sessions((2014, 11, 28), 4);
    assert_abbreviated_sessions((2014, 12, 24), 4);
    assert_abbreviated_sessions((2015, 11, 27), 4);
    assert_abbreviated_sessions((2015, 12, 24), 4);
    assert_abbreviated_sessions((2016, 11, 25), 4);
    assert_abbreviated_sessions((2017, 7, 3), 4);
    assert_abbreviated_sessions((2017, 11, 24), 4);
    assert_abbreviated_sessions((2018, 12, 24), 4);
    assert_abbreviated_sessions((2019, 7, 3), 4);
    assert_abbreviated_sessions((2021, 11, 26), 4);
    assert_abbreviated_sessions((2024, 7, 3), 4);
    assert_abbreviated_sessions((2025, 7, 3), 4);
    assert_abbreviated_sessions((2025, 12, 24), 4);
}

#[test]
fn the_2027_calendar_and_published_abbreviated_sessions() {
    for date in [
        (2027, 1, 1),
        (2027, 1, 18),
        (2027, 2, 15),
        (2027, 3, 26),
        (2027, 5, 31),
        (2027, 6, 18),
        (2027, 7, 5),
        (2027, 9, 6),
        (2027, 11, 25),
        (2027, 12, 24),
    ] {
        assert_closed(date, "2027 Nasdaq trading calendar");
    }
    for date in [(2026, 12, 24), (2027, 11, 26)] {
        assert_abbreviated_sessions(date, 4);
    }
    assert_eq!(nasdaq().is_open(et((2027, 12, 31), (10, 0, 0))), Ok(true));
}
