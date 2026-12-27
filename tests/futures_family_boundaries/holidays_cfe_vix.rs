// SPDX-License-Identifier: MIT-0

//! Built-in holiday rows and audited windows for CFE and VIX futures.
//!
//! One table serves both identities, so every case below is asserted through
//! the key and the venue agreement is asserted once at the end.
//!
//! CFE's pre-migration era adds one shape the post-2018 windows never exercise:
//! on the 2014-06-22 grid the next business day's session begins 15:30 CT the
//! previous afternoon, but every pre-migration holiday chart and notice prints
//! the day-after column as beginning 5:00 p.m. on the holiday, so the day after
//! a scalar adjustment uses `LateOpen` for the day after a Mon-Thu holiday.
//! The independently sourced pre-migration Thanksgiving dates and 2017
//! Memorial Day use complete replacement blocks on the next business day.
//!
//! The 2025 rows are not copies of the 2026 shapes and the suite says so: Good
//! Friday 2025-04-18 is a closure where 2026-04-03 is an early close, and
//! 2025-01-09 carries the National Day of Mourning replacement. The
//! pre-2025 rows are the 2017 rules-page shapes, the recovered 2014-2016 press
//! releases and information circulars, and the per-holiday notices of
//! 2018-2024, tested per year band below; 2017-07-03 was the windows' one
//! `Unsourced` date until 2026-10-10 UTC, when CFEIC17-022 keyed its 12:15 row.

use crate::support::zones::US_CENTRAL;
use crate::support::{date_opt, elapsed_days, local_opt};
use exchange_hours::{
    CalendarQueryError, CalendarQueryErrorKind, CalendarResolution, EvidenceTier,
    ExceptionBlockKind, Exchange, ExchangeCalendar, Holiday, HolidayKind, MarketHoursKey,
    SessionKind, calendar_for_exchange, calendar_for_market_hours_key,
};
use jiff::civil::Date;
use jiff::{SignedDuration, Timestamp};

fn cfe() -> ExchangeCalendar {
    calendar_for_market_hours_key(MarketHoursKey::CfeVix)
}

fn ct(date: (i16, i8, i8), time: (u32, u32, u32)) -> Timestamp {
    local_opt(&US_CENTRAL, date, time).expect("fixture must be an unambiguous Chicago instant")
}

fn day(year: i16, month: i8, date: i8) -> Date {
    date_opt(year, month, date).expect("fixture must be a valid date")
}

fn date_of(cell: (i16, i8, i8)) -> Date {
    day(cell.0, cell.1, cell.2)
}

fn early_close_at(minutes: u32) -> HolidayKind {
    HolidayKind::EarlyClose {
        close_ssm: minutes * 60,
    }
}

/// Asserts a date's row kind, that it is closed at the cutoff and open the
/// nanosecond before it, and that the bounded search still finds a session
/// inside the date rather than reporting the day absent.
fn assert_early_close(cell: (i16, i8, i8), minutes: u32, label: &str) {
    let calendar = cfe();
    let (hour, minute) = (minutes / 60, minutes % 60);
    let cutoff = ct(cell, (hour, minute, 0));

    assert_eq!(
        calendar.holiday_on(date_of(cell)).map(Holiday::kind),
        Some(early_close_at(minutes)),
        "{label}: {cell:?} carries the printed close"
    );
    assert!(
        calendar
            .is_open(cutoff - SignedDuration::from_nanos(1))
            .expect("the coverage contract must answer a covered date"),
        "{label}: {cell:?} is open one nanosecond before its close"
    );
    assert!(
        !calendar
            .is_open(cutoff)
            .expect("the coverage contract must answer a covered date"),
        "{label}: {cell:?} is closed at its close (closes are end-exclusive)"
    );
    assert_eq!(
        calendar
            .session_bounds(ct(cell, (hour, minute - 1, 0)))
            .expect("the coverage contract must answer a covered date"),
        Some((ct(cell, (8, 30, 0)), cutoff)),
        "{label}: {cell:?} still begins at the normal regular open"
    );
    assert_eq!(
        calendar
            .candle_end(ct(cell, (hour, minute - 1, 0)), CalendarResolution::Daily)
            .expect("the coverage contract must answer a covered date"),
        Some(cutoff),
        "{label}: {cell:?} candle edge is the printed close"
    );
    // The 15:00-16:00 CT extended window opens after the cutoff, so it is gone.
    assert!(
        !calendar
            .is_open(ct(cell, (15, 30, 0)))
            .expect("the coverage contract must answer a covered date"),
        "{label}: {cell:?} has no afternoon extended window"
    );
}

/// The pre-migration half of [`assert_early_close`], for the 2017 rows.
///
/// The grid those rows sit on is the one the 2017 captures print: the next
/// trade date's extended hours begin at the 15:30 CT tail session of the
/// holiday itself (`3:30 p.m. (previous day) to 8:30 a.m.`), so an instant at
/// 15:30 on one of these holidays belongs to the *following* trade date and
/// answers open, and the daily envelope at 09:00 is the overnight leg that
/// opened the prior evening rather than a regular session. The assertions
/// name that shape instead of borrowing the 2021-grid probes.
fn assert_early_close_pre_migration(cell: (i16, i8, i8), minutes: u32, label: &str) {
    let calendar = cfe();
    let (hour, minute) = (minutes / 60, minutes % 60);
    let cutoff = ct(cell, (hour, minute, 0));

    assert_eq!(
        calendar.holiday_on(date_of(cell)).map(Holiday::kind),
        Some(early_close_at(minutes)),
        "{label}: {cell:?} carries the printed close"
    );
    assert!(
        calendar
            .is_open(cutoff - SignedDuration::from_nanos(1))
            .expect("the coverage contract must answer a covered date"),
        "{label}: {cell:?} is open one nanosecond before its close"
    );
    assert!(
        !calendar
            .is_open(cutoff)
            .expect("the coverage contract must answer a covered date"),
        "{label}: {cell:?} is closed at its close (closes are end-exclusive)"
    );
    // Dead after the printed close: 13:00 CT is past both instants the era
    // prints (10:30 and 12:15).
    assert!(
        !calendar
            .is_open(ct(cell, (13, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        "{label}: {cell:?} is dead after its printed close"
    );
}

/// The shortened morning still answers for the holiday's own trade date.
///
/// Split out of [`assert_early_close_pre_migration`] because one shipped row
/// cannot make this probe: 2017-07-04's overnight leg opened on the withheld
/// 2017-07-03, so every instant inside that leg refuses on the withheld day
/// rather than answering.
fn assert_pre_migration_morning(cell: (i16, i8, i8), label: &str) {
    let calendar = cfe();
    assert!(
        calendar
            .is_open(ct(cell, (9, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        "{label}: {cell:?} trades its shortened morning"
    );
    assert_eq!(
        calendar
            .trade_date(ct(cell, (9, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        Some(date_of(cell)),
        "{label}: {cell:?} still owns its morning"
    );
}

/// Asserts a date's row is `Closed` and no session at all belongs to it.
fn assert_closed(cell: (i16, i8, i8), label: &str) {
    let calendar = cfe();
    let date = date_of(cell);

    assert_eq!(
        calendar.holiday_on(date).map(Holiday::kind),
        Some(HolidayKind::Closed),
        "{label}: {cell:?} is a closure"
    );
    // The closure's own wrap-opening day sits inside the audited window for
    // every row this helper asserts: the earliest is 2017-04-14, whose wrap
    // opened 2017-04-13, four days inside the 2017-04-10 window start. (The
    // 2014-12-25 closure sits one window day from the edge and its queries
    // refuse naming the out-of-window opening day; it is asserted beside its
    // own row instead.)
    assert!(
        calendar
            .is_closed_trade_date(date, SessionKind::Both)
            .expect("the coverage contract must answer a covered date"),
        "{label}: {cell:?} has no session in either phase"
    );
    // The probes are hours the holiday trade date itself owns on both era
    // grids: the overnight leg and the regular window. 15:30 CT is
    // deliberately absent — on the pre-migration grid that instant belongs to
    // the *next* trade date's opening tail (the rules page's own
    // `3:30 p.m. (previous day) to 8:30 a.m.` cell), so it is not an hour the
    // closure answers for.
    for probe in [(2, 0, 0), (10, 0, 0), (12, 0, 0)] {
        assert!(
            !calendar
                .is_open(ct(cell, probe))
                .expect("the coverage contract must answer a covered date"),
            "{label}: {cell:?} must be shut at {probe:?}"
        );
    }
}

#[test]
fn christmas_day_removes_the_whole_cfe_trading_day() {
    let calendar = cfe();
    let christmas = day(2026, 12, 25);

    assert_eq!(
        calendar.holiday_on(christmas).map(Holiday::kind),
        Some(HolidayKind::Closed)
    );
    assert!(
        calendar
            .is_closed_trade_date(christmas, SessionKind::Both)
            .expect("the coverage contract must answer a covered date")
    );
    for probe in [(2, 0, 0), (10, 0, 0), (15, 30, 0)] {
        assert!(
            !calendar
                .is_open(ct((2026, 12, 25), probe))
                .expect("the coverage contract must answer a covered date"),
            "CFE must be shut at {probe:?} on Christmas Day"
        );
    }
    // The Christmas-Eve evening leg belongs to trade date 2026-12-25, so the
    // closure removes it; the row is what deletes the prior evening.
    assert!(
        !calendar
            .is_open(ct((2026, 12, 24), (17, 30, 0)))
            .expect("the coverage contract must answer a covered date")
    );
}

#[test]
fn the_session_after_christmas_eve_is_the_sunday_evening_reopening() {
    let calendar = cfe();
    let next = calendar
        .next_session_after(ct((2026, 12, 24), (12, 20, 0)))
        .expect("the coverage contract must answer a covered date")
        .expect("a reopening must exist inside the bounded search");

    assert_eq!(next.0, ct((2026, 12, 27), (17, 0, 0)));
}

#[test]
fn martin_luther_king_day_closes_the_overnight_leg_at_1030_central() {
    let calendar = cfe();
    let cutoff = ct((2026, 1, 19), (10, 30, 0));

    assert_eq!(
        calendar.holiday_on(day(2026, 1, 19)).map(Holiday::kind),
        Some(HolidayKind::Closed)
    );
    assert!(
        calendar
            .is_open(cutoff - SignedDuration::from_nanos(1))
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        !calendar
            .is_open(cutoff)
            .expect("the coverage contract must answer a covered date")
    );
    // The Sunday-evening open remains 17:00 CT.
    assert!(
        calendar
            .is_open(ct((2026, 1, 18), (18, 0, 0)))
            .expect("the coverage contract must answer a covered date")
    );
    assert_eq!(
        calendar
            .session_bounds(ct((2026, 1, 19), (9, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        Some((ct((2026, 1, 18), (17, 0, 0)), cutoff))
    );
    assert_eq!(
        calendar
            .candle_end(ct((2026, 1, 19), (9, 0, 0)), CalendarResolution::Daily)
            .expect("the coverage contract must answer a covered date"),
        Some(ct((2026, 1, 20), (16, 0, 0)))
    );
    // The 15:00-16:00 extended window opens after the cutoff, so it is gone.
    assert!(
        !calendar
            .is_open(ct((2026, 1, 19), (15, 30, 0)))
            .expect("the coverage contract must answer a covered date")
    );
}

#[test]
fn good_friday_2026_ends_the_abbreviated_leg_at_0830() {
    let calendar = cfe();
    let cutoff = ct((2026, 4, 3), (8, 30, 0));

    assert_eq!(
        calendar.holiday_on(day(2026, 4, 3)).map(Holiday::kind),
        Some(HolidayKind::Closed)
    );
    assert!(
        calendar
            .is_open(cutoff - SignedDuration::from_nanos(1))
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        !calendar
            .is_open(cutoff)
            .expect("the coverage contract must answer a covered date")
    );
    // The holiday has no regular session.
    assert!(
        !calendar
            .is_open(ct((2026, 4, 3), (12, 0, 0)))
            .expect("the coverage contract must answer a covered date")
    );
}

#[test]
fn new_years_day_deletes_the_prior_evening_and_keeps_its_own() {
    let calendar = cfe();

    // The table's own claim is unchanged: 2026-01-01 ships as a `Closed` row.
    assert_eq!(
        calendar.holiday_on(day(2026, 1, 1)).map(Holiday::kind),
        Some(HolidayKind::Closed)
    );
    // The 2025 window now reaches 2025-12-31, so the trade-date question
    // answers rather than refusing: the closure deletes that Wednesday's
    // evening leg, which is trade date 2026-01-01's own first block.
    assert!(
        calendar
            .is_closed_trade_date(day(2026, 1, 1), SessionKind::Both)
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        !calendar
            .is_open(ct((2025, 12, 31), (17, 30, 0)))
            .expect("the coverage contract must answer a covered date"),
        "New Year's Day removes the 2025-12-31 evening leg"
    );
    // Thursday 17:00 CT feeds trade date 2026-01-02 and survives: the evening
    // leg that belongs to the holiday is gone, the next trade date's is not.
    assert!(
        calendar
            .is_open(ct((2026, 1, 1), (17, 30, 0)))
            .expect("the coverage contract must answer a covered date"),
        "the 2026-01-01 evening leg belongs to trade date 2026-01-02"
    );
}

#[test]
fn both_2026_mlk_legs_take_the_next_trade_date() {
    let calendar = cfe();

    assert_eq!(
        calendar
            .trade_date(ct((2026, 1, 19), (9, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2026, 1, 20))
    );
    assert_eq!(
        calendar
            .trade_date(ct((2026, 1, 19), (17, 30, 0)))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2026, 1, 20))
    );
}

#[test]
fn the_christmas_half_days_close_at_1215_central() {
    for cell in [(2025, 12, 24), (2026, 12, 24)] {
        assert_early_close(cell, 12 * 60 + 15, "half day");
    }
}

#[test]
fn both_thanksgiving_legs_belong_to_friday() {
    assert_thanksgiving_trade_date(2018, 23, "CBOE-SU-2018-THANKSGIVING");
    assert_thanksgiving_trade_date(2019, 29, "CBOE-SU-2019-THANKSGIVING");
    assert_thanksgiving_trade_date(2020, 27, "CBOE-SU-2020-THANKSGIVING");
    assert_thanksgiving_trade_date(2021, 26, "CBOE-SU-2021-THANKSGIVING");
    assert_thanksgiving_trade_date(2022, 25, "CBOE-SU-2022-THANKSGIVING");
    assert_thanksgiving_trade_date(2023, 24, "CBOE-SU-2023-THANKSGIVING");
    assert_thanksgiving_trade_date(2024, 29, "CBOE-SU-2024-THANKSGIVING");
    assert_thanksgiving_trade_date(2025, 28, "CBOE-SU-2025-THANKSGIVING");
    assert_thanksgiving_trade_date(2026, 27, "CBOE-SU-2026-THANKSGIVING");
    assert_thanksgiving_trade_date(2027, 26, "CBOE-HOURS-USFUT-2027");
}

#[test]
fn pre_migration_thanksgiving_uses_friday_from_wednesday_afternoon() {
    let calendar = cfe();
    for (year, wednesday_day) in [(2015, 25), (2016, 23), (2017, 22)] {
        let wednesday = (year, 11, wednesday_day);
        let thursday = (year, 11, wednesday_day + 1);
        let friday = (year, 11, wednesday_day + 2);
        let trade_date = date_of(friday);
        assert_eq!(
            calendar.trade_date(ct(wednesday, (14, 0, 0))),
            Ok(Some(date_of(wednesday)))
        );
        assert_eq!(
            calendar.is_closed_trade_date(date_of(thursday), SessionKind::Both),
            Ok(true)
        );
        for (open, close) in [
            (ct(wednesday, (15, 30, 0)), ct(thursday, (10, 30, 0))),
            (ct(thursday, (17, 0, 0)), ct(friday, (8, 30, 0))),
            (ct(friday, (8, 30, 0)), ct(friday, (12, 15, 0))),
        ] {
            assert_eq!(calendar.trade_date(open), Ok(Some(trade_date)));
            assert_eq!(calendar.session_bounds(open), Ok(Some((open, close))));
        }
        for entry in [
            ct(wednesday, (15, 29, 0)),
            ct(thursday, (10, 30, 0)),
            ct(thursday, (16, 15, 0)),
        ] {
            assert_eq!(calendar.is_order_entry_only(entry), Ok(true));
            assert_eq!(calendar.is_open(entry), Ok(false));
        }
        assert_eq!(calendar.is_open(ct(friday, (12, 15, 0))), Ok(false));
    }
}

#[test]
fn memorial_day_eth_belongs_to_tuesday() {
    let calendar = cfe();
    for (year, monday) in [(2022, 30), (2023, 29), (2024, 27), (2025, 26), (2026, 25)] {
        let sunday = (year, 5, monday - 1);
        let holiday = (year, 5, monday);
        let tuesday = (year, 5, monday + 1);
        let trade_date = date_of(tuesday);
        assert!(
            calendar
                .is_closed_trade_date(date_of(holiday), SessionKind::Both)
                .unwrap()
        );
        for (open, close) in [
            (ct(sunday, (17, 0, 0)), ct(holiday, (10, 30, 0))),
            (ct(holiday, (17, 0, 0)), ct(tuesday, (8, 30, 0))),
            (ct(tuesday, (8, 30, 0)), ct(tuesday, (15, 0, 0))),
            (ct(tuesday, (15, 0, 0)), ct(tuesday, (16, 0, 0))),
        ] {
            assert_eq!(calendar.trade_date(open).unwrap(), Some(trade_date));
            assert_eq!(calendar.session_bounds(open).unwrap(), Some((open, close)));
        }
        assert!(
            calendar
                .is_order_entry_only(ct(sunday, (16, 0, 6)))
                .unwrap()
        );
        assert!(
            calendar
                .is_order_entry_only(ct(holiday, (16, 45, 6)))
                .unwrap()
        );
        assert!(!calendar.is_open(ct(holiday, (10, 30, 0))).unwrap());
        assert!(!calendar.is_open(ct(tuesday, (16, 0, 0))).unwrap());
    }
}

#[test]
fn older_memorial_days_keep_their_tuesday_phases_and_holiday_order_entry() {
    let calendar = cfe();
    for (sunday, monday, tuesday, sunday_entry, monday_entry) in [
        (
            (2017, 5, 28),
            (2017, 5, 29),
            (2017, 5, 30),
            (16, 15, 0),
            (10, 30, 0),
        ),
        (
            (2018, 5, 27),
            (2018, 5, 28),
            (2018, 5, 29),
            (16, 0, 3),
            (16, 45, 0),
        ),
        (
            (2019, 5, 26),
            (2019, 5, 27),
            (2019, 5, 28),
            (16, 0, 6),
            (16, 45, 0),
        ),
        (
            (2020, 5, 24),
            (2020, 5, 25),
            (2020, 5, 26),
            (16, 0, 6),
            (16, 45, 0),
        ),
        (
            (2021, 5, 30),
            (2021, 5, 31),
            (2021, 6, 1),
            (16, 0, 6),
            (16, 45, 6),
        ),
    ] {
        let trade_date = date_of(tuesday);
        assert!(
            calendar
                .is_closed_trade_date(date_of(monday), SessionKind::Both)
                .unwrap()
        );
        for (open, close) in [
            (ct(sunday, (17, 0, 0)), ct(monday, (10, 30, 0))),
            (ct(monday, (17, 0, 0)), ct(tuesday, (8, 30, 0))),
            (ct(tuesday, (8, 30, 0)), ct(tuesday, (15, 15, 0))),
        ] {
            assert_eq!(calendar.trade_date(open), Ok(Some(trade_date)));
            assert_eq!(calendar.session_bounds(open), Ok(Some((open, close))));
        }
        for start in [ct(sunday, sunday_entry), ct(monday, monday_entry)] {
            assert_eq!(
                calendar.is_order_entry_only(start - SignedDuration::from_nanos(1)),
                Ok(false)
            );
            assert_eq!(calendar.is_order_entry_only(start), Ok(true));
            assert_eq!(calendar.is_open(start), Ok(false));
        }
        let afternoon = ct(tuesday, (15, 15, 0));
        let extended_open = ct(tuesday, (15, 30, 0));
        if tuesday.0 == 2017 {
            assert_eq!(
                calendar.is_order_entry_only(ct(monday, (14, 0, 0))),
                Ok(true)
            );
            assert_eq!(calendar.is_order_entry_only(afternoon), Ok(false));
            assert_eq!(
                calendar.trade_date(extended_open),
                Ok(Some(day(2017, 5, 31)))
            );
        } else {
            assert_eq!(calendar.is_order_entry_only(afternoon), Ok(true));
            assert_eq!(calendar.trade_date(extended_open), Ok(Some(trade_date)));
            assert_eq!(
                calendar.session_bounds(extended_open),
                Ok(Some((extended_open, ct(tuesday, (16, 0, 0)))))
            );
        }
    }
}

fn assert_thanksgiving_trade_date(year: i16, friday_day: i8, source: &str) {
    let calendar = cfe();
    let wednesday = (year, 11, friday_day - 2);
    let thursday = (year, 11, friday_day - 1);
    let friday = (year, 11, friday_day);
    let friday_date = date_of(friday);
    let first_open = ct(wednesday, (17, 0, 0));
    let first_close = ct(thursday, (10, 30, 0));
    let second_open = ct(thursday, (17, 0, 0));
    let regular_open = ct(friday, (8, 30, 0));
    let final_close = ct(friday, (12, 15, 0));

    assert_eq!(
        calendar.holiday_on(date_of(thursday)).map(Holiday::kind),
        Some(HolidayKind::Closed),
    );
    assert!(
        calendar
            .is_closed_trade_date(date_of(thursday), SessionKind::Both)
            .unwrap()
    );
    assert!(
        !calendar
            .is_closed_trade_date(friday_date, SessionKind::Both)
            .unwrap()
    );
    assert_eq!(
        calendar.holiday_on(friday_date).unwrap().document_id(),
        source,
    );

    for (open, close) in [
        (first_open, first_close),
        (second_open, regular_open),
        (regular_open, final_close),
    ] {
        assert_eq!(calendar.session_bounds(open).unwrap(), Some((open, close)));
        assert_eq!(calendar.trade_date(open).unwrap(), Some(friday_date));
        assert!(
            calendar
                .is_open(close - SignedDuration::from_nanos(1))
                .unwrap()
        );
    }
    assert_eq!(
        calendar.trade_date(ct(thursday, (9, 0, 0))).unwrap(),
        Some(friday_date),
    );
    for close in [first_close, final_close] {
        assert!(!calendar.is_open(close).unwrap());
    }
    for (date, offset) in [(wednesday, 6), (thursday, if year <= 2020 { 0 } else { 6 })] {
        let queue_open = ct(date, (16, 45, offset));
        assert!(
            !calendar
                .is_accepting_orders(queue_open - SignedDuration::from_nanos(1))
                .unwrap()
        );
        assert!(calendar.is_order_entry_only(queue_open).unwrap());
    }
    assert_eq!(
        calendar.next_session_after(first_close).unwrap(),
        Some((second_open, regular_open)),
    );
}

/// The 2025 rows, one case each, from Cboe's own per-holiday notices.
///
/// Every entry states the printed close and the holiday's own date, so a row
/// that moves to the wrong date or loses its clip fails on the date it names
/// rather than on a count.
#[test]
fn every_2025_early_close_matches_the_notice_that_states_it() {
    // Independence Day 2025 fell on a Friday, so the half day is the Thursday
    // trade date that opened 2025-07-02 at 17:00 CT.
    assert_early_close((2025, 7, 3), 12 * 60 + 15, "Independence Day observed");
}

#[test]
fn dated_holiday_notices_assign_both_legs_to_the_next_business_day() {
    let calendar = cfe();
    // Prior evening, holiday, reopening evening, trade date, queue-start minutes, halt hour.
    #[rustfmt::skip]
    let cases = [
        ((2022, 7, 3), (2022, 7, 4), (2022, 7, 4), (2022, 7, 5), 0, 45, 10),
        ((2022, 9, 4), (2022, 9, 5), (2022, 9, 5), (2022, 9, 6), 0, 45, 10),
        ((2023, 1, 15), (2023, 1, 16), (2023, 1, 16), (2023, 1, 17), 0, 45, 10),
        ((2023, 2, 19), (2023, 2, 20), (2023, 2, 20), (2023, 2, 21), 0, 45, 10),
        ((2023, 4, 6), (2023, 4, 7), (2023, 4, 9), (2023, 4, 10), 45, 0, 8),
        ((2023, 6, 18), (2023, 6, 19), (2023, 6, 19), (2023, 6, 20), 0, 45, 10),
        ((2023, 7, 3), (2023, 7, 4), (2023, 7, 4), (2023, 7, 5), 45, 45, 10),
        ((2023, 9, 3), (2023, 9, 4), (2023, 9, 4), (2023, 9, 5), 0, 45, 10),
        ((2024, 1, 14), (2024, 1, 15), (2024, 1, 15), (2024, 1, 16), 0, 45, 10),
        ((2024, 2, 18), (2024, 2, 19), (2024, 2, 19), (2024, 2, 20), 0, 45, 10),
        ((2024, 6, 18), (2024, 6, 19), (2024, 6, 19), (2024, 6, 20), 45, 45, 10),
        ((2024, 7, 3), (2024, 7, 4), (2024, 7, 4), (2024, 7, 5), 45, 45, 10),
        ((2024, 9, 1), (2024, 9, 2), (2024, 9, 2), (2024, 9, 3), 0, 45, 10),
        ((2025, 1, 19), (2025, 1, 20), (2025, 1, 20), (2025, 1, 21), 0, 45, 10),
        ((2025, 2, 16), (2025, 2, 17), (2025, 2, 17), (2025, 2, 18), 0, 45, 10),
        ((2025, 6, 18), (2025, 6, 19), (2025, 6, 19), (2025, 6, 20), 45, 45, 10),
        ((2025, 7, 3), (2025, 7, 4), (2025, 7, 6), (2025, 7, 7), 45, 0, 10),
        ((2025, 8, 31), (2025, 9, 1), (2025, 9, 1), (2025, 9, 2), 0, 45, 10),
        ((2026, 1, 18), (2026, 1, 19), (2026, 1, 19), (2026, 1, 20), 0, 45, 10),
        ((2026, 2, 15), (2026, 2, 16), (2026, 2, 16), (2026, 2, 17), 0, 45, 10),
        ((2026, 4, 2), (2026, 4, 3), (2026, 4, 5), (2026, 4, 6), 45, 0, 8),
        ((2026, 6, 18), (2026, 6, 19), (2026, 6, 21), (2026, 6, 22), 45, 0, 10),
        ((2026, 7, 2), (2026, 7, 3), (2026, 7, 5), (2026, 7, 6), 45, 0, 10),
        ((2026, 9, 6), (2026, 9, 7), (2026, 9, 7), (2026, 9, 8), 0, 45, 10),
    ];
    for (prior, holiday, reopen, following, first_queue_minute, second_queue_minute, end_hour) in
        cases
    {
        assert_eq!(
            calendar.holiday_on(date_of(holiday)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        let tick = SignedDuration::from_nanos(1);
        let first_end = ct(holiday, (end_hour, 30, 0));
        let second_open = ct(reopen, (17, 0, 0));
        let trade_date = date_of(following);
        assert_eq!(calendar.trade_date(first_end - tick), Ok(Some(trade_date)));
        assert_eq!(calendar.is_open(first_end - tick), Ok(true));
        assert_eq!(calendar.is_open(first_end), Ok(false));
        assert_eq!(
            calendar.next_session_open_after(first_end),
            Ok(Some(second_open))
        );
        assert_eq!(calendar.trade_date(second_open), Ok(Some(trade_date)));
        for queue in [
            ct(prior, (16, first_queue_minute, 6)),
            ct(reopen, (16, second_queue_minute, 6)),
        ] {
            assert_eq!(calendar.is_accepting_orders(queue - tick), Ok(false));
            assert_eq!(calendar.is_order_entry_only(queue), Ok(true));
            assert_eq!(calendar.trade_date(queue), Ok(Some(trade_date)));
        }
        assert_eq!(
            calendar.is_open_regular(ct(following, (14, 59, 59))),
            Ok(true)
        );
        assert_eq!(
            calendar.is_open_extended(ct(following, (15, 0, 0))),
            Ok(true)
        );
        assert_eq!(calendar.is_open(ct(following, (16, 0, 0))), Ok(false));
    }
}

#[test]
fn every_2025_closure_is_a_date_its_notice_gives_no_session() {
    for (cell, label) in [
        ((2025, 1, 1), "New Year's Day"),
        ((2025, 4, 18), "Good Friday"),
        ((2025, 12, 25), "Christmas Day"),
    ] {
        assert_closed(cell, label);
    }
}

/// The December and Independence Day eves the notices state at 12:15 CT.
#[test]
fn every_pre_2025_half_day_closes_at_1215_central() {
    for cell in [
        (2015, 12, 24),
        (2018, 12, 24),
        (2019, 7, 3),
        (2019, 12, 24),
        (2020, 12, 24),
        (2023, 7, 3),
        (2024, 7, 3),
        (2024, 12, 24),
    ] {
        assert_early_close(cell, 12 * 60 + 15, "pre-2025 half day");
    }
}

/// Every pre-2025 closure: the Good Fridays the notices close outright, the
/// Monday-Thursday New Year's Days and Christmases whose chart prints no
/// holiday-day session, and the observed Fridays and Mondays that replace a
/// weekend holiday.
#[test]
fn every_pre_2025_closure_is_a_date_its_document_gives_no_session() {
    for (cell, label) in [
        ((2017, 4, 14), "Good Friday 2017 (rules page Friday chart)"),
        ((2017, 12, 25), "Christmas 2017 (Monday-Thursday chart)"),
        ((2018, 1, 1), "New Year's Day 2018"),
        ((2018, 3, 30), "Good Friday 2018"),
        ((2018, 12, 25), "Christmas 2018"),
        ((2019, 1, 1), "New Year's Day 2019"),
        ((2019, 4, 19), "Good Friday 2019"),
        ((2019, 12, 25), "Christmas 2019"),
        ((2020, 1, 1), "New Year's Day 2020"),
        ((2020, 4, 10), "Good Friday 2020"),
        ((2020, 12, 25), "Christmas 2020"),
        ((2021, 1, 1), "New Year's Day 2021"),
        ((2021, 12, 24), "Christmas observed Friday 2021"),
        ((2022, 4, 15), "Good Friday 2022"),
        ((2022, 12, 26), "Christmas observed Monday 2022"),
        ((2023, 1, 2), "New Year's Day observed Monday 2023"),
        ((2023, 12, 25), "Christmas 2023"),
        ((2024, 1, 1), "New Year's Day 2024"),
        ((2024, 3, 29), "Good Friday 2024"),
        ((2024, 12, 25), "Christmas 2024"),
    ] {
        assert_closed(cell, label);
    }
}

#[test]
fn archived_notices_assign_the_holiday_intervals_to_the_next_business_day() {
    let calendar = cfe();
    // Previous evening, holiday, reopening evening, trade date, two queue starts, halt hour.
    #[rustfmt::skip]
    let cases = [
        ((2018, 1, 14), (2018, 1, 15), (2018, 1, 15), (2018, 1, 16), (16, 15, 0), (10, 30, 0), 10),
        ((2018, 2, 18), (2018, 2, 19), (2018, 2, 19), (2018, 2, 20), (16, 15, 0), (10, 30, 0), 10),
        ((2018, 7, 3), (2018, 7, 4), (2018, 7, 4), (2018, 7, 5), (16, 45, 3), (16, 45, 0), 10),
        ((2018, 9, 2), (2018, 9, 3), (2018, 9, 3), (2018, 9, 4), (16, 0, 6), (16, 45, 0), 10),
        ((2019, 1, 20), (2019, 1, 21), (2019, 1, 21), (2019, 1, 22), (16, 0, 6), (16, 45, 0), 10),
        ((2019, 2, 17), (2019, 2, 18), (2019, 2, 18), (2019, 2, 19), (16, 0, 6), (16, 45, 0), 10),
        ((2019, 7, 3), (2019, 7, 4), (2019, 7, 4), (2019, 7, 5), (16, 45, 3), (16, 45, 0), 10),
        ((2019, 9, 1), (2019, 9, 2), (2019, 9, 2), (2019, 9, 3), (16, 0, 6), (16, 45, 0), 10),
        ((2020, 1, 19), (2020, 1, 20), (2020, 1, 20), (2020, 1, 21), (16, 0, 6), (16, 45, 0), 10),
        ((2020, 2, 16), (2020, 2, 17), (2020, 2, 17), (2020, 2, 18), (16, 0, 6), (16, 45, 0), 10),
        ((2020, 7, 2), (2020, 7, 3), (2020, 7, 5), (2020, 7, 6), (16, 45, 3), (16, 0, 0), 10),
        ((2020, 9, 6), (2020, 9, 7), (2020, 9, 7), (2020, 9, 8), (16, 0, 6), (16, 45, 0), 10),
        ((2021, 1, 17), (2021, 1, 18), (2021, 1, 18), (2021, 1, 19), (16, 0, 6), (16, 45, 0), 10),
        ((2021, 2, 14), (2021, 2, 15), (2021, 2, 15), (2021, 2, 16), (16, 0, 6), (16, 45, 0), 10),
        ((2021, 4, 1), (2021, 4, 2), (2021, 4, 4), (2021, 4, 5), (16, 45, 3), (16, 0, 0), 8),
        ((2021, 7, 4), (2021, 7, 5), (2021, 7, 5), (2021, 7, 6), (16, 0, 6), (16, 45, 6), 10),
        ((2021, 9, 5), (2021, 9, 6), (2021, 9, 6), (2021, 9, 7), (16, 0, 6), (16, 45, 6), 10),
        ((2022, 1, 16), (2022, 1, 17), (2022, 1, 17), (2022, 1, 18), (16, 0, 6), (16, 45, 6), 10),
        ((2022, 2, 20), (2022, 2, 21), (2022, 2, 21), (2022, 2, 22), (16, 0, 6), (16, 45, 6), 10),
        ((2022, 6, 19), (2022, 6, 20), (2022, 6, 20), (2022, 6, 21), (16, 0, 6), (16, 45, 6), 10),
    ];
    for (prior, holiday, reopen, following, first_queue, second_queue, halt_hour) in cases {
        let tick = SignedDuration::from_nanos(1);
        let date = date_of(following);
        let halt = ct(holiday, (halt_hour, 30, 0));
        let next_open = ct(reopen, (17, 0, 0));

        assert_eq!(
            calendar.is_closed_trade_date(date_of(holiday), SessionKind::Both),
            Ok(true)
        );
        assert_eq!(
            calendar.trade_date(halt - tick),
            Ok(Some(date)),
            "{holiday:?}"
        );
        assert_eq!(calendar.is_open(halt - tick), Ok(true), "{holiday:?}");
        assert_eq!(calendar.is_open(halt), Ok(false), "{holiday:?}");
        assert_eq!(
            calendar.next_session_open_after(halt),
            Ok(Some(next_open)),
            "{holiday:?}"
        );
        assert_eq!(
            calendar.trade_date(next_open),
            Ok(Some(date)),
            "{holiday:?}"
        );
        for queue in [ct(prior, first_queue), ct(reopen, second_queue)] {
            assert_eq!(
                calendar.is_accepting_orders(queue - tick),
                Ok(queue == halt),
                "{holiday:?}"
            );
            assert_eq!(calendar.is_order_entry_only(queue), Ok(true), "{holiday:?}");
            assert_eq!(calendar.trade_date(queue), Ok(Some(date)), "{holiday:?}");
        }

        assert_eq!(
            calendar.is_open_regular(ct(following, (8, 30, 0))),
            Ok(true)
        );
        if following.0 >= 2022 {
            assert_eq!(
                calendar.is_open_extended(ct(following, (15, 0, 0))),
                Ok(true)
            );
        } else if following >= (2018, 2, 25) {
            assert_eq!(
                calendar.is_order_entry_only(ct(following, (15, 15, 0))),
                Ok(true)
            );
            assert_eq!(
                calendar.is_open_extended(ct(following, (15, 30, 0))),
                Ok(true)
            );
        }
        assert_ne!(
            calendar
                .trade_date(ct(following, (16, 0, 0)))
                .expect("the assigned date is covered"),
            Some(date),
            "the assigned trade date has closed by 16:00 CT on {following:?}"
        );
    }
}

/// The wrap deletions the closures and half days state: an evening leg whose
/// trade date is closed does not exist, and one whose trade date trades does.
#[test]
fn the_prior_evening_leg_exists_exactly_when_its_trade_date_trades() {
    let calendar = cfe();
    // Evenings deleted by the next day's closure: the Christmas and New Year
    // Monday-Thursday reopen on the holiday itself, and the 2021 observed
    // Friday deletes the Thursday-evening leg outright.
    for cell in [
        (2017, 12, 24),
        (2018, 12, 24),
        (2019, 12, 24),
        (2020, 12, 24),
        (2020, 12, 31),
        (2021, 12, 23),
        (2024, 12, 24),
        (2018, 12, 31),
    ] {
        assert!(
            !calendar
                .is_open(ct(cell, (17, 30, 0)))
                .expect("the coverage contract must answer a covered date"),
            "{cell:?}'s evening leg belongs to a closed trade date and must be deleted"
        );
    }
    // Evenings that trade: the next trade date is open, so its own opening leg
    // runs from 17:00 CT on these half days. Only Monday-Thursday rows appear:
    // no CFE grid runs a Friday-evening leg — the week's last trade date ends
    // at its own afternoon extended close and the next opens Sunday 17:00 CT —
    // and 2017-11-24 is further absent because the pre-migration Friday
    // envelope ended at its own Saturday-morning close.
    for cell in [(2022, 11, 24), (2023, 7, 3), (2024, 7, 3)] {
        assert!(
            calendar
                .is_open(ct(cell, (17, 30, 0)))
                .expect("the coverage contract must answer a covered date"),
            "{cell:?}'s evening leg is the next trade date's own and must be open"
        );
    }
}

/// The 2017 rules-page rows follow the chart's own shapes: the Friday chart
/// deletes Good Friday outright, and the Monday-Thursday Christmas chart
/// deletes the trade date and the Sunday-evening leg with it — December 24,
/// 2017 was a Sunday, so the `typically 12:15` Christmas-Eve default had no
/// session to shorten.
#[test]
fn the_2017_rules_page_rows_key_the_2017_calendar() {
    let calendar = cfe();
    // Good Friday 2017-04-14: Extended None / Regular None deletes the day and
    // the Thursday-evening leg with it.
    assert!(
        !calendar
            .is_open(ct((2017, 4, 13), (18, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        "the closure deletes the 2017-04-13 evening leg"
    );
    // Christmas 2017-12-25: the Sunday-evening leg would have been trade date
    // 12-25's own and is deleted with the day.
    assert!(
        !calendar
            .is_open(ct((2017, 12, 24), (17, 30, 0)))
            .expect("the coverage contract must answer a covered date"),
        "the Sunday-evening leg into 2017-12-25 is deleted"
    );
    // The reopen is 17:00 CT on the holiday itself, which is trade date
    // 2017-12-26's opening leg — and the chart's day-after column states that
    // beginning outright, so 2017-12-26's LateOpen row makes the 15:30-17:00
    // stretch shut and 17:00 the first open.
    assert!(
        !calendar
            .is_open(ct((2017, 12, 25), (16, 30, 0)))
            .expect("the coverage contract must answer a covered date"),
        "the 2017-12-25 afternoon stretch the standing grid would have traded is shut"
    );
    assert!(
        calendar
            .is_open(ct((2017, 12, 25), (17, 30, 0)))
            .expect("the coverage contract must answer a covered date"),
        "the 2017-12-25 evening leg belongs to trade date 2017-12-26"
    );
    // The Thanksgiving chart's Friday moves 2017-11-24's close to 12:15 and
    // its first open to 17:00 CT on the holiday; the day still trades its
    // morning (asserted beside its own row).
    assert!(
        calendar
            .is_open(ct((2017, 11, 24), (9, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        "2017-11-24 trades its shortened morning"
    );
}

/// 2017-07-03 was the window's one `Unsourced` date until 2026-10-10 UTC,
/// when the controlling circular CFEIC17-022 (June 16, 2017; recovered from
/// Common Crawl CC-MAIN-2017-34) stated the arrangement in session language:
/// `Trading in all CFE products will close at 12:15 p.m. on Monday, July 3,
/// 2017`. The day now answers as the 12:15 CT early close it is, and the
/// withholding's sideways reach is gone — every neighbouring query answers
/// from sourced days.
#[test]
fn the_2017_july_3_eve_closes_at_1215_central_per_circular_ic17_022() {
    let calendar = cfe();

    assert_eq!(
        calendar.holiday_on(day(2017, 7, 3)).map(Holiday::kind),
        Some(HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600 + 15 * 60
        }),
        "2017-07-03 states CFEIC17-022's own 12:15 p.m. CT close"
    );
    assert_eq!(
        calendar
            .holiday_on(day(2017, 7, 3))
            .map(Holiday::document_id),
        Some("CFE-IC17-022")
    );
    // The eve's session chain is fully sourced, so the day answers: the
    // Monday session opened 17:00 CT on Sunday July 2, trades through the
    // morning and stops at the end-exclusive 12:15 close.
    assert!(
        calendar
            .is_open(ct((2017, 7, 2), (17, 0, 0)))
            .expect("the Sunday-evening leg of trade date 2017-07-03 is sourced"),
        "the July 3 session opens 17:00 CT on July 2"
    );
    assert!(
        calendar
            .is_open(ct((2017, 7, 3), (12, 14, 59)))
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        !calendar
            .is_open(ct((2017, 7, 3), (12, 15, 0)))
            .expect("the coverage contract must answer a covered date"),
        "the 12:15 close is end-exclusive"
    );
    // With the eve sourced, the whole span answers — the withholding that used
    // to refuse 2017-07-04 (whose overnight leg opened on it), 2017-07-05 noon
    // and the July 5 trade date is gone.
    for (date, probe) in [
        ((2017, 7, 3), (11, 0, 0)),
        ((2017, 7, 4), (9, 0, 0)),
        ((2017, 7, 5), (12, 0, 0)),
    ] {
        assert!(calendar.is_open(ct(date, probe)).is_ok(), "{date:?}");
    }
    assert_eq!(
        calendar
            .trade_date(ct((2017, 7, 5), (12, 0, 0)))
            .expect("the trade-date chain is fully sourced"),
        Some(day(2017, 7, 5))
    );
}

/// IC14-074 and IC14-075 fix the order-entry phases that accompany the
/// matching hours in the December 16 Cboe Holdings release.
#[test]
fn the_2014_window_rows_answer_from_the_recovered_release() {
    let calendar = cfe();

    // Christmas Eve 2014-12-24: the release's CFE column closes VX at 12:15
    // p.m. CT. The leg the morning instants sit inside opened 2014-12-23, one
    // day below the year-end window, where the sourced week bridges the holiday gap.
    assert_eq!(
        calendar.holiday_on(day(2014, 12, 24)).map(Holiday::kind),
        Some(HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600 + 15 * 60
        }),
    );
    for (probe, expected) in [((9, 0, 0), true), ((12, 15, 0), false), ((13, 0, 0), false)] {
        assert_eq!(
            calendar.is_open(ct((2014, 12, 24), probe)),
            Ok(expected),
            "2014-12-24 at {probe:?} answers from the sourced wrap and the row's              12:15 early close (end-exclusive)"
        );
    }
    // The sourced week bridges December 23 without making it an audited date.
    assert_eq!(
        calendar.is_open(ct((2014, 12, 23), (9, 0, 0))),
        Ok(true),
        "the 2014-12-23 Tuesday answers the sourced pre-migration grid"
    );
    assert_eq!(
        calendar.is_closed_trade_date(day(2014, 12, 23), SessionKind::Both),
        Ok(false)
    );
    assert!(
        !calendar
            .holiday_coverage()
            .expect("the built-in table")
            .contains(day(2014, 12, 23))
    );
    // Christmas Day 2014-12-25: no session belongs to the day; the
    // Wednesday-evening wrap is deleted with it. The closure's own query
    // derives through the sourced wrap (2014-12-23 answers) and reads the
    // day's own Closed row.
    assert_eq!(
        calendar.holiday_on(day(2014, 12, 25)).map(Holiday::kind),
        Some(HolidayKind::Closed)
    );
    assert_eq!(
        calendar.is_closed_trade_date(day(2014, 12, 25), SessionKind::Both),
        Ok(true),
        "the closure answers from its own row beside the sourced derivation"
    );
    for probe_date in [(2014, 12, 24), (2014, 12, 25)] {
        assert_eq!(
            calendar.is_open(ct(probe_date, (16, 0, 0))),
            Ok(false),
            "{probe_date:?} at 16:00 CT answers closed: the eve's 12:15 early              close has passed and the day itself is deleted"
        );
    }
    assert!(
        calendar
            .is_open(ct((2014, 12, 25), (17, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        "the printed 17:00 CT resume opens the 2014-12-26 leg"
    );
    assert!(matches!(
        calendar.holiday_on(day(2014, 12, 26)).map(Holiday::kind),
        Some(HolidayKind::ReplacementBlocks(_))
    ));
    let pre_open = ct((2014, 12, 25), (16, 15, 0));
    assert_eq!(
        calendar.is_accepting_orders(pre_open - SignedDuration::from_nanos(1)),
        Ok(false)
    );
    assert_eq!(calendar.is_order_entry_only(pre_open), Ok(true));
    assert_eq!(calendar.is_open(pre_open), Ok(false));
    // New Year's Day 2015-01-01: no session belongs to the day; the
    // 2014-12-31 evening wrap is deleted with it.
    assert_eq!(
        calendar.holiday_on(day(2015, 1, 1)).map(Holiday::kind),
        Some(HolidayKind::Closed)
    );
    assert!(
        calendar
            .is_closed_trade_date(day(2015, 1, 1), SessionKind::Both)
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        !calendar
            .is_open(ct((2014, 12, 31), (16, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        "the release closes VX from 15:15 CT on 2014-12-31 until 17:00 CT on the holiday"
    );
    assert!(
        calendar
            .is_open(ct((2015, 1, 1), (17, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        "the printed 17:00 CT resume opens the 2015-01-02 leg"
    );
    assert!(matches!(
        calendar.holiday_on(day(2015, 1, 2)).map(Holiday::kind),
        Some(HolidayKind::ReplacementBlocks(_))
    ));
    let pre_open = ct((2015, 1, 1), (16, 15, 0));
    assert_eq!(
        calendar.is_accepting_orders(pre_open - SignedDuration::from_nanos(1)),
        Ok(false)
    );
    assert_eq!(calendar.is_order_entry_only(pre_open), Ok(true));
    assert_eq!(calendar.is_open(pre_open), Ok(false));
    assert!(
        calendar
            .is_open(ct((2015, 1, 2), (10, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        "2015-01-02 trades its regular session"
    );
}

#[test]
fn rule_418_closures_skip_two_sessions_before_trading_resumes_on_october_31() {
    for calendar in [calendar_for_exchange(Exchange::Cfe), cfe()] {
        for (date, document) in [(29, "CFE-IC12-062"), (30, "CFE-IC12-063")] {
            let civil = (2012, 10, date);
            let closure = calendar
                .holiday_on(date_of(civil))
                .expect("Rule 418 notice");
            assert_eq!(closure.kind(), HolidayKind::Closed);
            assert_eq!(closure.tier(), EvidenceTier::T1);
            assert_eq!(closure.document_id(), document);
            assert_eq!(
                calendar.is_closed_trade_date(date_of(civil), SessionKind::Both),
                Ok(true)
            );
            assert_eq!(calendar.is_open_extended(ct(civil, (7, 0, 0))), Ok(false));
            assert_eq!(calendar.is_open_regular(ct(civil, (8, 30, 0))), Ok(false));
        }
        // IC12-064 resumes Wednesday trading under the standing 2011 VX schedule.
        let wednesday = (2012, 10, 31);
        let open = ct(wednesday, (7, 0, 0));
        assert_eq!(calendar.holiday_on(date_of(wednesday)), None);
        assert_eq!(
            calendar.next_session_open_after(ct((2012, 10, 29), (9, 0, 0))),
            Ok(Some(open))
        );
        assert_eq!(
            calendar.is_open(open - SignedDuration::from_secs(1)),
            Ok(false)
        );
        assert_eq!(calendar.is_open_extended(open), Ok(true));
        assert_eq!(
            calendar.is_open_regular(ct(wednesday, (8, 30, 0))),
            Ok(true)
        );
        assert_eq!(calendar.is_open(ct(wednesday, (15, 14, 59))), Ok(true));
        assert_eq!(calendar.is_open(ct(wednesday, (15, 15, 0))), Ok(false));
    }
}

#[test]
fn earlier_circulars_keep_the_twelve_fifteen_vx_close() {
    for date in [
        (2011, 11, 25),
        (2012, 7, 3),
        (2012, 11, 23),
        (2012, 12, 24),
        (2013, 7, 3),
        (2014, 7, 3),
    ] {
        let calendar = cfe();
        let cutoff = ct(date, (12, 15, 0));
        assert_eq!(
            calendar.holiday_on(date_of(date)).map(Holiday::kind),
            Some(early_close_at(12 * 60 + 15)),
            "{date:?}"
        );
        assert_eq!(
            calendar.is_open(cutoff - SignedDuration::from_nanos(1)),
            Ok(true),
            "{date:?}"
        );
        assert_eq!(calendar.is_open(cutoff), Ok(false), "{date:?}");
        assert_eq!(
            calendar.candle_end(
                cutoff - SignedDuration::from_nanos(1),
                CalendarResolution::Daily
            ),
            Ok(Some(cutoff)),
            "{date:?}"
        );
    }
}

#[test]
fn thanksgiving_2013_assigns_both_halts_to_friday() {
    let calendar = cfe();
    let wednesday = (2013, 11, 27);
    let thursday = (2013, 11, 28);
    let friday = (2013, 11, 29);

    assert_eq!(
        calendar.is_closed_trade_date(date_of(thursday), SessionKind::Both),
        Ok(true)
    );
    for (date, time, accepting_orders, matching) in [
        (wednesday, (15, 29, 0), true, false),
        (wednesday, (15, 30, 0), true, true),
        (wednesday, (16, 15, 0), true, false),
        (thursday, (1, 15, 0), true, false),
        (thursday, (2, 0, 0), true, true),
        (thursday, (10, 30, 0), true, false),
        (friday, (1, 15, 0), true, false),
        (friday, (2, 0, 0), true, true),
        (friday, (12, 15, 0), false, false),
    ] {
        let probe = ct(date, time);
        assert_eq!(
            calendar.is_accepting_orders(probe),
            Ok(accepting_orders),
            "{date:?} {time:?}"
        );
        assert_eq!(calendar.is_open(probe), Ok(matching), "{date:?} {time:?}");
        if matching {
            assert_eq!(calendar.trade_date(probe), Ok(Some(date_of(friday))));
        }
    }
}

#[test]
fn pre_june_2014_holiday_preopens_use_the_published_morning_start() {
    let calendar = cfe();
    for (holiday, next_date) in [
        ((2014, 1, 20), (2014, 1, 21)),
        ((2014, 2, 17), (2014, 2, 18)),
        ((2014, 5, 26), (2014, 5, 27)),
    ] {
        assert_eq!(
            calendar.is_closed_trade_date(date_of(holiday), SessionKind::Both),
            Ok(true)
        );
        let holiday_queue = ct(holiday, (1, 15, 0));
        assert_eq!(
            calendar.is_accepting_orders(holiday_queue - SignedDuration::from_nanos(1)),
            Ok(false)
        );
        assert_eq!(calendar.is_order_entry_only(holiday_queue), Ok(true));
        assert_eq!(
            calendar.trade_date(ct(holiday, (2, 0, 0))),
            Ok(Some(date_of(next_date)))
        );
        assert_eq!(
            calendar.is_order_entry_only(ct(holiday, (10, 30, 0))),
            Ok(true)
        );
        assert_eq!(
            calendar.is_order_entry_only(ct(next_date, (1, 59, 59))),
            Ok(true)
        );
        assert_eq!(calendar.is_open(ct(next_date, (2, 0, 0))), Ok(true));
    }

    for reopen in [(2013, 12, 26), (2014, 1, 2), (2014, 4, 21)] {
        let queue = ct(reopen, (1, 15, 0));
        assert_eq!(
            calendar.is_accepting_orders(queue - SignedDuration::from_nanos(1)),
            Ok(false)
        );
        assert_eq!(calendar.is_order_entry_only(queue), Ok(true));
        assert_eq!(calendar.is_open(queue), Ok(false));
        assert_eq!(calendar.is_open(ct(reopen, (2, 0, 0))), Ok(true));
    }
}

#[test]
fn independence_day_2015_closes_and_then_reopens_normally() {
    let calendar = cfe();

    // Independence Day observed Friday 2015-07-03: the circular states the
    // closure, the Thursday 15:15 close, and a normal Sunday reopen.
    assert_eq!(
        calendar.holiday_on(day(2015, 7, 3)).map(Holiday::kind),
        Some(HolidayKind::Closed)
    );
    assert!(
        calendar
            .is_closed_trade_date(day(2015, 7, 3), SessionKind::Both)
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        !calendar
            .is_open(ct((2015, 7, 2), (16, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        "the Thursday-evening wrap is deleted with the closed Friday"
    );
    assert!(
        calendar
            .is_open(ct((2015, 7, 5), (17, 30, 0)))
            .expect("the coverage contract must answer a covered date"),
        "the Sunday reopen is the normal 17:00 CT"
    );
}

#[test]
fn good_friday_2015_trades_on_the_following_monday_trade_date() {
    let calendar = cfe();
    let thursday = (2015, 4, 2);
    let friday = (2015, 4, 3);
    let sunday = (2015, 4, 5);
    let monday = (2015, 4, 6);
    assert_eq!(
        calendar.is_closed_trade_date(date_of(friday), SessionKind::Both),
        Ok(true)
    );
    for queue in [ct(thursday, (15, 29, 0)), ct(sunday, (16, 15, 0))] {
        assert_eq!(calendar.is_order_entry_only(queue), Ok(true));
        assert_eq!(calendar.trade_date(queue), Ok(Some(date_of(monday))));
    }
    for timestamp in [
        ct(thursday, (15, 30, 0)),
        ct(friday, (8, 14, 59)),
        ct(sunday, (17, 0, 0)),
        ct(monday, (8, 30, 0)),
    ] {
        assert_eq!(calendar.is_open(timestamp), Ok(true));
        assert_eq!(calendar.trade_date(timestamp), Ok(Some(date_of(monday))));
    }
    assert_eq!(
        calendar.is_accepting_orders(ct(friday, (8, 15, 0))),
        Ok(false)
    );
    assert_eq!(
        calendar.next_session_open_after(ct(friday, (8, 15, 0))),
        Ok(Some(ct(sunday, (17, 0, 0))))
    );
}

#[test]
fn pre_migration_circulars_assign_holiday_matching_and_queues_to_the_next_business_day() {
    let calendar = cfe();
    for (prior, holiday, business, first_queue, first_open) in [
        (
            (2015, 1, 18),
            (2015, 1, 19),
            (2015, 1, 20),
            (16, 15, 0),
            (17, 0, 0),
        ),
        (
            (2015, 2, 15),
            (2015, 2, 16),
            (2015, 2, 17),
            (16, 15, 0),
            (17, 0, 0),
        ),
        (
            (2016, 1, 17),
            (2016, 1, 18),
            (2016, 1, 19),
            (16, 15, 0),
            (17, 0, 0),
        ),
        (
            (2016, 2, 14),
            (2016, 2, 15),
            (2016, 2, 16),
            (16, 15, 0),
            (17, 0, 0),
        ),
        (
            (2016, 5, 29),
            (2016, 5, 30),
            (2016, 5, 31),
            (16, 15, 0),
            (17, 0, 0),
        ),
        (
            (2016, 7, 3),
            (2016, 7, 4),
            (2016, 7, 5),
            (16, 15, 0),
            (17, 0, 0),
        ),
        (
            (2016, 9, 4),
            (2016, 9, 5),
            (2016, 9, 6),
            (16, 15, 0),
            (17, 0, 0),
        ),
        (
            (2017, 1, 15),
            (2017, 1, 16),
            (2017, 1, 17),
            (16, 15, 0),
            (17, 0, 0),
        ),
        (
            (2017, 2, 19),
            (2017, 2, 20),
            (2017, 2, 21),
            (16, 15, 0),
            (17, 0, 0),
        ),
        (
            (2015, 5, 24),
            (2015, 5, 25),
            (2015, 5, 26),
            (16, 15, 0),
            (17, 0, 0),
        ),
        (
            (2015, 9, 6),
            (2015, 9, 7),
            (2015, 9, 8),
            (16, 15, 0),
            (17, 0, 0),
        ),
        (
            (2017, 7, 3),
            (2017, 7, 4),
            (2017, 7, 5),
            (15, 29, 0),
            (15, 30, 0),
        ),
        (
            (2017, 9, 3),
            (2017, 9, 4),
            (2017, 9, 5),
            (16, 15, 0),
            (17, 0, 0),
        ),
    ] {
        assert_eq!(
            calendar.is_closed_trade_date(date_of(holiday), SessionKind::Both),
            Ok(true)
        );
        let first_queue = ct(prior, first_queue);
        assert_eq!(
            calendar.is_accepting_orders(first_queue - SignedDuration::from_nanos(1)),
            Ok(false)
        );
        for timestamp in [
            first_queue,
            ct(holiday, (10, 30, 0)),
            ct(holiday, (16, 59, 59)),
        ] {
            assert_eq!(calendar.is_order_entry_only(timestamp), Ok(true));
            assert_eq!(calendar.is_open(timestamp), Ok(false));
            assert_eq!(calendar.trade_date(timestamp), Ok(Some(date_of(business))));
        }
        for timestamp in [
            ct(prior, first_open),
            ct(holiday, (10, 29, 59)),
            ct(holiday, (17, 0, 0)),
            ct(business, (8, 30, 0)),
            ct(business, (15, 14, 59)),
        ] {
            assert_eq!(calendar.is_open(timestamp), Ok(true));
            assert_eq!(calendar.trade_date(timestamp), Ok(Some(date_of(business))));
        }
        assert_eq!(calendar.is_open(ct(business, (15, 15, 0))), Ok(false));
    }
}

/// The autumn-2015 rows and the 2015-12/2016-01 closures, from the IC15-039
/// information circular and the per-holiday releases: the Monday-holiday
/// shape, the combined Thanksgiving half day and the year-end deletions whose
/// Sunday reopenings are the normal 17:00 CT.
#[test]
fn the_2015_autumn_rows_and_the_2016_new_year_delete_their_dates() {
    let calendar = cfe();
    // Thanksgiving 2015: the Thursday row is the pre-migration 10:30 shape;
    // the Friday row is asserted with the other combined half days.
    // Christmas Eve 2015-12-24 closes 12:15 CT; Christmas Day 2015-12-25 and
    // New Year's Day 2016-01-01 delete their trade dates and prior-evening
    // wraps; the Sunday reopenings are the normal 17:00 CT.
    assert_early_close_pre_migration((2015, 12, 24), 12 * 60 + 15, "2015 Christmas Eve");
    assert_pre_migration_morning((2015, 12, 24), "2015 Christmas Eve");
    for (closure, wrap, resume) in [
        ((2015, 12, 25), (2015, 12, 24), (2015, 12, 27)),
        ((2016, 1, 1), (2015, 12, 31), (2016, 1, 3)),
    ] {
        assert_eq!(
            calendar.holiday_on(date_of(closure)).map(Holiday::kind),
            Some(HolidayKind::Closed),
            "{closure:?} is a closure"
        );
        assert!(
            calendar
                .is_closed_trade_date(date_of(closure), SessionKind::Both)
                .expect("the coverage contract must answer a covered date"),
            "{closure:?} has no session in either phase"
        );
        assert!(
            !calendar
                .is_open(ct(wrap, (16, 0, 0)))
                .expect("the coverage contract must answer a covered date"),
            "the {wrap:?} evening stretch is deleted with the closed {closure:?}"
        );
        assert!(
            calendar
                .is_open(ct(resume, (17, 30, 0)))
                .expect("the coverage contract must answer a covered date"),
            "the {resume:?} Sunday reopen is the normal 17:00 CT"
        );
    }
}

#[test]
fn good_friday_2016_has_no_matching_until_the_normal_sunday_open() {
    let calendar = cfe();
    let halt = ct((2016, 3, 24), (15, 15, 0));
    assert_eq!(
        calendar.is_open(halt - SignedDuration::from_nanos(1)),
        Ok(true)
    );
    assert_eq!(calendar.is_open(halt), Ok(false));
    assert_eq!(
        calendar.is_closed_trade_date(day(2016, 3, 25), SessionKind::Both),
        Ok(true)
    );
    assert_eq!(
        calendar.is_accepting_orders(ct((2016, 3, 25), (8, 0, 0))),
        Ok(false)
    );
    assert_eq!(
        calendar.next_session_open_after(halt),
        Ok(Some(ct((2016, 3, 27), (17, 0, 0))))
    );
}

#[test]
fn published_year_end_closures_queue_orders_on_monday_for_tuesday() {
    let calendar = cfe();
    for (sunday, holiday, business) in [
        ((2016, 12, 25), (2016, 12, 26), (2016, 12, 27)),
        ((2017, 1, 1), (2017, 1, 2), (2017, 1, 3)),
    ] {
        assert_eq!(calendar.is_open(ct(sunday, (17, 0, 0))), Ok(false));
        assert_eq!(
            calendar.is_closed_trade_date(date_of(holiday), SessionKind::Both),
            Ok(true)
        );
        let first_queue = ct(holiday, (16, 15, 0));
        assert_eq!(
            calendar.is_accepting_orders(first_queue - SignedDuration::from_nanos(1)),
            Ok(false)
        );
        assert_eq!(calendar.is_order_entry_only(first_queue), Ok(true));
        assert_eq!(
            calendar.trade_date(first_queue),
            Ok(Some(date_of(business)))
        );
        for instant in [ct(holiday, (17, 0, 0)), ct(business, (8, 30, 0))] {
            assert_eq!(calendar.is_open(instant), Ok(true));
            assert_eq!(calendar.trade_date(instant), Ok(Some(date_of(business))));
        }
    }
}

/// Juneteenth enters the observed set in 2022: the 2022 notice's 10:30 row is
/// the first, and the operator's own 2021 notice states CFE traded the 2021
/// dates unadjusted, so they carry no row.
#[test]
fn juneteenth_enters_the_set_in_2022_and_2021_traded_unadjusted() {
    let calendar = cfe();

    assert_eq!(
        calendar.holiday_on(day(2021, 6, 18)).map(Holiday::kind),
        None,
        "C2021061701 states CFE traded Friday 2021-06-18 unadjusted"
    );
    assert_eq!(
        calendar.holiday_on(day(2021, 6, 21)).map(Holiday::kind),
        None,
        "C2021061701 states CFE traded Monday 2021-06-21 unadjusted"
    );
    assert_eq!(
        calendar.is_closed_trade_date(day(2022, 6, 20), SessionKind::Both),
        Ok(true),
    );
    assert_eq!(
        calendar.holiday_on(day(2023, 6, 19)).map(Holiday::kind),
        Some(HolidayKind::Closed),
    );
}

/// The 2025 notice has no Friday matching. The 2026 notice assigns a
/// Thursday-to-Friday extended interval to the following Monday.
#[test]
fn good_friday_2025_has_no_friday_matching_where_2026_does() {
    let calendar = cfe();

    assert_eq!(
        calendar.holiday_on(day(2025, 4, 18)).map(Holiday::kind),
        Some(HolidayKind::Closed),
        "the 2025 notice prints no Friday session"
    );
    assert_eq!(
        calendar.holiday_on(day(2026, 4, 3)).map(Holiday::kind),
        Some(HolidayKind::Closed),
        "the 2026 notice prints a Friday 08:30 close"
    );
    // The closure deletes the Thursday-evening leg that would have been trade
    // date 2025-04-18's own; the Thursday daytime session is untouched.
    assert!(
        calendar
            .is_open(ct((2025, 4, 17), (10, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        "Maundy Thursday still trades"
    );
    assert!(
        !calendar
            .is_open(ct((2025, 4, 17), (18, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        "the evening leg into 2025-04-18 is deleted"
    );
    assert!(
        !calendar
            .is_open(ct((2025, 4, 18), (8, 0, 0)))
            .expect("the coverage contract must answer a covered date")
    );
}

/// The National Day of Mourning: a trading day with no regular session.
///
/// The row ships one `Extended` block opening on the preceding local day, so
/// the day is open in that leg, closed through the ordinary regular window, and
/// closed from the 08:30 CT close onward — including the ordinary 15:00-16:00
/// CT extended window, which the notice does not carry.
#[test]
fn the_mourning_day_is_extended_only_and_ends_at_0830_central() {
    let calendar = cfe();
    let date = day(2025, 1, 9);
    let close = ct((2025, 1, 9), (8, 30, 0));

    let Some(HolidayKind::ReplacementBlocks(blocks)) = calendar.holiday_on(date).map(Holiday::kind)
    else {
        panic!("2025-01-09 must ship a replacement block set");
    };
    assert_eq!(
        blocks
            .iter()
            .map(|block| (
                block.kind(),
                block.open_day_offset(),
                block.open_ssm(),
                block.close_ssm()
            ))
            .collect::<Vec<_>>(),
        vec![(
            ExceptionBlockKind::Extended,
            -1,
            17 * 3_600,
            8 * 3_600 + 30 * 60
        )],
        "the notice states one extended session and no regular block"
    );

    // Open in the leg that opened 17:00 CT on 2025-01-08 ...
    assert!(
        calendar
            .is_open(ct((2025, 1, 8), (18, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        "the extended leg runs through Wednesday evening"
    );
    // ... through the last open instant before the close ...
    assert!(
        calendar
            .is_open(close - SignedDuration::from_nanos(1))
            .expect("the coverage contract must answer a covered date"),
        "08:30 CT minus one nanosecond is still open"
    );
    // ... and closed at the close, which is end-exclusive.
    assert!(
        !calendar
            .is_open(close)
            .expect("the coverage contract must answer a covered date"),
        "08:30 CT is the close and closes are end-exclusive"
    );
    // The ordinary regular window is deleted outright, not merely clipped.
    for probe in [(8, 35, 0), (10, 0, 0), (14, 0, 0)] {
        assert!(
            !calendar
                .is_open(ct((2025, 1, 9), probe))
                .expect("the coverage contract must answer a covered date"),
            "no regular session exists on 2025-01-09 at {probe:?}"
        );
    }
    // The ordinary afternoon extended window is gone too.
    assert!(
        !calendar
            .is_open(ct((2025, 1, 9), (15, 30, 0)))
            .expect("the coverage contract must answer a covered date")
    );
    // It is a trading day, not a closure: the trade date still resolves.
    assert_eq!(
        calendar
            .trade_date(ct((2025, 1, 9), (8, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        Some(date)
    );
    assert!(
        !calendar
            .is_closed_trade_date(date, SessionKind::Both)
            .expect("the coverage contract must answer a covered date"),
        "the mourning day is a trading day with no regular hours"
    );
    // Normal trading resumes with the next trade date, as the notice states.
    assert!(
        calendar
            .is_open(ct((2025, 1, 10), (10, 0, 0)))
            .expect("the coverage contract must answer a covered date"),
        "the notice resumes a normal schedule for trade date 2025-01-10"
    );
    // The block set replaces the complete day, so the mourning day's own
    // session has already ended. 17:30 CT on 2025-01-09 is the ordinary
    // evening leg of the **next** trade date, and the crate says so rather
    // than extending the mourning day past its 08:30 CT close.
    assert_eq!(
        calendar
            .trade_date(ct((2025, 1, 9), (17, 30, 0)))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2025, 1, 10)),
        "the Thursday-evening leg belongs to trade date 2025-01-10"
    );
}

#[test]
fn coverage_runs_over_the_audited_windows() {
    let calendar = cfe();
    let coverage = calendar
        .holiday_coverage()
        .expect("CFE ships a built-in table");

    assert_eq!(coverage.first(), day(2011, 11, 23));
    assert_eq!(coverage.last(), day(2027, 12, 31));
    assert_eq!(
        coverage.windows(),
        vec![
            (day(2011, 11, 23), day(2011, 11, 25)),
            (day(2012, 7, 3), day(2012, 7, 4)),
            (day(2012, 10, 29), day(2012, 10, 31)),
            (day(2012, 11, 21), day(2012, 11, 23)),
            (day(2012, 12, 24), day(2012, 12, 25)),
            (day(2012, 12, 31), day(2013, 1, 1)),
            (day(2013, 7, 3), day(2013, 7, 4)),
            (day(2013, 11, 27), day(2013, 11, 29)),
            (day(2013, 12, 23), day(2013, 12, 26)),
            (day(2013, 12, 30), day(2014, 1, 2)),
            (day(2014, 1, 20), day(2014, 1, 21)),
            (day(2014, 2, 17), day(2014, 2, 18)),
            (day(2014, 4, 17), day(2014, 4, 21)),
            (day(2014, 5, 26), day(2014, 5, 27)),
            (day(2014, 7, 3), day(2014, 7, 4)),
            (day(2014, 8, 31), day(2014, 9, 2)),
            (day(2014, 11, 26), day(2014, 11, 28)),
            (day(2014, 12, 24), day(2015, 1, 2)),
            (day(2015, 1, 18), day(2015, 1, 20)),
            (day(2015, 2, 15), day(2016, 1, 20)),
            (day(2016, 2, 14), day(2016, 2, 16)),
            (day(2016, 3, 24), day(2016, 3, 28)),
            (day(2016, 5, 29), day(2016, 5, 31)),
            (day(2016, 7, 3), day(2016, 7, 5)),
            (day(2016, 9, 4), day(2016, 9, 6)),
            (day(2016, 11, 24), day(2016, 11, 25)),
            (day(2016, 12, 23), day(2016, 12, 27)),
            (day(2016, 12, 30), day(2027, 12, 31)),
        ],
        "the audited windows stop at the edges of the surviving schedules"
    );
    assert_eq!(
        calendar.holiday_on(
            coverage
                .first()
                .checked_sub(elapsed_days(1))
                .expect("a representable date")
        ),
        None
    );
    assert_eq!(
        calendar.holiday_on(
            coverage
                .last()
                .checked_add(elapsed_days(1))
                .expect("a representable date")
        ),
        None
    );
    // 2025-12-31 used to be below the window and is now inside it: the plain
    // normal week answers there rather than refusing.
    let last_2025 = ct((2025, 12, 31), (10, 0, 0));
    assert!(
        calendar
            .is_open(last_2025)
            .expect("2025-12-31 is inside the audited window"),
        "the 2025 window reaches its own last weekday"
    );
    assert_eq!(
        calendar
            .trade_date(last_2025)
            .expect("2025-12-31 is inside the audited window"),
        Some(day(2025, 12, 31))
    );
    // The 2017 annual calendar and early-year supplements cover ordinary
    // dates between the holidays.
    assert_eq!(calendar.holiday_on(day(2017, 4, 10)), None);
    assert!(coverage.contains(day(2017, 4, 10)));
    // 2014-12-24's 07:00 probe sits inside the leg that opened 2014-12-23,
    // one day below the year-end window. The sourced week bridges that date.
    assert_eq!(
        calendar.is_open(ct((2014, 12, 24), (7, 0, 0))),
        Ok(true),
        "the sourced wrap answers the early window's morning"
    );
    assert!(
        calendar
            .is_open(ct((2017, 4, 10), (7, 0, 0)))
            .expect("the bridged span answers the normal week it sources"),
        "an ordinary 2017 morning answers inside the reconstructed window"
    );
    assert!(
        calendar
            .is_open(ct((2017, 4, 10), (12, 0, 0)))
            .expect("the regular session opens on the window's own first day"),
        "the ordinary date answers inside its own regular session"
    );
    assert_eq!(
        calendar
            .trade_date(ct((2017, 4, 10), (12, 0, 0)))
            .expect("the ordinary date answers inside its own regular session"),
        Some(day(2017, 4, 10))
    );
    assert!(
        calendar
            .is_open(ct((2017, 4, 11), (12, 0, 0)))
            .expect("2017-04-11 is inside the audited window"),
        "the next ordinary date answers"
    );
    // Each interior span sits between two audited windows. The isolated
    // Thanksgiving window leaves the adjacent dates unaudited,
    // so the bridged residual (2026-10-06 convention, #296) answers their
    // session questions from the sourced normal week while the holiday layer
    // stays honestly absent: no row, no audited normal, and the metadata
    // reports `HolidayWindowsBridged` rather than a verdict it cannot claim.
    for gap in [
        (2015, 1, 21),
        (2016, 6, 15),
        (2016, 11, 23),
        (2016, 11, 28),
        (2016, 12, 29),
    ] {
        assert_eq!(
            calendar.holiday_on(date_of(gap)),
            None,
            "{} sits in an unaudited span and ships no row",
            date_of(gap)
        );
        assert!(
            calendar
                .is_open(ct(gap, (10, 0, 0)))
                .expect("the bridged span answers its sourced normal week"),
            "{} answers its session questions beside the disclosed residual",
            date_of(gap)
        );
        assert_eq!(
            calendar.coverage().coverage_on(date_of(gap)),
            exchange_hours::DateCoverage::OutsideCoveredRange,
            "{} withholds the complete-calendar claim",
            date_of(gap)
        );
    }
    // 2028-01-03 sits past the audited window, but Cboe has published no 2028
    // schedule, so the table must not reach past its window. The identity
    // refuses the date outright: it returns no answer where its holiday layer
    // has none. The normal week is still observable on the detached snapshot,
    // which claims no coverage at all.
    let outside = ct((2028, 1, 3), (10, 0, 0));
    assert!(
        matches!(
            calendar.is_open(outside).map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::OutsideCoveredRange {
                date,
                ..
            }) if date == day(2028, 1, 3)
        ),
        "2028-01-03 is outside the audited 2027 window and must be refused"
    );
    assert!(
        calendar
            .without_holidays()
            .is_open(outside)
            .expect("a detached snapshot claims no coverage"),
        "the detached snapshot answers the pure normal week outside the built-in window"
    );
}

#[test]
fn detaching_the_table_restores_the_normal_week() {
    let calendar = cfe();
    let inside_the_removed_afternoon = ct((2026, 1, 19), (14, 0, 0));

    assert!(
        !calendar
            .is_open(inside_the_removed_afternoon)
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        calendar
            .without_holidays()
            .is_open(inside_the_removed_afternoon)
            .expect("the coverage contract must answer a covered date")
    );
    assert_eq!(
        calendar.without_holidays().holiday_on(day(2026, 1, 19)),
        None
    );
    assert_eq!(calendar.without_holidays().holiday_coverage(), None);
}

fn refusal_shape(error: &CalendarQueryError) -> (jiff::civil::Date, &'static str) {
    // `CalendarQueryError` is `#[non_exhaustive]`.
    let kind = match error.kind() {
        CalendarQueryErrorKind::BeforeSupportFloor { .. } => "before-floor",
        CalendarQueryErrorKind::OutsideCoveredRange { .. } => "outside",
        CalendarQueryErrorKind::UnresolvedGap { .. } => "unresolved",
        CalendarQueryErrorKind::SearchExhausted { .. } => "exhausted",
        _ => "other",
    };
    (error.date(), kind)
}

#[test]
fn the_venue_and_the_key_answer_from_the_same_table() {
    let venue = calendar_for_exchange(Exchange::Cfe);
    let key = cfe();

    assert_eq!(venue.holiday_coverage(), key.holiday_coverage());
    for date in [
        day(2014, 12, 24),
        day(2014, 12, 25),
        day(2014, 12, 26),
        day(2015, 1, 1),
        day(2015, 2, 16),
        day(2015, 4, 3),
        day(2015, 7, 3),
        day(2015, 11, 27),
        day(2015, 12, 25),
        day(2016, 1, 18),
        day(2017, 7, 5),
        day(2025, 1, 1),
        day(2025, 1, 9),
        day(2025, 4, 18),
        day(2025, 7, 3),
        day(2025, 11, 28),
        day(2025, 12, 24),
        day(2026, 1, 1),
        day(2026, 4, 3),
        day(2026, 9, 7),
        day(2026, 11, 27),
        day(2026, 12, 25),
    ] {
        assert_eq!(venue.holiday_on(date), key.holiday_on(date), "{date}");
    }
    // Every date in the window answers, through both identities, or refuses
    // with the same error: the venue is not a partial intersection here.
    let mut date = key
        .holiday_coverage()
        .expect("CFE ships a built-in table")
        .first();
    let last = key
        .holiday_coverage()
        .expect("CFE ships a built-in table")
        .last();
    // The two identities label their refusals with their own source, so the
    // comparison is on the refusal's date and variant, not its rendering.
    while date <= last {
        assert_eq!(
            venue
                .is_closed_trade_date(date, SessionKind::Both)
                .map_err(|error| refusal_shape(&error)),
            key.is_closed_trade_date(date, SessionKind::Both)
                .map_err(|error| refusal_shape(&error)),
            "{date}"
        );
        date = date
            .checked_add(elapsed_days(1))
            .expect("the window stays inside the representable calendar");
    }
}

/// Count the holiday kinds and distinct close times across all audited windows.
#[test]
fn the_window_ships_only_sourced_holiday_kinds() {
    let calendar = cfe();
    let coverage = calendar
        .holiday_coverage()
        .expect("CFE ships a built-in table");
    let mut closed = 0_usize;
    let mut early_ten_thirty = 0_usize;
    let mut early_twelve_fifteen = 0_usize;
    let mut early_eight_thirty = 0_usize;
    let mut early_eight_fifteen = 0_usize;
    let mut late_open = 0_usize;
    let mut late_open_and_early_close = 0_usize;
    let mut replacements = 0_usize;
    let mut unsourced = 0_usize;
    let mut date = coverage.first();
    while date <= coverage.last() {
        match calendar.holiday_on(date).map(Holiday::kind) {
            None => {}
            Some(HolidayKind::Closed) => closed += 1,
            Some(HolidayKind::EarlyClose { close_ssm }) if close_ssm == 10 * 3_600 + 30 * 60 => {
                early_ten_thirty += 1;
            }
            Some(HolidayKind::EarlyClose { close_ssm }) if close_ssm == 12 * 3_600 + 15 * 60 => {
                early_twelve_fifteen += 1;
            }
            Some(HolidayKind::EarlyClose { close_ssm }) if close_ssm == 8 * 3_600 + 30 * 60 => {
                early_eight_thirty += 1;
            }
            Some(HolidayKind::EarlyClose { close_ssm }) if close_ssm == 8 * 3_600 + 15 * 60 => {
                early_eight_fifteen += 1;
            }
            Some(HolidayKind::LateOpen { open_ssm }) if open_ssm == 17 * 3_600 => {
                late_open += 1;
            }
            Some(HolidayKind::LateOpenAndEarlyClose {
                open_ssm,
                close_ssm,
            }) if open_ssm == 17 * 3_600 && close_ssm == 12 * 3_600 + 15 * 60 => {
                late_open_and_early_close += 1;
            }
            Some(HolidayKind::ReplacementBlocks(_)) => replacements += 1,
            Some(HolidayKind::Unsourced) => unsourced += 1,
            Some(other) => {
                panic!("{date} ships a kind CFE's schedules do not state: {other:?}")
            }
        }
        date = date
            .checked_add(elapsed_days(1))
            .expect("the coverage window stays inside the representable calendar");
    }
    assert_eq!(
        (
            closed,
            early_ten_thirty,
            early_twelve_fifteen,
            early_eight_thirty,
            early_eight_fifteen,
            late_open,
            late_open_and_early_close,
            replacements,
            unsourced
        ),
        (141, 0, 19, 0, 0, 2, 0, 103, 0),
        "closures, 10:30/12:15/08:30/08:15 CT early closes, 17:00 late opens, combined \
         half-day rows, 103 replacements and zero withheld dates (2017-07-03 is \
         CFEIC17-022's own 12:15 row since 2026-10-10 UTC), across the audited windows"
    );
}

#[test]
fn the_2027_schedule_answers_with_its_own_shapes() {
    let calendar = cfe();
    for date in [(2027, 1, 1), (2027, 3, 26), (2027, 12, 24)] {
        assert_eq!(
            calendar.holiday_on(date_of(date)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
    }
    for (holiday, following) in [
        ((2027, 1, 18), (2027, 1, 19)),
        ((2027, 2, 15), (2027, 2, 16)),
        ((2027, 5, 31), (2027, 6, 1)),
        ((2027, 6, 18), (2027, 6, 21)),
        ((2027, 7, 5), (2027, 7, 6)),
        ((2027, 9, 6), (2027, 9, 7)),
    ] {
        let trade_date = date_of(following);
        assert_eq!(
            calendar.holiday_on(date_of(holiday)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        let holiday_end = ct(holiday, (10, 30, 0));
        let tick = SignedDuration::from_nanos(1);
        assert_eq!(
            calendar.trade_date(holiday_end - tick),
            Ok(Some(trade_date))
        );
        assert_eq!(calendar.is_open(holiday_end - tick), Ok(true));
        assert_eq!(calendar.is_open(holiday_end), Ok(false));
        let reopen = if holiday == (2027, 6, 18) {
            (2027, 6, 20)
        } else {
            holiday
        };
        assert_eq!(
            calendar.next_session_open_after(holiday_end),
            Ok(Some(ct(reopen, (17, 0, 0))))
        );
        assert_eq!(
            calendar.trade_date(ct(reopen, (17, 0, 0))),
            Ok(Some(trade_date))
        );
        assert_eq!(calendar.is_open(ct(following, (16, 0, 0)) - tick), Ok(true));
        assert_eq!(calendar.is_open(ct(following, (16, 0, 0))), Ok(false));
    }
    assert!(
        !calendar
            .is_open(ct((2027, 3, 26), (9, 0, 0)))
            .expect("covered"),
        "cfe 2027-03-26 Good Friday has no regular session"
    );
}
