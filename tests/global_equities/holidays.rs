// SPDX-License-Identifier: MIT-0

//! Built-in holiday rows for the served cash-equity venues whose tables
//! shipped with the 2025-2027 wave: `b3` (2025-2026 extended back to 2011,
//! the 2010 span unaudited), `tadawul` (2021-2029-04-26, the earlier span
//! unaudited) and `borsa_istanbul` (2012-03-02..2027-01-03), the APAC venues `nzx` (2010-2024 backfilled beside the
//! operator's rolling horizon through 2028-01-04; the 2016 mid-year span closed
//! on 2026-10-03 UTC by the operator's own dairy-derivatives holiday
//! memorandum of 20 November 2015), `asx` (2010-2024 backfilled
//! from each year's own operator
//! sheet, beside 2025-2027) and `sgx_securities` (2014-2020-01-01 backfilled
//! beside 2025-2026, the 2010-2013 and 2020-2024 capture gaps refusing), and
//! the European/American venues `lse` (2010-2029, the rolling table's
//! archived states across the operator's four site generations — the `.htm`
//! page, the operator group's `lseg.com` page, the 2020 SPA page and the
//! content API — with five 2025 dates withheld until the public mirror
//! recovered them), `euronext_paris` (2010-2026 across the operator's
//! four calendar generations — the per-year press releases and notices, the
//! 2014-2015 cash-markets pages, the per-year page and the per-market table;
//! the 2027 half-day eves await their phase schedule) and `tsx`
//! (2010-2014 from the operator's own per-holiday news releases beside
//! 2017-2026 across the calendar page's archived states, with the three
//! release-era capture gaps closed as data and the 2011-2012 gap closed
//! 2026-10-03 UTC by the 2011-12-12 year-end schedule's own mirror).
//!
//! Every case below goes through the public identity-backed calendar, the
//! same surface the consumer routes through. Each venue's section fences its
//! own kinds: closures per year, the half-day and late-open instants at
//! second granularity so a row that moves fails, an ordinary weekday inside
//! the window, the end-exclusive close, the coverage endpoints, the pre-floor
//! refusal, and a per-kind census so a row cannot change kind silently.
//!
//! The Islamic-calendar rows (Tadawul) and the Carnival rows (B3) are fenced
//! against the dates the operators printed, not against a computed calendar:
//! each entry names its own printed day, so a row keyed to a computed rather
//! than printed date fails here.
//!
//! The APAC modules below walk every shipped row of their windows and tally
//! the kinds per year against the operators' sheets — which is the mutation
//! fence: flipping any one shipped row (its date, its kind or its instant)
//! fails that walk.

use super::prelude::*;
use crate::support::zones::{
    AUCKLAND, ISTANBUL, LONDON, PARIS, RIYADH, SAO_PAULO, SINGAPORE, SYDNEY, TORONTO,
};
use crate::support::{date_opt, local_opt};
use jiff::SignedDuration;
use jiff::civil::Date;
use jiff::tz::TimeZone;

use exchange_hours::{
    CalendarQueryErrorKind, CalendarResolution, CoverageGapReason, DateCoverage, Exchange,
    ExchangeCalendar, Holiday, HolidayKind, SessionKind, calendar_for_exchange,
};

fn day(year: i16, month: i8, date: i8) -> Date {
    date_opt(year, month, date).expect("fixture must be a valid date")
}

fn sao_paulo(date: (i16, i8, i8), time: (u32, u32, u32)) -> jiff::Timestamp {
    local(&SAO_PAULO, date, time)
}

fn riyadh(date: (i16, i8, i8), time: (u32, u32, u32)) -> jiff::Timestamp {
    local_opt(&RIYADH, date, time).expect("fixture must be an unambiguous Riyadh instant")
}

fn istanbul(date: (i16, i8, i8), time: (u32, u32, u32)) -> jiff::Timestamp {
    local(&ISTANBUL, date, time)
}

fn calendar_for(exchange: Exchange) -> ExchangeCalendar {
    calendar_for_exchange(exchange)
}

/// The instant constructor one section uses, threaded through the helpers so
/// every probe stays in the venue's own zone.
type At = dyn Fn((i16, i8, i8), (u32, u32, u32)) -> jiff::Timestamp;

/// Asserts a closure row on `date`: the kind, no session in either phase, and
/// the whole venue-local day shut.
///
/// The window's first closure is special exactly as the CFE suite states it:
/// the derivation reads behind the query's bounds, and for 2025-01-01 that
/// reads 2024-12-31, outside every audited window, so every identity-backed
/// probe on the day refuses rather than answers.
fn assert_closed(calendar: ExchangeCalendar, date: (i16, i8, i8), label: &str, at: &At) {
    assert_eq!(
        calendar
            .holiday_on(day(date.0, date.1, date.2))
            .map(Holiday::kind),
        Some(HolidayKind::Closed),
        "{label}: {date:?} carries a closure row"
    );
    let covered = day(date.0, date.1, date.2);
    assert_eq!(
        calendar.is_closed_trade_date(covered, SessionKind::Both),
        Ok(true),
        "{label}: {date:?} has no session in either phase"
    );
    let coverage = calendar
        .holiday_coverage()
        .expect("these venues ship built-in tables");
    if coverage.first() == covered {
        // An instant query can depend on an opening day before the window
        // even when the trade-date classification answers from its own row.
        assert!(
            calendar
                .is_open(at(date, (11, 0, 0)))
                .is_err_and(|error| matches!(
                    error.kind(),
                    CalendarQueryErrorKind::OutsideCoveredRange { .. }
                )),
            "{label}: probes on {date:?} refuse while the derivation reaches behind the window"
        );
    } else {
        assert!(
            !calendar
                .is_open(at(date, (11, 0, 0)))
                .expect("a covered date answers"),
            "{label}: {date:?} is shut midday"
        );
    }
}

/// Asserts an ordinary weekday: no row, the regular session open midday, and
/// the end-exclusive close both ways.
fn assert_ordinary_weekday(
    calendar: ExchangeCalendar,
    date: (i16, i8, i8),
    open: (u32, u32),
    close: (u32, u32),
    instant_of: &At,
) {
    assert_eq!(
        calendar.holiday_on(day(date.0, date.1, date.2)),
        None,
        "{date:?} is audited normal and carries no row"
    );
    let open_at = instant_of(date, (open.0, open.1, 0));
    let close_at = instant_of(date, (close.0, close.1, 0));
    assert!(
        calendar.is_open(open_at).expect("a covered date answers"),
        "{date:?} is open at its regular open"
    );
    assert!(
        calendar
            .is_open(close_at - SignedDuration::from_nanos(1))
            .expect("a covered date answers"),
        "{date:?} is open one nanosecond before its close"
    );
    assert!(
        !calendar.is_open(close_at).expect("a covered date answers"),
        "{date:?} closes are end-exclusive"
    );
}

/// One nanosecond before a venue-local wall-clock instant, for end-exclusive
/// bounds.
fn before(tz: &TimeZone, date: (i16, i8, i8), time: (u32, u32, u32)) -> jiff::Timestamp {
    local_opt(tz, date, time).expect("fixture must be an unambiguous local instant")
        - SignedDuration::from_nanos(1)
}

/// One walked row: its venue-local date as a triple, its kind label, and the
/// scalar instant the kind states when it states one.
type WalkedRow = ((i16, i8, i8), String, Option<u32>);

/// Asserts `date` is a printed closure: the row kind, no session in either
/// phase, and a shut envelope at intraday probes.
fn assert_closure(calendar: ExchangeCalendar, date: (i16, i8, i8), label: &str) {
    let d = day(date.0, date.1, date.2);
    assert_eq!(
        calendar.holiday_on(d).map(Holiday::kind),
        Some(HolidayKind::Closed),
        "{label}: {date:?} carries a printed closure"
    );
    assert!(
        calendar
            .is_closed_trade_date(d, SessionKind::Both)
            .expect("the coverage contract must answer a covered date"),
        "{label}: {date:?} has no session in either phase"
    );
}

/// Counts every row in the table's window by kind, per year, and returns the
/// per-year tallies so each venue's walk can compare them against the sheets.
fn rows_per_year(calendar: ExchangeCalendar) -> Vec<WalkedRow> {
    let coverage = calendar
        .holiday_coverage()
        .expect("these venues ship built-in tables");
    let mut rows = Vec::new();
    let mut date = coverage.first();
    while date <= coverage.last() {
        if let Some(holiday) = calendar.holiday_on(date) {
            // `HolidayKind` is `#[non_exhaustive]`: a kind these operators do
            // not print fails the walk loudly instead of tallying silently.
            let instant = match holiday.kind() {
                HolidayKind::Closed
                | HolidayKind::Unsourced
                | HolidayKind::ReplacementBlocks(_) => None,
                HolidayKind::EarlyClose { close_ssm } => Some(close_ssm),
                other @ (HolidayKind::LateOpen { .. }
                | HolidayKind::LateOpenAndEarlyClose { .. }) => {
                    panic!("{date} ships a kind these operators do not print: {other:?}")
                }
                other => panic!("{date} ships an unknown kind: {other:?}"),
            };
            let kind = match holiday.kind() {
                HolidayKind::Closed => "closed".to_owned(),
                HolidayKind::ReplacementBlocks(_) => "replacement".to_owned(),
                HolidayKind::EarlyClose { .. } => "early close".to_owned(),
                HolidayKind::Unsourced => "unsourced".to_owned(),
                other => panic!("{date} ships an unknown kind: {other:?}"),
            };
            rows.push(((date.year(), date.month(), date.day()), kind, instant));
        }
        date = date
            .tomorrow()
            .expect("the windows stay inside the representable calendar");
    }
    rows
}

fn tally(rows: &[WalkedRow], year: i16) -> (usize, usize, usize) {
    let mut closed = 0;
    let mut early = 0;
    let mut replacement = 0;
    for (date, kind, _) in rows {
        if date.0 != year {
            continue;
        }
        match kind.as_str() {
            "closed" => closed += 1,
            "early close" => early += 1,
            "replacement" => replacement += 1,
            other => panic!("{year} ships an unexpected kind: {other}"),
        }
    }
    (closed, early, replacement)
}

/// The four-way tally for venues whose sheets also carry dates the crate
/// withholds: an operator era can leave a date inside its window printed by
/// nothing (`Unsourced`), and a walk that panicked on that kind could not
/// fence a table that ships it.
fn census(rows: &[WalkedRow], year: i16) -> (usize, usize, usize, usize) {
    let mut closed = 0;
    let mut early = 0;
    let mut replacement = 0;
    let mut unsourced = 0;
    for (date, kind, _) in rows {
        if date.0 != year {
            continue;
        }
        match kind.as_str() {
            "closed" => closed += 1,
            "early close" => early += 1,
            "replacement" => replacement += 1,
            "unsourced" => unsourced += 1,
            other => panic!("{year} ships an unexpected kind: {other}"),
        }
    }
    (closed, early, replacement, unsourced)
}

// ---------------------------------------------------------------------------
// b3 — B3 (Brasil, Bolsa, Balcão), 2011-2024 backfill plus 2025-2026,
// America/Sao_Paulo.
// ---------------------------------------------------------------------------

/// One operator year's weekday closure list and the label its probes carry.
type B3YearClosures<'a> = (&'a [(i16, i8, i8)], &'a str);

/// The weekday closure rows per calendar year, exactly as the operator's own
/// artifacts print them: the yearly announcements (2011, 2012, 2015), the
/// `Calendário do Mercado` pages (2013, 2014), the PUMA `Feriados` captures
/// (2016-2024) and the 2025 circular and 2026 article. A date that changes or
/// disappears breaks the per-year walk.
const B3_CLOSURES_PER_YEAR: &[B3YearClosures<'_>] = &[
    (
        &[
            (2011, 1, 25),
            (2011, 3, 7),
            (2011, 3, 8),
            (2011, 4, 21),
            (2011, 4, 22),
            (2011, 6, 23),
            (2011, 9, 7),
            (2011, 10, 12),
            (2011, 11, 2),
            (2011, 11, 15),
            (2011, 12, 30),
        ],
        "B3 2011",
    ),
    (
        &[
            (2012, 1, 25),
            (2012, 2, 20),
            (2012, 2, 21),
            (2012, 4, 6),
            (2012, 5, 1),
            (2012, 6, 7),
            (2012, 7, 9),
            (2012, 9, 7),
            (2012, 10, 12),
            (2012, 11, 2),
            (2012, 11, 15),
            (2012, 11, 20),
            (2012, 12, 24),
            (2012, 12, 25),
            (2012, 12, 31),
        ],
        "B3 2012",
    ),
    (
        &[
            (2013, 1, 1),
            (2013, 1, 25),
            (2013, 2, 11),
            (2013, 2, 12),
            (2013, 3, 29),
            (2013, 5, 1),
            (2013, 5, 30),
            (2013, 7, 9),
            (2013, 11, 15),
            (2013, 11, 20),
            (2013, 12, 24),
            (2013, 12, 25),
            (2013, 12, 31),
        ],
        "B3 2013",
    ),
    (
        &[
            (2014, 1, 1),
            (2014, 3, 3),
            (2014, 3, 4),
            (2014, 4, 18),
            (2014, 4, 21),
            (2014, 5, 1),
            (2014, 6, 19),
            (2014, 7, 9),
            (2014, 11, 20),
            (2014, 12, 24),
            (2014, 12, 25),
            (2014, 12, 31),
        ],
        "B3 2014",
    ),
    (
        &[
            (2015, 1, 1),
            (2015, 2, 16),
            (2015, 2, 17),
            (2015, 4, 3),
            (2015, 4, 21),
            (2015, 5, 1),
            (2015, 6, 4),
            (2015, 7, 9),
            (2015, 9, 7),
            (2015, 10, 12),
            (2015, 11, 2),
            (2015, 11, 20),
            (2015, 12, 24),
            (2015, 12, 25),
            (2015, 12, 31),
        ],
        "B3 2015",
    ),
    (
        &[
            (2016, 1, 1),
            (2016, 1, 25),
            (2016, 2, 8),
            (2016, 2, 9),
            (2016, 3, 25),
            (2016, 4, 21),
            (2016, 5, 26),
            (2016, 9, 7),
            (2016, 10, 12),
            (2016, 11, 2),
            (2016, 11, 15),
            (2016, 12, 30),
        ],
        "B3 2016",
    ),
    (
        &[
            (2017, 1, 25),
            (2017, 2, 27),
            (2017, 2, 28),
            (2017, 4, 14),
            (2017, 4, 21),
            (2017, 5, 1),
            (2017, 6, 15),
            (2017, 9, 7),
            (2017, 10, 12),
            (2017, 11, 2),
            (2017, 11, 15),
            (2017, 11, 20),
            (2017, 12, 25),
            (2017, 12, 29),
        ],
        "B3 2017",
    ),
    (
        &[
            (2018, 1, 1),
            (2018, 1, 25),
            (2018, 2, 12),
            (2018, 2, 13),
            (2018, 3, 30),
            (2018, 5, 1),
            (2018, 5, 31),
            (2018, 7, 9),
            (2018, 9, 7),
            (2018, 10, 12),
            (2018, 11, 2),
            (2018, 11, 15),
            (2018, 11, 20),
            (2018, 12, 24),
            (2018, 12, 25),
            (2018, 12, 31),
        ],
        "B3 2018",
    ),
    (
        &[
            (2019, 1, 1),
            (2019, 1, 25),
            (2019, 3, 4),
            (2019, 3, 5),
            (2019, 4, 19),
            (2019, 5, 1),
            (2019, 6, 20),
            (2019, 7, 9),
            (2019, 11, 15),
            (2019, 11, 20),
            (2019, 12, 24),
            (2019, 12, 25),
            (2019, 12, 31),
        ],
        "B3 2019",
    ),
    (
        &[
            (2020, 1, 1),
            (2020, 2, 24),
            (2020, 2, 25),
            (2020, 4, 10),
            (2020, 4, 21),
            (2020, 5, 1),
            (2020, 6, 11),
            (2020, 7, 9),
            (2020, 9, 7),
            (2020, 10, 12),
            (2020, 11, 2),
            (2020, 11, 20),
            (2020, 12, 24),
            (2020, 12, 25),
            (2020, 12, 31),
        ],
        "B3 2020",
    ),
    (
        &[
            (2021, 1, 1),
            (2021, 1, 25),
            (2021, 2, 15),
            (2021, 2, 16),
            (2021, 4, 2),
            (2021, 4, 21),
            (2021, 6, 3),
            (2021, 7, 9),
            (2021, 9, 7),
            (2021, 10, 12),
            (2021, 11, 2),
            (2021, 11, 15),
            (2021, 12, 24),
            (2021, 12, 31),
        ],
        "B3 2021",
    ),
    (
        &[
            (2022, 2, 28),
            (2022, 3, 1),
            (2022, 4, 15),
            (2022, 4, 21),
            (2022, 6, 16),
            (2022, 9, 7),
            (2022, 10, 12),
            (2022, 11, 2),
            (2022, 11, 15),
            (2022, 12, 30),
        ],
        "B3 2022",
    ),
    (
        &[
            (2023, 2, 20),
            (2023, 2, 21),
            (2023, 4, 7),
            (2023, 4, 21),
            (2023, 5, 1),
            (2023, 6, 8),
            (2023, 9, 7),
            (2023, 10, 12),
            (2023, 11, 2),
            (2023, 11, 15),
            (2023, 12, 25),
            (2023, 12, 29),
        ],
        "B3 2023",
    ),
    (
        &[
            (2024, 1, 1),
            (2024, 2, 12),
            (2024, 2, 13),
            (2024, 3, 29),
            (2024, 5, 1),
            (2024, 5, 30),
            (2024, 11, 15),
            (2024, 11, 20),
            (2024, 12, 24),
            (2024, 12, 25),
            (2024, 12, 31),
        ],
        "B3 2024",
    ),
    (
        &[
            (2025, 1, 1),
            (2025, 3, 3),
            (2025, 3, 4),
            (2025, 4, 18),
            (2025, 4, 21),
            (2025, 5, 1),
            (2025, 6, 19),
            (2025, 11, 20),
            (2025, 12, 24),
            (2025, 12, 25),
            (2025, 12, 31),
        ],
        "B3 2025",
    ),
    (
        &[
            (2026, 1, 1),
            (2026, 2, 16),
            (2026, 2, 17),
            (2026, 4, 3),
            (2026, 4, 21),
            (2026, 5, 1),
            (2026, 6, 4),
            (2026, 9, 7),
            (2026, 10, 12),
            (2026, 11, 2),
            (2026, 11, 20),
            (2026, 12, 24),
            (2026, 12, 25),
            (2026, 12, 31),
        ],
        "B3 2026",
    ),
    (
        &[
            (2027, 1, 1),
            (2027, 2, 8),
            (2027, 2, 9),
            (2027, 3, 26),
            (2027, 4, 21),
            (2027, 5, 27),
            (2027, 9, 7),
            (2027, 10, 12),
            (2027, 11, 2),
            (2027, 11, 15),
            (2027, 12, 24),
            (2027, 12, 31),
        ],
        "B3 2027",
    ),
];

#[test]
fn b3_closures_per_year_match_the_operators_printed_calendars() {
    let calendar = calendar_for(Exchange::B3);
    // Every weekday closure of the operator's yearly lists, per year: the
    // announcement articles (2011, 2012, 2015), the `Calendário do Mercado`
    // pages (2013, 2014) and the PUMA `Feriados` captures (2016-2024), then
    // the 2025 circular and the 2026 article. Weekend legs are fenced
    // separately below.
    for (dates, label) in B3_CLOSURES_PER_YEAR {
        for date in *dates {
            assert_closed(calendar, *date, label, &|d, time| sao_paulo(d, time));
        }
    }
    // The Christmas Eve closure deletes the day itself; the 2025-12-24 row is
    // what removes trading, and Christmas Day stays shut beside it.
    assert!(
        !calendar
            .is_open(sao_paulo((2025, 12, 24), (11, 0, 0)))
            .expect("a covered date answers"),
        "Christmas Eve 2025 has no equities session at all"
    );
}

/// Weekend legs and the operator's own "trades anyway" dates print no session
/// change and ship no row: a weekend leg changes no Monday-Friday trade date,
/// and the 2022-2024 São Paulo-holiday rows state `Haverá negociação nos
/// mercados de renda variável`.
#[test]
fn b3_cash_after_market_follows_the_stock_option_exercise_dates() {
    let calendar = calendar_for(Exchange::B3);
    for date in [
        (2024, 11, 8),
        (2024, 11, 14),
        (2024, 12, 27),
        (2025, 1, 3),
        (2025, 2, 21),
        (2025, 3, 7),
        (2025, 11, 7),
        (2025, 11, 21),
        (2025, 12, 19),
        (2025, 12, 26),
        (2026, 1, 2),
        (2026, 1, 9),
        (2026, 1, 16),
        (2026, 1, 30),
        (2026, 2, 6),
        (2026, 2, 20),
        (2026, 3, 6),
        (2026, 11, 6),
        (2026, 11, 13),
        (2026, 11, 19),
        (2026, 11, 27),
        (2026, 12, 4),
        (2026, 12, 11),
        (2026, 12, 18),
        (2026, 12, 23),
        (2026, 12, 30),
        (2027, 1, 8),
        (2027, 1, 15),
        (2027, 1, 22),
        (2027, 1, 29),
        (2027, 2, 5),
        (2027, 2, 12),
        (2027, 2, 19),
        (2027, 2, 26),
        (2027, 3, 5),
        (2027, 3, 12),
    ] {
        let open = sao_paulo(date, (19, 25, 0));
        let close = sao_paulo(date, (19, 40, 0));
        assert_eq!(
            calendar.is_accepting_orders(sao_paulo(date, (9, 45, 0))),
            Ok(true)
        );
        assert_eq!(calendar.is_open(sao_paulo(date, (9, 45, 0))), Ok(false));
        assert_eq!(
            calendar.is_open_regular(sao_paulo(date, (10, 0, 0))),
            Ok(true)
        );
        let closing_call = sao_paulo(date, (17, 55, 0));
        assert_eq!(calendar.is_order_entry_only(closing_call), Ok(true));
        assert_eq!(calendar.is_open(closing_call), Ok(false));
        assert_eq!(
            calendar.is_accepting_orders(sao_paulo(date, (18, 0, 0))),
            Ok(false)
        );
        assert_eq!(
            calendar.is_accepting_orders(sao_paulo(date, (18, 25, 0))),
            Ok(false)
        );
        assert_eq!(calendar.is_open(sao_paulo(date, (19, 24, 59))), Ok(false));
        assert_eq!(calendar.session_bounds(open), Ok(Some((open, close))));
        assert_eq!(calendar.is_open_extended(open), Ok(true));
        assert_eq!(calendar.is_open(close), Ok(false));
        assert_eq!(
            calendar.is_accepting_orders(sao_paulo(date, (19, 45, 0))),
            Ok(false)
        );
    }
    for date in [
        (2025, 3, 14),
        (2025, 4, 17),
        (2025, 6, 20),
        (2025, 10, 31),
        (2026, 3, 13),
        (2026, 4, 2),
        (2026, 4, 30),
        (2026, 10, 30),
    ] {
        let open = sao_paulo(date, (18, 25, 0));
        let close = sao_paulo(date, (18, 40, 0));
        assert_eq!(
            calendar.is_open_regular(sao_paulo(date, (16, 54, 59))),
            Ok(true)
        );
        let closing_call = sao_paulo(date, (16, 55, 0));
        assert_eq!(calendar.is_order_entry_only(closing_call), Ok(true));
        assert_eq!(calendar.is_open(closing_call), Ok(false));
        assert_eq!(
            calendar.is_accepting_orders(sao_paulo(date, (17, 0, 0))),
            Ok(false)
        );
        assert_eq!(calendar.is_open(sao_paulo(date, (18, 24, 59))), Ok(false));
        assert_eq!(calendar.session_bounds(open), Ok(Some((open, close))));
        assert_eq!(calendar.is_open(close), Ok(false));
    }

    assert_eq!(
        calendar.is_open(sao_paulo((2027, 1, 7), (19, 25, 0))),
        Ok(false)
    );
    assert_eq!(
        calendar.is_open(sao_paulo((2026, 12, 16), (19, 25, 0))),
        Ok(false)
    );
    assert_eq!(
        calendar.is_open(sao_paulo((2026, 12, 24), (19, 25, 0))),
        Ok(false)
    );
    assert_eq!(
        calendar.is_open(sao_paulo((2026, 12, 25), (19, 25, 0))),
        Ok(false)
    );
}

#[test]
fn b3_weekend_legs_and_sao_paulo_holidays_are_audited_normal() {
    let calendar = calendar_for(Exchange::B3);
    // Weekend legs: some printed by the operator (2019-04-21, 2019-09-07,
    // 2022-01-01), some unprinted; all carry no row either way.
    for date in [
        (2011, 1, 1),
        (2014, 1, 25),
        (2019, 4, 21),
        (2019, 9, 7),
        (2019, 11, 2),
        (2020, 1, 25),
        (2021, 11, 20),
        (2022, 1, 1),
        (2022, 11, 20),
        (2023, 12, 24),
        (2024, 4, 21),
    ] {
        assert_eq!(
            calendar.holiday_on(day(date.0, date.1, date.2)),
            None,
            "{date:?} is a weekend leg and carries no row"
        );
        assert!(
            calendar
                .is_closed_trade_date(day(date.0, date.1, date.2), SessionKind::Both)
                .expect("the coverage contract must answer a covered date"),
            "{date:?} is shut by the normal week"
        );
    }
    // The São Paulo holidays the operator's own calendars state trade: no
    // row, and an ordinary midday open (both grids open at 10:00).
    for date in [
        (2022, 1, 25),
        (2023, 1, 25),
        (2023, 11, 20),
        (2024, 1, 25),
        (2024, 7, 9),
    ] {
        assert_eq!(
            calendar.holiday_on(day(date.0, date.1, date.2)),
            None,
            "{date:?} prints `Haverá negociação nos mercados de renda variável`"
        );
        assert!(
            calendar
                .is_open(sao_paulo(date, (11, 0, 0)))
                .expect("a covered date answers"),
            "{date:?} trades on the operator's own statement"
        );
    }
}

/// Ash Wednesday is a **late open**: the operator states special hours with
/// equities trading beginning at 13:00 and no changed close. The probes are
/// at second granularity so a row that takes any other instant fails.
#[test]
fn b3_ash_wednesday_opens_late_at_1300_sao_paulo() {
    let calendar = calendar_for(Exchange::B3);

    for date in [
        (2011, 3, 9),
        (2012, 2, 22),
        (2013, 2, 13),
        (2014, 3, 5),
        (2015, 2, 18),
        (2016, 2, 10),
        (2017, 3, 1),
        (2018, 2, 14),
        (2019, 3, 6),
        (2020, 2, 26),
        (2021, 2, 17),
        (2022, 3, 2),
        (2023, 2, 22),
        (2024, 2, 14),
        (2025, 3, 5),
        (2026, 2, 18),
    ] {
        assert_eq!(
            calendar
                .holiday_on(day(date.0, date.1, date.2))
                .map(Holiday::kind),
            Some(HolidayKind::LateOpen {
                open_ssm: 13 * 3_600
            }),
            "{date:?} carries the printed late open"
        );
        // The printed 12:45-13:00 pre-opening accepts no orders that match,
        // and continuous trading begins exactly at 13:00.
        assert!(
            !calendar
                .is_open(sao_paulo(date, (12, 59, 59)))
                .expect("a covered date answers"),
            "{date:?} is closed at 12:59:59"
        );
        assert!(
            calendar
                .is_open(sao_paulo(date, (13, 0, 0)))
                .expect("a covered date answers"),
            "{date:?} opens at 13:00"
        );
    }

    // On the 2025-2026 long-grid days the close is the unchanged 17:55 with
    // the closing call to 18:00, end-exclusive.
    for date in [(2025, 3, 5), (2026, 2, 18)] {
        assert!(
            calendar
                .is_open(sao_paulo(date, (17, 54, 59)))
                .expect("a covered date answers"),
            "{date:?} still trades through the long-grid afternoon"
        );
        assert!(
            calendar
                .is_order_entry_only(sao_paulo(date, (17, 55, 0)))
                .expect("a covered date answers"),
            "{date:?} keeps the closing call at 17:55"
        );
        assert!(
            !calendar
                .is_open(sao_paulo(date, (18, 0, 0)))
                .expect("a covered date answers"),
            "{date:?} closes at the normal 18:00"
        );
        assert_eq!(
            calendar
                .session_bounds(sao_paulo(date, (14, 0, 0)))
                .expect("a covered date answers"),
            Some((sao_paulo(date, (13, 0, 0)), sao_paulo(date, (17, 55, 0)))),
            "{date:?} regular session is the printed 13:00-17:55"
        );
    }
    // The late open deletes the ordinary morning: a mutated row that clipped
    // nothing would leave the 10:00 open standing.
    assert!(
        !calendar
            .is_open(sao_paulo((2025, 3, 5), (10, 0, 0)))
            .expect("a covered date answers"),
        "the ordinary 10:00 open is gone on Ash Wednesday"
    );
    // Trading dates either side are ordinary long-grid days.
    assert!(
        calendar
            .is_open(sao_paulo((2025, 3, 6), (10, 0, 0)))
            .expect("a covered date answers"),
        "the day after Ash Wednesday opens normally"
    );
}

#[test]
fn b3_2027_ash_wednesday_retains_opening_and_closing_calls() {
    let calendar = calendar_for(Exchange::B3);
    let at = |hour, minute, second| sao_paulo((2027, 2, 10), (hour, minute, second));
    assert_eq!(calendar.is_accepting_orders(at(12, 44, 59)), Ok(false));
    assert_eq!(calendar.is_order_entry_only(at(12, 45, 0)), Ok(true));
    assert_eq!(calendar.is_open_regular(at(13, 0, 0)), Ok(true));
    assert_eq!(calendar.is_open_regular(at(17, 54, 59)), Ok(true));
    assert_eq!(calendar.is_open_regular(at(17, 55, 0)), Ok(false));
    assert_eq!(calendar.is_order_entry_only(at(17, 55, 0)), Ok(true));
    assert_eq!(calendar.is_open(at(17, 55, 0)), Ok(false));
    assert_eq!(calendar.is_order_entry_only(at(17, 59, 59)), Ok(true));
    assert_eq!(calendar.is_accepting_orders(at(18, 0, 0)), Ok(false));
    assert_eq!(calendar.is_open(at(18, 0, 0)), Ok(false));
    for date in [(2027, 1, 25), (2027, 7, 9)] {
        assert!(calendar.holiday_on(day(date.0, date.1, date.2)).is_none());
        assert_eq!(calendar.is_open(sao_paulo(date, (11, 0, 0))), Ok(true));
    }
}

#[test]
fn b3_window_ordinary_weekdays_and_coverage_endpoints() {
    let calendar = calendar_for(Exchange::B3);
    // An ordinary weekday inside the window: June is US daylight time, so the
    // short grid is in force - regular 10:00-16:55 and a final 18:00 close
    // after the closing call and after-market envelope, end-exclusive.
    assert_ordinary_weekday(calendar, (2025, 6, 17), (10, 0), (18, 0), &sao_paulo);
    // The short grid's regular session ends at 16:55 and hands straight into
    // the closing call, which collects orders.
    let (_, regular_close) = calendar
        .session_bounds(sao_paulo((2025, 6, 17), (16, 0, 0)))
        .expect("a covered date answers")
        .expect("a midday probe sits inside the regular session");
    assert_eq!(
        regular_close,
        sao_paulo((2025, 6, 17), (16, 55, 0)),
        "the short grid's regular close"
    );
    assert!(
        calendar
            .is_order_entry_only(sao_paulo((2025, 6, 17), (16, 56, 0)))
            .expect("a covered date answers"),
        "the closing call after the regular close collects orders"
    );
    // The opening and closing calls apply to the recurring grid in 2016.
    assert_ordinary_weekday(calendar, (2016, 6, 15), (10, 0), (16, 55), &sao_paulo);
    assert_eq!(
        calendar.is_order_entry_only(sao_paulo((2016, 6, 15), (16, 56, 0))),
        Ok(true)
    );
    let coverage = calendar
        .holiday_coverage()
        .expect("B3 ships a built-in table");
    assert_eq!(coverage.first(), day(2011, 1, 1));
    assert_eq!(coverage.last(), day(2027, 12, 31));
    assert_eq!(
        calendar.holiday_on(coverage.first().yesterday().expect("representable")),
        None,
        "no answer below the window: 2010 is the unaudited span"
    );
    // 2010 sits between the support floor and the audited window: the session
    // questions answer from the sourced normal week (the 2026-10-07
    // bridged-residual ruling, #296) while the holiday-table classification
    // refuses — nothing witnesses the 2010 holiday layer.
    let unaudited = sao_paulo((2010, 6, 2), (11, 0, 0));
    assert_eq!(
        calendar.is_open(unaudited),
        Ok(true),
        "the 2010 Wednesday answers the sourced normal week beside the one-flank          bridged residual"
    );
    assert!(
        matches!(
            calendar.is_closed_trade_date(day(2010, 6, 2), SessionKind::Both).map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::UnresolvedGap { date, .. }) if date == day(2010, 6, 2)
        ),
        "the 2010 classification refuses: no audited window brackets the date"
    );
    // January 5, 2028 is beyond the audited holiday window.
    let outside = sao_paulo((2028, 1, 5), (11, 0, 0));
    assert!(matches!(
        calendar.is_open(outside).map_err(|error| error.kind()),
        Err(CalendarQueryErrorKind::OutsideCoveredRange { date, .. }) if date == day(2028, 1, 5)
    ));
    // Pre-floor refusal.
    let ancient = sao_paulo((2009, 12, 31), (11, 0, 0));
    assert!(matches!(
        calendar.is_open(ancient).map_err(|error| error.kind()),
        Err(CalendarQueryErrorKind::BeforeSupportFloor { .. })
    ));
}

#[test]
fn b3_window_counts_closures_late_opens_and_replacements() {
    let calendar = calendar_for(Exchange::B3);
    let coverage = calendar
        .holiday_coverage()
        .expect("B3 ships a built-in table");
    let mut closed = 0_usize;
    let mut late_opens = 0_usize;
    let mut replacements = 0_usize;
    let mut unsourced = 0_usize;
    let mut date = coverage.first();
    while date <= coverage.last() {
        match calendar.holiday_on(date).map(Holiday::kind) {
            None => {}
            Some(HolidayKind::Closed) => closed += 1,
            Some(HolidayKind::LateOpen { open_ssm }) if open_ssm == 13 * 3_600 => late_opens += 1,
            Some(HolidayKind::ReplacementBlocks(_)) => replacements += 1,
            Some(HolidayKind::Unsourced) => unsourced += 1,
            Some(other) => {
                panic!("{date} ships a kind B3's calendars do not state: {other:?}")
            }
        }
        date = date.tomorrow().expect("the window stays representable");
    }
    assert_eq!(
        (closed, late_opens, replacements, unsourced),
        (220, 16, 124, 0),
        "closure, late-open, replacement and unsourced counts, B3 2011–2027"
    );
    // Every late open is the year's Ash Wednesday: one per calendar year of
    // the audited windows, so a duplicated or shifted row breaks this.
    let mut late_dates = Vec::new();
    let mut date = coverage.first();
    while date <= coverage.last() {
        if matches!(
            calendar.holiday_on(date).map(Holiday::kind),
            Some(HolidayKind::LateOpen { .. })
        ) {
            late_dates.push((date.year(), date.month(), date.day()));
        }
        date = date.tomorrow().expect("the window stays representable");
    }
    assert_eq!(
        late_dates,
        vec![
            (2011, 3, 9),
            (2012, 2, 22),
            (2013, 2, 13),
            (2014, 3, 5),
            (2015, 2, 18),
            (2016, 2, 10),
            (2017, 3, 1),
            (2018, 2, 14),
            (2019, 3, 6),
            (2020, 2, 26),
            (2021, 2, 17),
            (2022, 3, 2),
            (2023, 2, 22),
            (2024, 2, 14),
            (2025, 3, 5),
            (2026, 2, 18),
        ],
        "the late opens are exactly each year's printed Ash Wednesday"
    );
}

// ---------------------------------------------------------------------------
// tadawul — Saudi Exchange Main Market, 2021-2027, Asia/Riyadh (Sun-Thu).
// ---------------------------------------------------------------------------

#[test]
fn tadawul_closures_per_year_match_the_operators_printed_entries() {
    let calendar = calendar_for(Exchange::Tadawul);
    // 2021: the Eid Al Fiter first/last-day entry (13 and 16 May), the Eid Al
    // Adha legs between the printed 15/07 discontinue and 25/07 resume, and
    // National Day.
    for date in [
        (2021, 5, 13),
        (2021, 5, 16),
        (2021, 7, 18),
        (2021, 7, 19),
        (2021, 7, 20),
        (2021, 7, 21),
        (2021, 7, 22),
        (2021, 9, 23),
    ] {
        assert_closed(calendar, date, "Tadawul 2021 closure", &|d, time| {
            riyadh(d, time)
        });
    }
    // 2022: Founding Day, the Eid Al Fiter first/last-day entry's weekday
    // range, Eid Al Adha between 06/07 and 13/07, National Day.
    for date in [
        (2022, 2, 22),
        (2022, 4, 28),
        (2022, 5, 1),
        (2022, 5, 2),
        (2022, 5, 3),
        (2022, 5, 4),
        (2022, 5, 5),
        (2022, 7, 7),
        (2022, 7, 10),
        (2022, 7, 11),
        (2022, 7, 12),
        (2022, 9, 22),
    ] {
        assert_closed(calendar, date, "Tadawul 2022 closure", &|d, time| {
            riyadh(d, time)
        });
    }
    // 2023: Founding Day, Eid ranges, and the Sunday the National Day
    // arrangement removes between the printed 21/09 discontinue and 25/09
    // resume.
    for date in [
        (2023, 2, 22),
        (2023, 4, 18),
        (2023, 4, 19),
        (2023, 4, 20),
        (2023, 4, 23),
        (2023, 4, 24),
        (2023, 6, 25),
        (2023, 6, 26),
        (2023, 6, 27),
        (2023, 6, 28),
        (2023, 6, 29),
        (2023, 9, 24),
    ] {
        assert_closed(calendar, date, "Tadawul 2023 closure", &|d, time| {
            riyadh(d, time)
        });
    }
    // 2024: Founding Day, Eid ranges, National Day.
    for date in [
        (2024, 2, 22),
        (2024, 4, 7),
        (2024, 4, 8),
        (2024, 4, 9),
        (2024, 4, 10),
        (2024, 4, 11),
        (2024, 6, 16),
        (2024, 6, 17),
        (2024, 6, 18),
        (2024, 6, 19),
        (2024, 6, 20),
        (2024, 9, 23),
    ] {
        assert_closed(calendar, date, "Tadawul 2024 closure", &|d, time| {
            riyadh(d, time)
        });
    }
    // 2025: Founding Day observed Sunday 23 February (the operator's printed
    // day, not the civil 22nd), both Eid ranges' Sunday-Thursday legs, and
    // National Day.
    for date in [
        (2025, 2, 23),
        (2025, 3, 30),
        (2025, 3, 31),
        (2025, 4, 1),
        (2025, 4, 2),
        (2025, 6, 5),
        (2025, 6, 8),
        (2025, 6, 9),
        (2025, 6, 10),
        (2025, 9, 23),
    ] {
        assert_closed(calendar, date, "Tadawul 2025 closure", &|d, time| {
            riyadh(d, time)
        });
    }
    // 2026.
    for date in [
        (2026, 2, 22),
        (2026, 3, 17),
        (2026, 3, 18),
        (2026, 3, 19),
        (2026, 3, 22),
        (2026, 3, 23),
        (2026, 5, 24),
        (2026, 5, 25),
        (2026, 5, 26),
        (2026, 5, 27),
        (2026, 5, 28),
        (2026, 9, 23),
    ] {
        assert_closed(calendar, date, "Tadawul 2026 closure", &|d, time| {
            riyadh(d, time)
        });
    }
    // 2027: the operator published the full year, Eid ranges included.
    for date in [
        (2027, 2, 22),
        (2027, 3, 7),
        (2027, 3, 8),
        (2027, 3, 9),
        (2027, 3, 10),
        (2027, 3, 11),
        (2027, 5, 16),
        (2027, 5, 17),
        (2027, 5, 18),
        (2027, 5, 19),
        (2027, 5, 20),
        (2027, 9, 23),
    ] {
        assert_closed(calendar, date, "Tadawul 2027 closure", &|d, time| {
            riyadh(d, time)
        });
    }
    // The printed weekend legs — Friday 2025-03-28 and Saturday 2025-03-29 —
    // change no trade date and carry no row; the normal week already closes
    // them. The same reading holds in the backfilled years: the 2023 Eid Al
    // Adha range prints 23-24 June and the 2024 Eid Al Adha range prints
    // 21-22 June, both weekends.
    for date in [
        (2023, 6, 23),
        (2023, 6, 24),
        (2024, 6, 21),
        (2024, 6, 22),
        (2025, 3, 28),
        (2025, 3, 29),
    ] {
        assert_eq!(
            calendar.holiday_on(day(date.0, date.1, date.2)),
            None,
            "a Friday or Saturday leg needs no row in a Sun-Thu week: {date:?}"
        );
    }
}

#[test]
fn tadawul_2028_2029_eid_windows_match_the_printed_entries() {
    let calendar = calendar_for(Exchange::Tadawul);
    // 2028-2029: the Eid windows the same capture prints. The 2028 Eid Al
    // Fiter range spans the leap day; the 2028 Eid Al Adha range's
    // Friday-Saturday legs (5-6 May) and the 2029 Eid Al Fiter range's
    // Friday-Saturday legs (16-17 February) are weekends and key no row.
    for date in [
        (2028, 2, 27),
        (2028, 2, 28),
        (2028, 2, 29),
        (2028, 3, 1),
        (2028, 3, 2),
        (2028, 5, 3),
        (2028, 5, 4),
        (2028, 5, 7),
        (2028, 5, 8),
        (2028, 5, 9),
        (2029, 2, 12),
        (2029, 2, 13),
        (2029, 2, 14),
        (2029, 2, 15),
        (2029, 2, 18),
        (2029, 4, 22),
        (2029, 4, 23),
        (2029, 4, 24),
        (2029, 4, 25),
        (2029, 4, 26),
    ] {
        assert_closed(calendar, date, "Tadawul 2028-2029 closure", &|d, time| {
            riyadh(d, time)
        });
    }
    for date in [
        (2028, 2, 25),
        (2028, 2, 26),
        (2028, 5, 5),
        (2028, 5, 6),
        (2029, 2, 16),
        (2029, 2, 17),
    ] {
        assert_eq!(
            calendar.holiday_on(day(date.0, date.1, date.2)),
            None,
            "a Friday or Saturday leg needs no row in a Sun-Thu week: {date:?}"
        );
    }
}

#[test]
fn tadawul_trading_resumes_on_the_printed_days() {
    let calendar = calendar_for(Exchange::Tadawul);
    // The entries state resume days: 25/07/2021, 13/07/2022, 25/04/2023,
    // 02/07/2023, 25/09/2023, 14/04/2024, 23/06/2024, 03/04/2025, 11/06/2025,
    // 24/03/2026, 31/05/2026, 14/03/2027, 23/05/2027, 05/03/2028, 10/05/2028,
    // 19/02/2029, 29/04/2029 — each open with the ordinary 10:00 regular open.
    // The 2029 Eid Al Adha resume day is the audited window's last witnessed
    // date: the entry states trading resumes 29/04/2029, so coverage ends
    // there rather than on the holiday's last closed day.
    for date in [
        (2021, 7, 25),
        (2022, 7, 13),
        (2023, 4, 25),
        (2023, 7, 2),
        (2023, 9, 25),
        (2024, 4, 14),
        (2024, 6, 23),
        (2025, 4, 3),
        (2025, 6, 11),
        (2026, 3, 24),
        (2026, 5, 31),
        (2027, 3, 14),
        (2027, 5, 23),
        (2028, 3, 5),
        (2028, 5, 10),
        (2029, 2, 19),
        (2029, 4, 29),
    ] {
        assert!(
            calendar
                .is_open(riyadh(date, (10, 0, 0)))
                .expect("a covered date answers"),
            "{date:?} is the printed resume day and opens normally"
        );
        assert!(
            calendar
                .is_open(riyadh(date, (14, 59, 59)))
                .expect("a covered date answers"),
            "{date:?} trades through the regular close"
        );
        let close = if date < (2025, 3, 23) {
            (15, 20, 0)
        } else {
            (16, 0, 0)
        };
        assert_eq!(calendar.is_open(riyadh(date, close)), Ok(false));
    }
}

#[test]
fn tadawul_negotiated_deals_extend_the_ordinary_trading_day() {
    let calendar = calendar_for(Exchange::Tadawul);
    let previous = (2025, 3, 20);
    let effective = (2025, 3, 23);
    assert!(calendar.holiday_on(day(2025, 3, 23)).is_none());
    assert_eq!(calendar.is_open(riyadh(previous, (15, 19, 59))), Ok(true));
    assert_eq!(calendar.is_open(riyadh(previous, (15, 20, 0))), Ok(false));
    assert_eq!(calendar.is_open(riyadh(effective, (15, 20, 0))), Ok(true));
    assert_eq!(calendar.is_open(riyadh(effective, (15, 59, 59))), Ok(true));
    assert_eq!(calendar.is_open(riyadh(effective, (16, 0, 0))), Ok(false));
    assert_eq!(
        calendar.session_bounds_with(riyadh(effective, (15, 19, 59)), SessionKind::Extended),
        Ok(Some((
            riyadh(effective, (15, 0, 0)),
            riyadh(effective, (15, 20, 0))
        )))
    );
    assert_eq!(
        calendar.session_bounds_with(riyadh(effective, (15, 20, 0)), SessionKind::Extended),
        Ok(Some((
            riyadh(effective, (15, 20, 0)),
            riyadh(effective, (16, 0, 0))
        )))
    );
    assert_eq!(calendar.is_open(riyadh(effective, (5, 0, 0))), Ok(false));
    assert_eq!(
        calendar.is_open(riyadh((2025, 9, 23), (15, 30, 0))),
        Ok(false)
    );
}

#[test]
fn tadawul_window_ordinary_weekday_and_coverage_endpoints() {
    let calendar = calendar_for(Exchange::Tadawul);
    assert_ordinary_weekday(calendar, (2025, 7, 8), (10, 0), (16, 0), &riyadh);
    let coverage = calendar
        .holiday_coverage()
        .expect("Tadawul ships a built-in table");
    assert_eq!(coverage.first(), day(2021, 1, 1));
    assert_eq!(coverage.last(), day(2029, 4, 29));
    assert_eq!(
        calendar.holiday_on(coverage.first().yesterday().expect("representable")),
        None,
        "no answer below the window: 2013-2020 is the unaudited span"
    );
    assert_eq!(
        calendar.holiday_on(coverage.last().tomorrow().expect("representable")),
        None
    );
    // A 2020 probe sits in the unaudited span below the first window: the
    // session questions answer from the sourced normal week (the 2026-10-07
    // bridged-residual ruling, #296) while the holiday-table classification
    // refuses — nothing witnesses the era's holiday layer.
    let unaudited = riyadh((2020, 12, 15), (11, 0, 0));
    assert_eq!(
        calendar.is_open(unaudited),
        Ok(true),
        "the 2020-12-15 Tuesday answers the sourced normal week beside the          one-flank bridged residual"
    );
    assert!(
        matches!(
            calendar.is_closed_trade_date(day(2020, 12, 15), SessionKind::Both).map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::UnresolvedGap { date, .. }) if date == day(2020, 12, 15)
        ),
        "the 2020 classification refuses: no audited window brackets the date"
    );
    // Pre-floor refusal.
    let ancient = riyadh((2009, 12, 31), (11, 0, 0));
    assert!(matches!(
        calendar.is_open(ancient).map_err(|error| error.kind()),
        Err(CalendarQueryErrorKind::BeforeSupportFloor { .. })
    ));
}

#[test]
fn tadawul_window_ships_only_closures() {
    let calendar = calendar_for(Exchange::Tadawul);
    let coverage = calendar
        .holiday_coverage()
        .expect("Tadawul ships a built-in table");
    let mut closed = 0_usize;
    let mut unsourced = 0_usize;
    let mut date = coverage.first();
    while date <= coverage.last() {
        match calendar.holiday_on(date).map(Holiday::kind) {
            None => {}
            Some(HolidayKind::Closed) => closed += 1,
            Some(HolidayKind::Unsourced) => unsourced += 1,
            Some(kind) => panic!("{date} ships a kind Tadawul's calendar does not state: {kind:?}"),
        }
        date = date.tomorrow().expect("the window stays representable");
    }
    assert_eq!(closed, 100, "closures, Tadawul 2021-2029-04-29");
    assert_eq!(
        unsourced, 1,
        "the 2028 National Day substitute remains unresolved"
    );
}

#[test]
fn tadawul_page_gap_dates_refuse_rather_than_claim() {
    let calendar = calendar_for(Exchange::Tadawul);
    for date in [(2028, 2, 22), (2029, 2, 22)] {
        assert_closed(calendar, date, "Tadawul Founding Day", &riyadh);
    }
    // The operator has not announced whether National Day moves to Sunday.
    {
        let date = (2028, 9, 24);
        assert_eq!(
            calendar
                .holiday_on(day(date.0, date.1, date.2))
                .map(Holiday::kind),
            Some(HolidayKind::Unsourced),
            "tadawul {date:?}: the page states nothing, so nothing is claimed"
        );
        assert!(
            calendar
                .is_open(riyadh(date, (11, 0, 0)))
                .is_err_and(|error| matches!(
                    error.kind(),
                    CalendarQueryErrorKind::UnresolvedGap { .. }
                )),
            "tadawul {date:?}: is_open must refuse rather than claim"
        );
        assert!(
            calendar
                .is_closed_trade_date(day(date.0, date.1, date.2), SessionKind::Both)
                .is_err_and(|error| matches!(
                    error.kind(),
                    CalendarQueryErrorKind::UnresolvedGap { .. }
                )),
            "tadawul {date:?}: the closure question must refuse"
        );
    }
    // The 2028 leap-day Eid row sits inside the audited Eid Al Fiter window:
    // it answers Closed like its neighbours.
    assert_eq!(
        calendar.holiday_on(day(2028, 2, 29)).map(Holiday::kind),
        Some(HolidayKind::Closed),
        "2028-02-29 is inside the printed Eid range"
    );
}

// ---------------------------------------------------------------------------
// borsa_istanbul — Borsa İstanbul Equity Market, Europe/Istanbul.
// ---------------------------------------------------------------------------

/// One operator year's weekday closure list and the label its probes carry.
type BistYearClosures<'a> = (&'a [(i16, i8, i8)], &'a str);

/// The weekday closure rows per calendar year, exactly as the operator's
/// `Resmi Tatil Günleri` page (2025-2026: with the annex) prints them. A date
/// that changes or disappears breaks the per-year walk.
const BIST_CLOSURES_PER_YEAR: &[BistYearClosures<'_>] = &[
    (
        &[
            (2012, 4, 23),
            (2012, 5, 1),
            (2012, 8, 20),
            (2012, 8, 21),
            (2012, 8, 30),
            (2012, 10, 25),
            (2012, 10, 26),
            (2012, 10, 29),
        ],
        "BIST 2012",
    ),
    (
        &[
            (2013, 1, 1),
            (2013, 4, 23),
            (2013, 5, 1),
            (2013, 8, 8),
            (2013, 8, 9),
            (2013, 8, 30),
            (2013, 10, 15),
            (2013, 10, 16),
            (2013, 10, 17),
            (2013, 10, 18),
            (2013, 10, 29),
        ],
        "BIST 2013",
    ),
    (
        &[
            (2014, 1, 1),
            (2014, 4, 23),
            (2014, 5, 1),
            (2014, 5, 19),
            (2014, 7, 28),
            (2014, 7, 29),
            (2014, 7, 30),
            (2014, 10, 6),
            (2014, 10, 7),
            (2014, 10, 29),
        ],
        "BIST 2014",
    ),
    (
        &[
            (2015, 1, 1),
            (2015, 4, 23),
            (2015, 5, 1),
            (2015, 5, 19),
            (2015, 7, 17),
            (2015, 9, 24),
            (2015, 9, 25),
            (2015, 10, 29),
        ],
        "BIST 2015",
    ),
    (
        &[
            (2016, 1, 1),
            (2016, 5, 19),
            (2016, 7, 5),
            (2016, 7, 6),
            (2016, 7, 7),
            (2016, 8, 30),
            (2016, 9, 12),
            (2016, 9, 13),
            (2016, 9, 14),
            (2016, 9, 15),
        ],
        "BIST 2016",
    ),
    (
        &[
            (2017, 5, 1),
            (2017, 5, 19),
            (2017, 6, 26),
            (2017, 6, 27),
            (2017, 8, 30),
            (2017, 9, 1),
            (2017, 9, 4),
        ],
        "BIST 2017",
    ),
    (
        &[
            (2018, 1, 1),
            (2018, 4, 23),
            (2018, 5, 1),
            (2018, 6, 15),
            (2018, 8, 21),
            (2018, 8, 22),
            (2018, 8, 23),
            (2018, 8, 24),
            (2018, 8, 30),
            (2018, 10, 29),
        ],
        "BIST 2018",
    ),
    (
        &[
            (2019, 1, 1),
            (2019, 4, 23),
            (2019, 5, 1),
            (2019, 6, 4),
            (2019, 6, 5),
            (2019, 6, 6),
            (2019, 7, 15),
            (2019, 8, 12),
            (2019, 8, 13),
            (2019, 8, 14),
            (2019, 8, 30),
            (2019, 10, 29),
        ],
        "BIST 2019",
    ),
    (
        &[
            (2020, 1, 1),
            (2020, 4, 23),
            (2020, 5, 1),
            (2020, 5, 19),
            (2020, 5, 25),
            (2020, 5, 26),
            (2020, 7, 15),
            (2020, 7, 31),
            (2020, 8, 3),
            (2020, 10, 29),
        ],
        "BIST 2020",
    ),
    (
        &[
            (2021, 1, 1),
            (2021, 4, 23),
            (2021, 5, 13),
            (2021, 5, 14),
            (2021, 5, 19),
            (2021, 7, 15),
            (2021, 7, 20),
            (2021, 7, 21),
            (2021, 7, 22),
            (2021, 7, 23),
            (2021, 8, 30),
            (2021, 10, 29),
        ],
        "BIST 2021",
    ),
    (
        &[
            (2022, 5, 2),
            (2022, 5, 3),
            (2022, 5, 4),
            (2022, 5, 19),
            (2022, 7, 11),
            (2022, 7, 12),
            (2022, 7, 15),
            (2022, 8, 30),
        ],
        "BIST 2022",
    ),
    (
        &[
            (2023, 4, 21),
            (2023, 5, 1),
            (2023, 5, 19),
            (2023, 6, 28),
            (2023, 6, 29),
            (2023, 6, 30),
            (2023, 8, 30),
        ],
        "BIST 2023",
    ),
    (
        &[
            (2024, 1, 1),
            (2024, 4, 10),
            (2024, 4, 11),
            (2024, 4, 12),
            (2024, 4, 23),
            (2024, 5, 1),
            (2024, 6, 17),
            (2024, 6, 18),
            (2024, 6, 19),
            (2024, 7, 15),
            (2024, 8, 30),
            (2024, 10, 29),
        ],
        "BIST 2024",
    ),
    (
        &[
            (2025, 1, 1),
            (2025, 3, 31),
            (2025, 4, 1),
            (2025, 4, 23),
            (2025, 5, 1),
            (2025, 5, 19),
            (2025, 6, 6),
            (2025, 6, 9),
            (2025, 7, 15),
            (2025, 10, 29),
        ],
        "BIST 2025",
    ),
    (
        &[
            (2026, 1, 1),
            (2026, 3, 20),
            (2026, 4, 23),
            (2026, 5, 1),
            (2026, 5, 19),
            (2026, 5, 27),
            (2026, 5, 28),
            (2026, 5, 29),
            (2026, 7, 15),
            (2026, 10, 29),
        ],
        "BIST 2026",
    ),
];

#[test]
fn borsa_istanbul_closures_per_year_match_the_operators_printed_tables() {
    let calendar = calendar_for(Exchange::BorsaIstanbul);
    // Every weekday closure of the operator's yearly tables, per year: the
    // `Resmi Tatil Günleri` page's year tabs (2012-2024) and the annex's
    // no-session dates (2025-2026). Weekend legs are fenced below.
    for (dates, label) in BIST_CLOSURES_PER_YEAR {
        for date in *dates {
            assert_closed(calendar, *date, label, &|d, time| istanbul(d, time));
        }
    }
    // Weekend legs (Zafer Bayramı 2025-08-30 and 2026-08-30, Ramazan Arefesi
    // 2025-03-29, and the backfilled years' weekend `Kapalı` legs) change no
    // trade date and ship no row.
    for date in [
        (2012, 1, 1),
        (2016, 4, 23),
        (2016, 10, 29),
        (2017, 1, 1),
        (2017, 4, 23),
        (2017, 10, 28),
        (2020, 5, 23),
        (2022, 1, 1),
        (2023, 4, 23),
        (2025, 3, 29),
        (2025, 8, 30),
        (2026, 8, 30),
    ] {
        let date = day(date.0, date.1, date.2);
        assert_eq!(
            calendar.holiday_on(date),
            None,
            "a Saturday or Sunday holiday needs no row in a Mon-Fri week: {date:?}"
        );
        // The closure question is asked *about* the date, so where the
        // identity's own metadata declares the date complete the answer is
        // the normal week's shutdown, and where it does not the query
        // refuses naming that date (issue #107's explicit day gate — the
        // same verdict `is_open` on the date already stated).
        if calendar.coverage().coverage_on(date) == DateCoverage::Covered {
            assert!(
                calendar
                    .is_closed_trade_date(date, SessionKind::Both)
                    .expect("the coverage contract must answer a covered date"),
                "{date:?} is shut by the normal week"
            );
        } else {
            let error = calendar
                .is_closed_trade_date(date, SessionKind::Both)
                .expect_err("an incomplete date refuses its closure question");
            assert_eq!(
                error.date(),
                date,
                "{date:?}: the refusal must name the queried date"
            );
        }
    }
}

/// The half days keep their session and end at the printed 13:00. The probes
/// sit at second granularity, so a row that takes any other instant — or
/// copies a neighbouring holiday's — fails.
#[test]
fn each_half_day_closes_at_the_printed_1300_istanbul() {
    let calendar = calendar_for(Exchange::BorsaIstanbul);
    // Half days before the 2015-11-30 midday-call change: the normal day's
    // morning session runs to 12:30 and the afternoon started at 14:00, so the
    // half day is the morning plus the 12:30-13:00 tail and the 13:00 clip
    // deletes the afternoon entirely.
    for date in [
        (2012, 10, 24),
        (2013, 8, 7),
        (2013, 10, 14),
        (2013, 10, 28),
        (2014, 10, 3),
        (2014, 10, 28),
        (2015, 7, 16),
        (2015, 9, 23),
        (2015, 10, 28),
    ] {
        assert_eq!(
            calendar
                .holiday_on(day(date.0, date.1, date.2))
                .map(Holiday::kind),
            Some(HolidayKind::EarlyClose {
                close_ssm: 13 * 3_600
            }),
            "{date:?} carries the printed half-day close"
        );
        assert!(
            calendar
                .is_open(istanbul(date, (12, 29, 59)))
                .expect("a covered date answers"),
            "{date:?} trades to the end of the morning session"
        );
        assert!(
            !calendar
                .is_open(istanbul(date, (12, 45, 0)))
                .expect("a covered date answers"),
            "{date:?} has no lunch-hour session"
        );
        assert!(
            !calendar
                .is_open(istanbul(date, (13, 0, 0)))
                .expect("a covered date answers"),
            "{date:?} closes at 13:00, end-exclusive"
        );
        assert!(
            !calendar
                .is_open(istanbul(date, (14, 0, 0)))
                .expect("a covered date answers"),
            "{date:?} afternoon is gone"
        );
        // The candle ends at the morning session's own 12:30 end: the printed
        // 13:00 is the day's formal close bound, and the executable morning
        // ends half an hour before it.
        assert_eq!(
            calendar
                .candle_end(istanbul(date, (11, 0, 0)), CalendarResolution::Daily)
                .expect("a covered date answers"),
            Some(istanbul(date, (12, 30, 0))),
            "{date:?} candle edge is the morning session's end"
        );
    }
    // Half days from 2016 on: the midday call session spans 13:00, so the day
    // trades to one second before the printed close.
    for date in [
        (2016, 7, 4),
        (2016, 10, 28),
        (2017, 8, 31),
        (2018, 6, 14),
        (2018, 8, 20),
        (2019, 6, 3),
        (2019, 10, 28),
        (2020, 7, 30),
        (2020, 10, 28),
        (2021, 5, 12),
        (2021, 7, 19),
        (2021, 10, 28),
        (2022, 7, 8),
        (2022, 10, 28),
        (2023, 4, 20),
        (2023, 6, 27),
        (2024, 4, 9),
        (2024, 10, 28),
        (2025, 6, 5),
        (2025, 10, 28),
        (2026, 3, 19),
        (2026, 5, 26),
        (2026, 10, 28),
    ] {
        assert_eq!(
            calendar
                .holiday_on(day(date.0, date.1, date.2))
                .map(Holiday::kind),
            Some(HolidayKind::EarlyClose {
                close_ssm: 13 * 3_600
            }),
            "{date:?} carries the printed half-day close"
        );
        assert!(
            calendar
                .is_open(istanbul(date, (12, 59, 59)))
                .expect("a covered date answers"),
            "{date:?} is open one second before the half-day close"
        );
        assert!(
            !calendar
                .is_open(istanbul(date, (13, 0, 0)))
                .expect("a covered date answers"),
            "{date:?} closes at 13:00, end-exclusive"
        );
        assert_eq!(
            calendar
                .candle_end(istanbul(date, (11, 0, 0)), CalendarResolution::Daily)
                .expect("a covered date answers"),
            Some(istanbul(date, (13, 0, 0))),
            "{date:?} candle edge is the printed close"
        );
    }
}

#[test]
fn borsa_istanbul_window_ordinary_weekday_and_coverage_endpoints() {
    let calendar = calendar_for(Exchange::BorsaIstanbul);
    // An ordinary weekday inside the window: continuous 10:00-18:00, closing
    // envelope to 18:10, closes end-exclusive.
    assert_ordinary_weekday(calendar, (2025, 6, 17), (10, 0), (18, 10), &|date, time| {
        istanbul(date, time)
    });
    // An ordinary weekday inside the backfilled era: after the 2016-11-14
    // extended day the continuous sessions run 10:00-13:00 and 14:00-18:00 and
    // the closing envelope ends at 18:10.
    assert_ordinary_weekday(calendar, (2017, 3, 16), (11, 0), (18, 10), &|date, time| {
        istanbul(date, time)
    });
    let coverage = calendar
        .holiday_coverage()
        .expect("Borsa Istanbul ships a built-in table");
    assert_eq!(coverage.first(), day(2012, 3, 2));
    assert_eq!(coverage.last(), day(2027, 1, 3));

    let new_year = day(2027, 1, 1);
    assert_eq!(
        calendar.holiday_on(new_year).map(Holiday::kind),
        Some(HolidayKind::Closed)
    );
    for date in [day(2027, 1, 2), day(2027, 1, 3)] {
        assert_eq!(calendar.holiday_on(date), None);
    }
    for day_of_month in 1..=3 {
        let date = day(2027, 1, day_of_month);
        assert_eq!(
            calendar.is_closed_trade_date(date, SessionKind::Both),
            Ok(true)
        );
        assert_eq!(
            calendar.is_open(istanbul((2027, 1, day_of_month), (11, 0, 0))),
            Ok(false)
        );
    }

    // A 2012 probe below the window start (the floor and 2012-03-01 sit below
    // the operator's first year tab) answers its session questions from the
    // sourced normal week (the 2026-10-07 bridged-residual ruling, #296; the
    // 2026-10-05 no-changes verification sourced the week from the floor),
    // while the holiday-table classification refuses: nothing witnesses the
    // pre-2012 holiday layer.
    let unaudited = istanbul((2012, 2, 20), (11, 0, 0));
    assert_eq!(
        calendar.is_open(unaudited),
        Ok(true),
        "the 2012-02-20 Monday answers the sourced normal week beside the          one-flank bridged residual"
    );
    assert!(
        matches!(
            calendar.is_closed_trade_date(day(2012, 2, 20), SessionKind::Both).map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::UnresolvedGap { date, .. }) if date == day(2012, 2, 20)
        ),
        "the 2012 classification refuses: no audited window brackets the date"
    );
    // The first weekday beyond the audited New Year weekend still refuses.
    let outside = istanbul((2027, 1, 4), (11, 0, 0));
    assert!(matches!(
        calendar.is_open(outside).map_err(|error| error.kind()),
        Err(CalendarQueryErrorKind::OutsideCoveredRange { date, .. }) if date == day(2027, 1, 4)
    ));
    // Pre-floor refusal.
    let ancient = istanbul((2009, 12, 31), (11, 0, 0));
    assert!(matches!(
        calendar.is_open(ancient).map_err(|error| error.kind()),
        Err(CalendarQueryErrorKind::BeforeSupportFloor { .. })
    ));
}

#[test]
fn borsa_istanbul_window_ships_only_closures_and_half_days() {
    let calendar = calendar_for(Exchange::BorsaIstanbul);
    let coverage = calendar
        .holiday_coverage()
        .expect("Borsa Istanbul ships a built-in table");
    let mut closed = 0_usize;
    let mut half_days = 0_usize;
    let mut date = coverage.first();
    while date <= coverage.last() {
        match calendar.holiday_on(date).map(Holiday::kind) {
            None => {}
            Some(HolidayKind::Closed) => closed += 1,
            Some(HolidayKind::EarlyClose { close_ssm }) if close_ssm == 13 * 3_600 => {
                half_days += 1;
            }
            Some(other) => {
                panic!("{date} ships a kind Borsa Istanbul's tables do not state: {other:?}")
            }
        }
        date = date.tomorrow().expect("the window stays representable");
    }
    assert_eq!(
        (closed, half_days),
        (146, 32),
        "closures and 13:00 half days through January 3, 2027"
    );
}

/// Detaching the built-in table restores the pure normal week on dates the
/// table covers and refuses nothing.
#[test]
fn every_table_detaches_to_the_normal_week() {
    for (exchange, probe) in [
        (Exchange::B3, &sao_paulo as &At),
        (Exchange::Tadawul, &riyadh as &At),
        (Exchange::BorsaIstanbul, &istanbul as &At),
    ] {
        let calendar = calendar_for(exchange);
        let detached = calendar.without_holidays();
        assert_eq!(detached.holiday_coverage(), None, "{exchange:?}");
        // On B3's Ash Wednesday the detached snapshot answers the ordinary
        // long grid where the built-in table states the late open; the other
        // two venues have an ordinary Wednesday there.
        assert!(
            detached
                .is_open(probe((2025, 3, 5), (11, 0, 0)))
                .expect("a detached snapshot claims no coverage"),
            "{exchange:?}: the detached snapshot answers the normal week"
        );
        assert_eq!(
            detached.holiday_on(day(2025, 3, 5)),
            None,
            "{exchange:?}: the detached snapshot carries no row"
        );
    }
}
mod nzx {
    use super::*;

    fn nzx() -> ExchangeCalendar {
        calendar_for_exchange(Exchange::Nzx)
    }

    fn akl(date: (i16, i8, i8), time: (u32, u32, u32)) -> jiff::Timestamp {
        local_opt(&AUCKLAND, date, time).expect("fixture must be an unambiguous Auckland instant")
    }

    #[test]
    fn a_representative_closure_answers_in_each_published_year() {
        let calendar = nzx();
        for date in [(2025, 2, 6), (2026, 4, 27), (2027, 1, 4)] {
            assert_closure(calendar, date, "nzx");
        }
        // The ledger horizon sits at the floor since the 2026-10-05
        // no-changes verification — the operator's own trading-hours page
        // print (docs/evidence/nzx.md, Normal week) and the sheet's own
        // closures answer from 2010-01-01 — so closures across the whole
        // window answer through the identity-backed surface, 2020-04-27
        // included.
        assert_closure(calendar, (2020, 4, 27), "nzx");
        assert_closure(calendar, (2011, 4, 25), "nzx");
        // The 2016/2017 memorandum re-joined the windows from 2016-12-23: its
        // closures answer like every sourced date, Christmas Day Observed
        // 2016-12-27 and Waitangi Day 2017-02-06 included — the latter sat
        // inside the former capture gap.
        assert_closure(calendar, (2016, 12, 27), "nzx");
        assert_closure(calendar, (2017, 2, 6), "nzx");
        // The former gap's own two closures — Queen's Birthday 2016-06-06 and
        // Labour Day 2016-10-24 — key to the operator's dairy-derivatives
        // memorandum of 20 November 2015, the 2015/2016 edition of the
        // holiday-memo series recovered from the operator's derivatives site
        // on 2026-10-03 UTC.
        assert_closure(calendar, (2016, 6, 6), "nzx");
        assert_closure(calendar, (2016, 10, 24), "nzx");
        // 2017-04-14 is the Derivatives page's own Good Friday row on the
        // former gap's far side; with the memorandum covering the span before
        // it, the day's own behind-derivation reads the audited span and the
        // date answers its closure question too.
        assert_eq!(
            calendar.holiday_on(day(2017, 4, 14)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        assert!(
            calendar
                .is_closed_trade_date(day(2017, 4, 14), SessionKind::Both)
                .expect("the memorandum re-joined the windows before the date"),
            "2017-04-14 has no session in either phase"
        );
        // ANZAC Day 2026: the sheet mondayises the Saturday to its own printed
        // Monday. The Saturday itself is closed by the normal week and ships
        // no row.
        assert_eq!(
            calendar.holiday_on(day(2026, 4, 25)).map(Holiday::kind),
            None
        );
        assert!(
            calendar
                .is_closed_trade_date(day(2026, 4, 25), SessionKind::Both)
                .expect("the coverage contract must answer a covered date")
        );
        assert!(
            !calendar
                .is_open(akl((2026, 4, 27), (11, 0, 0)))
                .expect("covered")
        );
    }

    #[test]
    fn an_abbreviated_day_restates_the_operators_own_grid() {
        let calendar = nzx();
        let d = day(2025, 12, 24);
        let Some(HolidayKind::ReplacementBlocks(blocks)) =
            calendar.holiday_on(d).map(Holiday::kind)
        else {
            panic!("2025-12-24 must ship a replacement block set");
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
            vec![
                (
                    exchange_hours::ExceptionBlockKind::Extended,
                    0,
                    30_600,
                    36_000
                ),
                (
                    exchange_hours::ExceptionBlockKind::Regular,
                    0,
                    36_000,
                    45_900
                ),
                (
                    exchange_hours::ExceptionBlockKind::OrderEntry,
                    0,
                    45_900,
                    46_770
                ),
                (
                    exchange_hours::ExceptionBlockKind::Extended,
                    0,
                    46_770,
                    46_830
                ),
            ],
            "the blocks are the operator's abbreviated column, phase for phase"
        );
        // Pre-open prints (reported off-market trades) and the shortened
        // regular session answer open ...
        assert!(
            calendar
                .is_open(akl((2025, 12, 24), (9, 0, 0)))
                .expect("covered")
        );
        assert!(
            calendar
                .is_open(akl((2025, 12, 24), (11, 0, 0)))
                .expect("covered")
        );
        // ... the Pre-Close queue stays out of `is_open` ...
        assert!(
            !calendar
                .is_open(akl((2025, 12, 24), (12, 50, 0)))
                .expect("covered")
        );
        // ... the closing-uncross envelope is tradeable to its 13:00:30 end,
        // end-exclusive ...
        assert!(
            calendar
                .is_open(akl((2025, 12, 24), (12, 59, 45)))
                .expect("covered")
        );
        assert!(
            !calendar
                .is_open(akl((2025, 12, 24), (13, 0, 30)))
                .expect("covered")
        );
        // ... and nothing answers after the day's own close, not even the
        // ordinary 17:00 envelope.
        assert!(
            !calendar
                .is_open(akl((2025, 12, 24), (16, 0, 0)))
                .expect("covered")
        );
        assert!(
            !calendar
                .is_open(akl((2025, 12, 24), (17, 0, 0)))
                .expect("covered")
        );
        // The trade date still resolves to the abbreviated day itself.
        assert_eq!(
            calendar
                .trade_date(akl((2025, 12, 24), (11, 0, 0)))
                .expect("covered"),
            Some(d)
        );
    }

    /// The three abbreviated-day eras restate their own operator grid, phase
    /// for phase: the 2010-2012 grid (9:00 pre-open, 15:45 normal close), the
    /// 2013-2020 grid (9:00 pre-open, 12:45 normal close) and the 2021+ grid
    /// (8:30 pre-open, 12:45 normal close).
    #[test]
    fn the_pre_2025_abbreviated_days_restate_their_era_grid() {
        let calendar = nzx();
        let blocks_of = |date: (i16, i8, i8)| match calendar
            .holiday_on(day(date.0, date.1, date.2))
            .map(Holiday::kind)
        {
            Some(HolidayKind::ReplacementBlocks(blocks)) => blocks
                .iter()
                .map(|block| (block.kind(), block.open_ssm(), block.close_ssm()))
                .collect::<Vec<_>>(),
            other => panic!("{date:?} must ship a replacement block set, got {other:?}"),
        };
        let grid = |pre_open: u32, regular_end: u32| {
            vec![
                (
                    exchange_hours::ExceptionBlockKind::Extended,
                    pre_open,
                    36_000,
                ),
                (
                    exchange_hours::ExceptionBlockKind::Regular,
                    36_000,
                    regular_end,
                ),
                (
                    exchange_hours::ExceptionBlockKind::OrderEntry,
                    regular_end,
                    regular_end + 870,
                ),
                (
                    exchange_hours::ExceptionBlockKind::Extended,
                    regular_end + 870,
                    regular_end + 930,
                ),
            ]
        };
        // 2010-2012: Normal Trading 10:00-15:45, Pre-Close 15:45-16:00.
        for date in [(2010, 4, 1), (2011, 12, 23), (2012, 12, 31)] {
            assert_eq!(blocks_of(date), grid(32_400, 56_700), "{date:?}");
        }
        // 2013-2020: Normal Trading 10:00-12:45, Pre-Close 12:45-13:00, 9:00
        // Pre-open — including the two 2020 days that hold the 9:00 Pre-open
        // at its narrowest sourced value.
        for date in [(2013, 12, 24), (2018, 12, 31), (2020, 12, 31)] {
            assert_eq!(blocks_of(date), grid(32_400, 45_900), "{date:?}");
        }
        // 2021 onward: the sourced 8:30 Pre-open.
        for date in [(2021, 12, 24), (2024, 12, 31)] {
            assert_eq!(blocks_of(date), grid(30_600, 45_900), "{date:?}");
        }
    }

    /// 2020-12-24 sits above the ledger horizon, so the replacement day's own
    /// blocks answer session queries: the disputed 8:30-9:00 hour stays out,
    /// the 9:00 Pre-open prints, the Pre-Close queue stays out of `is_open`
    /// and the closing uncross envelope trades to its 13:00:30 end.
    #[test]
    fn the_2020_abbreviated_day_answers_with_the_900_pre_open() {
        let calendar = nzx();
        assert!(
            !calendar
                .is_open(akl((2020, 12, 24), (8, 45, 0)))
                .expect("covered"),
            "the disputed 8:30-9:00 Pre-open hour is withheld"
        );
        assert!(
            calendar
                .is_open(akl((2020, 12, 24), (9, 30, 0)))
                .expect("covered"),
            "the 9:00 Pre-open prints"
        );
        assert!(
            calendar
                .is_open(akl((2020, 12, 24), (11, 0, 0)))
                .expect("covered"),
            "the shortened regular session trades"
        );
        assert!(
            !calendar
                .is_open(akl((2020, 12, 24), (12, 50, 0)))
                .expect("covered"),
            "the Pre-Close queue stays out of is_open"
        );
        assert!(
            calendar
                .is_open(akl((2020, 12, 24), (12, 59, 45)))
                .expect("covered"),
            "the closing uncross envelope trades"
        );
        assert!(
            !calendar
                .is_open(akl((2020, 12, 24), (13, 0, 30)))
                .expect("covered"),
            "closes are end-exclusive at the abbreviated envelope end"
        );
        assert!(
            !calendar
                .is_open(akl((2020, 12, 24), (17, 0, 0)))
                .expect("covered"),
            "nothing answers after the day's own close"
        );
    }

    #[test]
    fn an_ordinary_weekday_answers_and_closes_end_exclusively() {
        let calendar = nzx();
        // Tuesday 2025-07-15: inside the window, no row, normal envelope.
        assert_eq!(calendar.holiday_on(day(2025, 7, 15)), None);
        assert!(
            calendar
                .is_open(akl((2025, 7, 15), (11, 0, 0)))
                .expect("covered")
        );
        assert_eq!(
            calendar
                .session_bounds(akl((2025, 7, 15), (11, 0, 0)))
                .expect("covered"),
            Some((
                akl((2025, 7, 15), (10, 0, 0)),
                akl((2025, 7, 15), (16, 45, 0))
            ))
        );
        // The closing-uncross envelope runs to 17:00:30, end-exclusive.
        assert!(
            calendar
                .is_open(akl((2025, 7, 15), (17, 0, 0)))
                .expect("covered")
        );
        assert!(
            calendar
                .is_open(before(&AUCKLAND, (2025, 7, 15), (17, 0, 30)))
                .expect("covered")
        );
        assert!(
            !calendar
                .is_open(akl((2025, 7, 15), (17, 0, 30)))
                .expect("covered")
        );
    }

    #[test]
    fn the_window_refuses_on_both_sides_of_the_operators_horizon() {
        let calendar = nzx();
        let coverage = calendar.holiday_coverage().expect("nzx ships a table");
        assert_eq!(coverage.first(), day(2010, 1, 1));
        assert_eq!(coverage.last(), day(2028, 1, 4));
        // The one audited window runs unbroken from the floor to the
        // operator's 2028-01-04 horizon: the former 2016-04-26..2016-12-22
        // capture gap closed on 2026-10-03 UTC when the series' 2015/2016
        // edition surfaced on the operator's derivatives site, so the span's
        // two closures answer and the ordinary days between them answer as
        // audited normal.
        assert_eq!(
            coverage.windows(),
            vec![(day(2010, 1, 1), day(2028, 1, 4))],
            "the one audited window runs unbroken from the floor to the horizon"
        );
        assert_eq!(
            calendar.holiday_on(day(2016, 6, 8)),
            None,
            "2016-06-08 is the former gap's ordinary day and ships no row"
        );
        assert!(
            calendar
                .is_open(akl((2016, 6, 8), (11, 0, 0)))
                .expect("the dairy memorandum's complete season list audits the day normal")
        );
        assert_eq!(
            calendar.holiday_on(day(2016, 12, 22)),
            None,
            "2016-12-22 is the Main Board memorandum's eve and ships no row"
        );
        assert!(
            calendar
                .is_open(akl((2016, 12, 22), (11, 0, 0)))
                .expect("covered")
        );
        assert_eq!(
            calendar.holiday_on(day(2016, 12, 26)).map(Holiday::kind),
            Some(HolidayKind::Closed),
            "the memorandum's Boxing Day row is still its own"
        );
        assert_eq!(
            calendar.holiday_on(day(2017, 2, 6)).map(Holiday::kind),
            Some(HolidayKind::Closed),
            "Waitangi Day 2017 is the memorandum's own row"
        );
        assert!(
            !calendar
                .is_open(akl((2017, 2, 6), (11, 0, 0)))
                .expect("covered"),
            "Waitangi Day 2017 is shut midday"
        );
        // An ordinary weekday inside the re-joined span the memorandum audits
        // (its table runs to Labour Day 2017-10-23): March 2017 prints no
        // arrangement, so the day answers normally.
        assert!(
            calendar
                .is_open(akl((2017, 3, 15), (11, 0, 0)))
                .expect("covered")
        );
        assert_eq!(
            calendar.holiday_on(day(2017, 4, 14)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        // Before the support floor.
        assert!(matches!(
            calendar
                .is_open(akl((2009, 12, 31), (11, 0, 0)))
                .map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::BeforeSupportFloor { .. })
        ));
        // January 5, 2028 is the first weekday beyond the memorandum.
        assert!(matches!(
            calendar
                .is_open(akl((2028, 1, 5), (11, 0, 0)))
                .map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::OutsideCoveredRange { .. })
        ));
        // The last published date is a printed closure.
        assert!(
            !calendar
                .is_open(akl((2028, 1, 4), (11, 0, 0)))
                .expect("covered")
        );
        // Detaching the table restores the pure normal week everywhere.
        assert_eq!(calendar.without_holidays().holiday_coverage(), None);
        assert!(
            calendar
                .without_holidays()
                .is_open(akl((2028, 1, 5), (11, 0, 0)))
                .expect("a detached snapshot claims no coverage")
        );
    }

    #[test]
    fn the_market_holidays_memorandum_extends_coverage_into_2028() {
        let calendar = nzx();
        for date in [
            (2027, 2, 8),
            (2027, 3, 26),
            (2027, 3, 29),
            (2027, 4, 26),
            (2027, 6, 7),
            (2027, 6, 25),
            (2027, 10, 25),
            (2027, 12, 27),
            (2027, 12, 28),
            (2028, 1, 3),
            (2028, 1, 4),
        ] {
            assert_closure(calendar, date, "nzx");
        }
        for date in [(2027, 12, 24), (2027, 12, 31)] {
            assert_eq!(calendar.is_open_regular(akl(date, (12, 44, 59))), Ok(true));
            assert_eq!(calendar.is_open(akl(date, (12, 45, 0))), Ok(false));
            assert_eq!(
                calendar.is_accepting_orders(akl(date, (12, 45, 0))),
                Ok(true)
            );
            assert_eq!(calendar.is_open(akl(date, (13, 0, 0))), Ok(true));
            assert_eq!(calendar.is_open(akl(date, (13, 0, 30))), Ok(false));
        }
        assert_eq!(calendar.is_open(akl((2027, 6, 9), (11, 0, 0))), Ok(true));
    }

    #[test]
    fn every_shipped_row_matches_the_sheets_per_year() {
        let rows = rows_per_year(nzx());
        assert_eq!(
            rows.len(),
            229,
            "155 closures and 33 abbreviated days before 2025, then 35 closures and six abbreviated days"
        );
        // 2010-2024, read off the operator's own pages per year.
        assert_eq!(tally(&rows, 2010), (10, 0, 3), "2010");
        assert_eq!(tally(&rows, 2011), (9, 0, 3), "2011");
        assert_eq!(tally(&rows, 2012), (10, 0, 3), "2012");
        assert_eq!(tally(&rows, 2013), (10, 0, 2), "2013");
        assert_eq!(tally(&rows, 2014), (10, 0, 2), "2014");
        assert_eq!(tally(&rows, 2015), (11, 0, 2), "2015");
        assert_eq!(
            tally(&rows, 2016),
            (11, 0, 2),
            "2016: the January-April sheet dates, the dairy memorandum's June \
             and October closures, plus the 2016/2017 memorandum's December rows"
        );
        assert_eq!(
            tally(&rows, 2017),
            (10, 0, 2),
            "2017: the memorandum's January-February closures, the Derivatives \
             page's April-June closures plus the October-December Main Board \
             sheet"
        );
        assert_eq!(tally(&rows, 2018), (10, 0, 2), "2018");
        assert_eq!(tally(&rows, 2019), (10, 0, 2), "2019");
        assert_eq!(tally(&rows, 2020), (10, 0, 2), "2020");
        assert_eq!(tally(&rows, 2021), (10, 0, 2), "2021");
        assert_eq!(
            tally(&rows, 2022),
            (12, 0, 2),
            "2022: the Queen Elizabeth II Memorial Day closure included"
        );
        assert_eq!(tally(&rows, 2023), (11, 0, 2), "2023");
        assert_eq!(tally(&rows, 2024), (11, 0, 2), "2024");
        assert_eq!(
            tally(&rows, 2025),
            (11, 0, 2),
            "2025: eleven closures, two abbreviated days"
        );
        assert_eq!(
            tally(&rows, 2026),
            (11, 0, 2),
            "2026: eleven closures, two abbreviated days"
        );
        assert_eq!(tally(&rows, 2027), (11, 0, 2), "2027 memorandum");
        assert_eq!(tally(&rows, 2028), (2, 0, 0), "2028 January closures");
        // The abbreviated days carry no scalar instant and sit only on the
        // sheet's own dates: flipping one to an early close, or moving a
        // closure to a neighbour date, breaks the tallies above or the shapes
        // here.
        for (date, kind, instant) in &rows {
            if kind == "replacement" {
                assert!(
                    matches!(
                        date,
                        (2010, 4, 1)
                            | (2011, 4, 21)
                            | (2012, 4, 5)
                            // December abbreviated days, the sheets' own
                            // dates: 24|31 December except where the sheets
                            // printed 22/23/29/30.
                            | (2010 | 2012 | 2013 | 2014 | 2015 | 2018 | 2019
                                | 2020 | 2021 | 2024 | 2025 | 2026 | 2027, 12, 24 | 31)
                            | (2011 | 2016 | 2022, 12, 23 | 30)
                            | (2017 | 2023, 12, 22 | 29)
                    ),
                    "the abbreviated days are exactly the sheets' own: {date:?}"
                );
            }
            assert_eq!(
                *instant, None,
                "no nzx row states a scalar instant: {date:?}"
            );
        }
    }
}

mod asx {
    use super::*;

    fn asx() -> ExchangeCalendar {
        calendar_for_exchange(Exchange::Asx)
    }

    fn syd(date: (i16, i8, i8), time: (u32, u32, u32)) -> jiff::Timestamp {
        local_opt(&SYDNEY, date, time).expect("fixture must be an unambiguous Sydney instant")
    }

    #[test]
    fn a_representative_closure_answers_in_each_published_year() {
        let calendar = asx();
        for date in [(2025, 12, 25), (2026, 4, 6), (2027, 12, 27)] {
            assert_closure(calendar, date, "asx");
        }
        // Australia Day 2025 sits above the 2013-09-16 horizon: the pre-SR15
        // grid is the operator's own phase-timetable page sourced back to that
        // capture (docs/evidence/asx.md), so the identity answers the date and
        // the row and the session agree that it is closed.
        assert_eq!(
            calendar.holiday_on(day(2025, 1, 27)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        assert!(
            calendar
                .is_closed_trade_date(day(2025, 1, 27), SessionKind::Both)
                .expect("a sourced-era date answers"),
            "Australia Day 2025 is a closed trade date"
        );
        // The 2027 Christmas row is the sheet's own substitute date.
        assert!(
            !calendar
                .is_open(syd((2027, 12, 27), (11, 0, 0)))
                .expect("covered"),
            "the substitute Monday is closed"
        );
        // Pre-2025 closure rows answer through `holiday_on` and — since the
        // 2026-10-05 no-changes verification sourced the grid from the floor —
        // through the session layer too: 2010-04-26 is the sheet's own observed
        // ANZAC Monday and 2013-01-28 its observed Australia Day.
        for date in [(2010, 4, 26), (2013, 1, 28)] {
            assert_eq!(
                calendar
                    .holiday_on(day(date.0, date.1, date.2))
                    .map(Holiday::kind),
                Some(HolidayKind::Closed),
                "{date:?}"
            );
        }
        // ANZAC Day 2027 prints `OPEN` on the sheet: audited normal, no row.
        assert_eq!(
            calendar.holiday_on(day(2027, 4, 26)).map(Holiday::kind),
            None
        );
        assert!(
            calendar
                .is_open(syd((2027, 4, 26), (11, 0, 0)))
                .expect("covered")
        );
        // ANZAC Day 2026 prints `CLOSED` against the Saturday; the row
        // restates it and the answer matches the normal week.
        assert_eq!(
            calendar.holiday_on(day(2026, 4, 25)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
    }

    #[test]
    fn the_annual_sheet_scalar_ends_at_1410_when_full_phases_are_missing() {
        let calendar = asx();
        let date = (2027, 12, 24);
        assert_eq!(
            calendar.holiday_on(day(2027, 12, 24)).map(Holiday::kind),
            Some(HolidayKind::EarlyClose {
                close_ssm: 14 * 3_600 + 10 * 60
            })
        );
        assert!(
            calendar
                .is_open(before(&SYDNEY, date, (14, 10, 0)))
                .unwrap()
        );
        assert!(!calendar.is_open(syd(date, (14, 10, 0))).unwrap());
    }

    #[test]
    fn the_legacy_attachments_preserve_the_abbreviated_auction() {
        use exchange_hours::SessionState;
        let calendar = asx();
        for year in [2018, 2020, 2021, 2024] {
            for date in [(year, 12, 24), (year, 12, 31)] {
                assert!(matches!(
                    calendar
                        .holiday_on(day(year, 12, date.2))
                        .map(Holiday::kind),
                    Some(HolidayKind::ReplacementBlocks(_))
                ));
                for (time, expected) in [
                    ((7, 0, 0), SessionState::OrderEntry),
                    ((9, 59, 45), SessionState::OpenExtended),
                    ((13, 59, 59), SessionState::OpenRegular),
                    ((14, 0, 0), SessionState::OrderEntry),
                    ((14, 10, 0), SessionState::OpenExtended),
                    ((14, 10, 59), SessionState::OpenExtended),
                    ((14, 11, 0), SessionState::Closed),
                    ((14, 20, 0), SessionState::Closed),
                ] {
                    assert_eq!(
                        calendar.session_state(syd(date, time)),
                        Ok(expected),
                        "{date:?} {time:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn sr15_year_end_schedules_answer_the_shortened_phases_and_auction_gaps() {
        use exchange_hours::SessionState;

        let calendar = asx();
        for date in [
            (2025, 12, 24),
            (2025, 12, 31),
            (2026, 12, 24),
            (2026, 12, 31),
        ] {
            let trade_date = day(date.0, date.1, date.2);
            assert!(matches!(
                calendar.holiday_on(trade_date).map(Holiday::kind),
                Some(HolidayKind::ReplacementBlocks(_))
            ));
            for (time, expected) in [
                ((6, 59, 59), SessionState::Closed),
                ((7, 0, 0), SessionState::OrderEntry),
                ((9, 58, 59), SessionState::OrderEntry),
                ((9, 59, 0), SessionState::OpenExtended),
                ((9, 59, 14), SessionState::OpenExtended),
                ((9, 59, 15), SessionState::Closed),
                ((9, 59, 44), SessionState::Closed),
                ((9, 59, 45), SessionState::OpenRegular),
                ((9, 59, 59), SessionState::OpenRegular),
                ((10, 0, 0), SessionState::OpenRegular),
                ((13, 59, 59), SessionState::OpenRegular),
                ((14, 0, 0), SessionState::OrderEntry),
                ((14, 9, 59), SessionState::OrderEntry),
                ((14, 10, 0), SessionState::OpenExtended),
                ((14, 10, 29), SessionState::OpenExtended),
                ((14, 10, 30), SessionState::Closed),
                ((14, 10, 59), SessionState::Closed),
                ((14, 11, 0), SessionState::OpenExtended),
                ((14, 21, 29), SessionState::OpenExtended),
                ((14, 21, 30), SessionState::Closed),
            ] {
                assert_eq!(
                    calendar.session_state(syd(date, time)).expect("covered"),
                    expected,
                    "{date:?} {time:?}"
                );
            }
            let pre_open = syd(date, (8, 0, 0));
            assert!(calendar.is_order_entry_only(pre_open).expect("covered"));
            assert!(calendar.is_accepting_orders(pre_open).expect("covered"));
            assert!(!calendar.is_open(pre_open).expect("covered"));
            assert_eq!(
                calendar.session_bounds(pre_open).expect("covered"),
                Some((syd(date, (9, 59, 0)), syd(date, (9, 59, 15))))
            );
            assert_eq!(
                calendar
                    .session_bounds(syd(date, (14, 15, 0)))
                    .expect("covered"),
                Some((syd(date, (14, 11, 0)), syd(date, (14, 21, 30))))
            );
            assert_eq!(
                calendar
                    .trade_date(syd(date, (14, 21, 29)))
                    .expect("covered"),
                Some(trade_date)
            );
            assert!(
                !calendar
                    .is_accepting_orders(syd(date, (14, 21, 30)))
                    .expect("covered")
            );
        }
    }

    #[test]
    fn an_ordinary_weekday_answers_and_closes_end_exclusively() {
        let calendar = asx();
        assert_eq!(calendar.holiday_on(day(2025, 7, 15)), None);
        assert!(
            calendar
                .is_open(syd((2025, 7, 15), (11, 0, 0)))
                .expect("covered")
        );
        assert!(
            calendar
                .is_open(syd((2025, 7, 15), (12, 30, 0)))
                .expect("covered")
        );
        // The envelope's last tradeable instant is the 16:21:30 Post Close
        // end; closes are end-exclusive.
        assert!(
            calendar
                .is_open(syd((2025, 7, 15), (16, 15, 0)))
                .expect("covered")
        );
        assert!(
            calendar
                .is_open(before(&SYDNEY, (2025, 7, 15), (16, 21, 30)))
                .expect("covered")
        );
        assert!(
            !calendar
                .is_open(syd((2025, 7, 15), (16, 21, 30)))
                .expect("covered")
        );
    }

    #[test]
    fn the_window_refuses_before_the_floor_and_the_sheet_has_no_forward_gap() {
        let calendar = asx();
        let coverage = calendar.holiday_coverage().expect("asx ships a table");
        assert_eq!(coverage.first(), day(2010, 1, 1));
        assert_eq!(coverage.last(), day(2027, 12, 31));
        assert!(matches!(
            calendar
                .is_open(syd((2009, 12, 31), (11, 0, 0)))
                .map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::BeforeSupportFloor { .. })
        ));
        // ASX publishes the full 2027 sheet, so the last trading day of the
        // window — a half day, `CLOSE EARLY` — answers rather than refuses.
        assert!(
            calendar
                .is_open(syd((2027, 12, 31), (11, 0, 0)))
                .expect("the operator publishes 2027")
        );
        assert!(
            !calendar
                .is_open(syd((2027, 12, 31), (14, 10, 0)))
                .expect("covered")
        );
        assert_eq!(calendar.without_holidays().holiday_coverage(), None);
    }

    #[test]
    fn every_shipped_row_matches_the_sheets_per_year() {
        let rows = rows_per_year(asx());
        assert_eq!(
            rows.len(),
            174,
            "121 pre-2025 closures + 24 pre-2025 shortened sessions, 23 closures and \
             six half days across 2025-2027"
        );
        // 2010-2024, read off each year's own operator sheet.
        assert_eq!(tally(&rows, 2010), (8, 2, 0), "2010");
        assert_eq!(
            tally(&rows, 2011),
            (8, 2, 0),
            "2011: the Easter Tuesday one-off included"
        );
        assert_eq!(tally(&rows, 2012), (8, 2, 0), "2012");
        assert_eq!(tally(&rows, 2013), (8, 2, 0), "2013");
        assert_eq!(tally(&rows, 2014), (8, 2, 0), "2014");
        assert_eq!(
            tally(&rows, 2015),
            (8, 2, 0),
            "2015: the Saturday ANZAC included"
        );
        assert_eq!(tally(&rows, 2016), (8, 2, 0), "2016");
        assert_eq!(
            tally(&rows, 2017),
            (8, 0, 0),
            "2017: the sheet prints no Last Business Day rows, so no early close"
        );
        assert_eq!(tally(&rows, 2018), (8, 0, 2), "2018");
        assert_eq!(tally(&rows, 2019), (8, 2, 0), "2019");
        assert_eq!(
            tally(&rows, 2020),
            (8, 0, 2),
            "2020: the Saturday ANZAC (no substitute) included"
        );
        assert_eq!(
            tally(&rows, 2021),
            (8, 0, 2),
            "2021: the Sunday ANZAC included"
        );
        assert_eq!(
            tally(&rows, 2022),
            (9, 0, 0),
            "2022: the National Day of Mourning included; both year-end rows print OPEN"
        );
        assert_eq!(
            tally(&rows, 2023),
            (8, 0, 0),
            "2023: both year-end rows print OPEN, so no early close"
        );
        assert_eq!(tally(&rows, 2024), (8, 0, 2), "2024");
        assert_eq!(
            tally(&rows, 2025),
            (8, 0, 2),
            "2025: eight closures, two half days"
        );
        assert_eq!(
            tally(&rows, 2026),
            (8, 0, 2),
            "2026: eight closures (including Saturday ANZAC), two replacement half days"
        );
        assert_eq!(
            tally(&rows, 2027),
            (7, 2, 0),
            "2027: seven closures (ANZAC prints OPEN), two half days"
        );
        for (date, _, instant) in &rows {
            if instant.is_some() {
                assert_eq!(*instant, Some(14 * 3_600 + 10 * 60), "{date:?}");
            }
        }
        // The scalar early closes sit only on the sheets' own dates: adding
        // one to 2017/2022/2023 (whose sheets print none) or moving a closure
        // breaks the tallies above.
        for (date, _, instant) in &rows {
            if instant.is_some() {
                assert!(
                    matches!(
                        date,
                        (2010 | 2012 | 2013 | 2014 | 2015 | 2019 | 2027, 12, 24 | 31)
                            | (2011 | 2016, 12, 23 | 30)
                    ),
                    "the early closes are exactly the sheets' own: {date:?}"
                );
            }
        }
    }

    /// Dates from the floor-sourced grid answer from their own facts since the
    /// 2026-10-05 no-changes verification retired the carried region
    /// (docs/evidence/asx.md): 2022-09-22 is the National Day of Mourning the
    /// sheet gained between replays and 2023-12-25 a Christmas Monday, so the
    /// 11:00 probe answers closed. The formerly carried dates answer too —
    /// 2010-12-24 trades its morning and shuts at the sheet's own 14:10 early
    /// close, end-exclusive, and the sheet's one-off Easter Tuesday
    /// 2011-04-26 answers as the closure its row states.
    #[test]
    fn the_retired_carried_region_answers_the_sheets_rows() {
        let calendar = asx();
        for date in [(2022, 9, 22), (2023, 12, 25)] {
            assert!(
                calendar.holiday_on(day(date.0, date.1, date.2)).is_some(),
                "{date:?} ships a row"
            );
            let verdict = calendar.is_open(syd(date, (11, 0, 0)));
            assert!(
                matches!(&verdict, Ok(open) if !*open),
                "{date:?} is a closure, so the 11:00 probe answers closed, got {verdict:?}"
            );
        }
        for date in [(2010, 12, 24), (2011, 4, 26)] {
            assert!(
                calendar.holiday_on(day(date.0, date.1, date.2)).is_some(),
                "{date:?} ships a row"
            );
        }
        // The 2010-12-24 early close: the morning trades, 14:10 shuts.
        assert!(
            calendar
                .is_open(syd((2010, 12, 24), (11, 0, 0)))
                .expect("the early-close eve answers"),
            "the former carried eve trades its morning"
        );
        assert!(
            !calendar
                .is_open(syd((2010, 12, 24), (14, 10, 0)))
                .expect("the early-close eve answers"),
            "the sheet's 14:10 early close is end-exclusive"
        );
        assert!(
            !calendar
                .is_open(syd((2011, 4, 26), (11, 0, 0)))
                .expect("the closure answers"),
            "the sheet's Easter Tuesday closure deletes the day"
        );
    }
}

mod sgx_securities {
    use super::*;

    fn sgx() -> ExchangeCalendar {
        calendar_for_exchange(Exchange::SgxSecurities)
    }

    fn sgt(date: (i16, i8, i8), time: (u32, u32, u32)) -> jiff::Timestamp {
        local_opt(&SINGAPORE, date, time).expect("fixture must be an unambiguous Singapore instant")
    }

    #[test]
    fn a_representative_closure_answers_in_each_published_year() {
        let calendar = sgx();
        for date in [(2025, 1, 29), (2026, 6, 1), (2027, 1, 1)] {
            assert_closure(calendar, date, "sgx_securities");
        }
        // The 2026 Vesak closure is MOM's own Sunday substitution moved to
        // its Monday; the Sunday itself is closed by the normal week and
        // ships no row.
        assert_eq!(
            calendar.holiday_on(day(2026, 5, 31)).map(Holiday::kind),
            None
        );
        assert!(
            !calendar
                .is_open(sgt((2026, 6, 1), (10, 0, 0)))
                .expect("covered")
        );
        // Hari Raya Puasa 2026 falls on a Saturday: MOM prints no
        // substitution, so no row and no weekday answer changes.
        assert_eq!(
            calendar.holiday_on(day(2026, 3, 21)).map(Holiday::kind),
            None
        );
    }

    #[test]
    fn the_2027_schedule_distinguishes_closures_half_days_and_ordinary_days() {
        let calendar = sgx();
        let closed_dates = [
            (2027, 1, 1),
            (2027, 2, 8),
            (2027, 3, 10),
            (2027, 3, 26),
            (2027, 5, 17),
            (2027, 5, 20),
            (2027, 8, 9),
            (2027, 10, 28),
        ];
        for date in closed_dates {
            assert_closure(calendar, date, "sgx_securities");
        }
        for date in [(2027, 2, 5), (2027, 12, 24), (2027, 12, 31)] {
            assert!(matches!(
                calendar
                    .holiday_on(day(date.0, date.1, date.2))
                    .map(Holiday::kind),
                Some(HolidayKind::ReplacementBlocks(_))
            ));
            assert_eq!(calendar.is_open(sgt(date, (12, 2, 0))), Ok(false));
            assert_eq!(
                calendar.is_accepting_orders(sgt(date, (12, 2, 0))),
                Ok(true)
            );
            assert_eq!(
                calendar.is_open(before(&SINGAPORE, date, (12, 16, 0))),
                Ok(true)
            );
            assert_eq!(calendar.is_open(sgt(date, (12, 16, 0))), Ok(false));
        }
        for date in [(2027, 5, 3), (2027, 12, 27)] {
            assert!(calendar.holiday_on(day(date.0, date.1, date.2)).is_none());
            assert_eq!(calendar.is_open(sgt(date, (14, 0, 0))), Ok(true));
        }
    }

    #[test]
    fn the_half_days_restate_the_operators_printed_grid() {
        let calendar = sgx();
        let d = day(2026, 2, 16);
        let Some(HolidayKind::ReplacementBlocks(blocks)) =
            calendar.holiday_on(d).map(Holiday::kind)
        else {
            panic!("2026-02-16 must ship a replacement block set");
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
            vec![
                (
                    exchange_hours::ExceptionBlockKind::OrderEntry,
                    0,
                    30_600,
                    32_280
                ),
                (
                    exchange_hours::ExceptionBlockKind::Extended,
                    0,
                    32_280,
                    32_400
                ),
                (
                    exchange_hours::ExceptionBlockKind::Regular,
                    0,
                    32_400,
                    43_200
                ),
                (
                    exchange_hours::ExceptionBlockKind::OrderEntry,
                    0,
                    43_200,
                    43_440
                ),
                (
                    exchange_hours::ExceptionBlockKind::Extended,
                    0,
                    43_440,
                    44_160
                ),
            ],
            "the blocks are the operator's half-day column, phase for phase"
        );
        // The morning trades ...
        assert!(
            calendar
                .is_open(sgt((2026, 2, 16), (9, 30, 0)))
                .expect("covered")
        );
        assert!(
            calendar
                .is_open(sgt((2026, 2, 16), (11, 0, 0)))
                .expect("covered")
        );
        // ... the Pre-Close queue stays out of `is_open` ...
        assert!(
            !calendar
                .is_open(sgt((2026, 2, 16), (12, 2, 0)))
                .expect("covered")
        );
        // ... the closing Non-Cancel and Trade at Close print to the printed
        // 12:16 close, end-exclusive ...
        assert!(
            calendar
                .is_open(sgt((2026, 2, 16), (12, 5, 0)))
                .expect("covered")
        );
        assert!(
            calendar
                .is_open(sgt((2026, 2, 16), (12, 10, 0)))
                .expect("covered")
        );
        assert!(
            calendar
                .is_open(before(&SINGAPORE, (2026, 2, 16), (12, 16, 0)))
                .expect("covered")
        );
        assert!(
            !calendar
                .is_open(sgt((2026, 2, 16), (12, 16, 0)))
                .expect("covered")
        );
        // ... the trade date still resolves to the half day itself ...
        assert_eq!(
            calendar
                .trade_date(sgt((2026, 2, 16), (11, 0, 0)))
                .expect("covered"),
            Some(d)
        );
        // ... and the afternoon is gone.
        assert!(
            !calendar
                .is_open(sgt((2026, 2, 16), (14, 0, 0)))
                .expect("covered")
        );
        assert!(
            !calendar
                .is_open(sgt((2026, 2, 16), (17, 10, 0)))
                .expect("covered")
        );
    }

    #[test]
    fn an_ordinary_weekday_answers_with_its_lunch_gap_and_end_exclusive_close() {
        let calendar = sgx();
        assert_eq!(calendar.holiday_on(day(2025, 7, 15)), None);
        assert!(
            calendar
                .is_open(sgt((2025, 7, 15), (10, 0, 0)))
                .expect("covered")
        );
        assert!(
            !calendar
                .is_open(sgt((2025, 7, 15), (12, 30, 0)))
                .expect("covered")
        );
        assert!(
            calendar
                .is_open(sgt((2025, 7, 15), (14, 0, 0)))
                .expect("covered")
        );
        // The envelope's last tradeable instant is the 17:16 Trade-at-Close
        // end; closes are end-exclusive.
        assert!(
            calendar
                .is_open(sgt((2025, 7, 15), (17, 10, 0)))
                .expect("covered")
        );
        assert!(
            calendar
                .is_open(before(&SINGAPORE, (2025, 7, 15), (17, 16, 0)))
                .expect("covered")
        );
        assert!(
            !calendar
                .is_open(sgt((2025, 7, 15), (17, 16, 0)))
                .expect("covered")
        );
    }

    #[test]
    fn the_window_refuses_past_the_operators_published_horizon() {
        let calendar = sgx();
        let coverage = calendar.holiday_coverage().expect("sgx ships a table");
        assert_eq!(coverage.first(), day(2014, 1, 1));
        assert_eq!(coverage.last(), day(2027, 12, 31));
        assert!(matches!(
            calendar
                .is_open(sgt((2009, 12, 31), (10, 0, 0)))
                .map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::BeforeSupportFloor { .. })
        ));
        // The 2020-2024 capture gap sits between two audited windows, so the
        // charter's bridged residual (#296) answers the session question from
        // the sourced normal week while the holiday layer stays honestly
        // absent: no row, no audited normal, and the metadata reports the
        // span as `HolidayWindowsBridged` — never a fabricated closure.
        let gap = sgt((2022, 6, 8), (10, 0, 0));
        assert_eq!(
            calendar.is_open(gap),
            Ok(true),
            "the bridged span answers its normal-week session state"
        );
        assert_eq!(calendar.holiday_on(day(2022, 6, 8)), None);
        assert!(matches!(
            calendar
                .coverage()
                .gaps()
                .find(|gap| gap.range().contains(day(2022, 6, 8))),
            Some(gap) if gap.reason() == CoverageGapReason::HolidayWindowsBridged
        ));
        // The one 2020 date the 2019 sheet prints answers as a row, and the
        // session queries answer with it: the market is closed all day.
        assert_eq!(
            calendar.holiday_on(day(2020, 1, 1)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        assert!(
            !calendar
                .is_open(sgt((2020, 1, 1), (10, 0, 0)))
                .expect("the date is inside an audited window")
        );
        assert_eq!(calendar.is_open(sgt((2027, 1, 1), (10, 0, 0))), Ok(false));
        // The next weekday remains outside the audited window.
        let outside = sgt((2028, 1, 3), (10, 0, 0));
        assert!(matches!(
            calendar.is_open(outside).map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::OutsideCoveredRange { .. })
        ));
        assert!(
            calendar
                .without_holidays()
                .is_open(outside)
                .expect("a detached snapshot claims no coverage")
        );
        assert_eq!(calendar.without_holidays().holiday_coverage(), None);
    }

    #[test]
    fn every_shipped_row_matches_the_sheets_per_year() {
        let rows = rows_per_year(sgx());
        assert_eq!(
            rows.len(),
            106,
            "63 pre-2025 closures and seven half days, then 27 closures and nine half days"
        );
        // 2014-2020, read off the operator's own sheets per year.
        assert_eq!(tally(&rows, 2014), (9, 0, 0), "2014");
        assert_eq!(
            tally(&rows, 2015),
            (13, 0, 0),
            "2015: SG50 and Polling Day included"
        );
        assert_eq!(
            tally(&rows, 2016),
            (9, 0, 0),
            "2016: three Sunday substitutions keyed by the operator's own *"
        );
        assert_eq!(
            tally(&rows, 2017),
            (10, 0, 1),
            "2017: the CNY-eve half day the sheet's # names"
        );
        assert_eq!(tally(&rows, 2018), (10, 0, 3), "2018");
        assert_eq!(tally(&rows, 2019), (11, 0, 3), "2019");
        assert_eq!(
            tally(&rows, 2020),
            (1, 0, 0),
            "2020: only the one date the 2019 sheet's 2020 table prints"
        );
        assert_eq!(
            tally(&rows, 2025),
            (9, 0, 3),
            "2025: nine closures, three half days"
        );
        assert_eq!(
            tally(&rows, 2026),
            (10, 0, 3),
            "2026: ten closures (three Sunday substitutions), three half days"
        );
        assert_eq!(
            tally(&rows, 2027),
            (8, 0, 3),
            "2027: eight closures, three half days"
        );
        // The half days are the seven pre-2025 # markers and the nine
        // 2025-2027 sheet dates. All use replacement blocks.
        for (date, kind, instant) in &rows {
            assert_eq!(*instant, None, "{date:?}");
            if kind == "replacement" {
                assert!(
                    matches!(
                        date,
                        (2017, 1, 27)
                            | (2018, 2, 15)
                            | (2018 | 2019 | 2025 | 2026 | 2027, 12, 24 | 31)
                            | (2019, 2, 4)
                            | (2025, 1, 28)
                            | (2026, 2, 16)
                            | (2027, 2, 5)
                    ),
                    "the half days are exactly the sheets' own: {date:?}"
                );
            }
        }
    }

    /// The 2017-2019 half days restate the grid the operator's own page
    /// prints — Trading 09:00-12:30, Pre-Close 12:30-12:34, Non-Cancel to
    /// the printed 12:36 close — not the current 12:00/12:16 grid.
    #[test]
    fn the_pre_2025_half_days_restate_the_printed_1236_grid() {
        let calendar = sgx();
        for date in [(2017, 1, 27), (2018, 12, 24), (2019, 12, 31)] {
            let kind = calendar
                .holiday_on(day(date.0, date.1, date.2))
                .map(Holiday::kind);
            let Some(HolidayKind::ReplacementBlocks(blocks)) = kind else {
                panic!("{date:?} must ship a replacement block set, got {kind:?}");
            };
            let shapes = blocks
                .iter()
                .map(|block| (block.kind(), block.open_ssm(), block.close_ssm()))
                .collect::<Vec<_>>();
            assert_eq!(
                shapes,
                vec![
                    (
                        exchange_hours::ExceptionBlockKind::OrderEntry,
                        30_600,
                        32_280
                    ),
                    (exchange_hours::ExceptionBlockKind::Extended, 32_280, 32_400),
                    (exchange_hours::ExceptionBlockKind::Regular, 32_400, 45_000),
                    (
                        exchange_hours::ExceptionBlockKind::OrderEntry,
                        45_000,
                        45_240
                    ),
                    (exchange_hours::ExceptionBlockKind::Extended, 45_240, 45_360),
                ],
                "{date:?} must restate the printed 09:00-12:30 / 12:36 grid"
            );
        }
    }

    /// The pre-2025 rows answer through the identity-backed surface: the
    /// normal week is sourced from 2011-08-01, so 2014-2019 dates are above
    /// the horizon and the holiday rows close them outright. 2015-08-07 is
    /// the operator's own SG50 one-off, 2019-10-28 its own Deepavali
    /// substitution Monday and 2017-01-27 its printed half day.
    #[test]
    fn the_pre_2025_rows_answer_the_session_queries() {
        let calendar = sgx();
        for date in [(2015, 8, 7), (2019, 10, 28), (2014, 10, 6)] {
            assert_eq!(
                calendar
                    .holiday_on(day(date.0, date.1, date.2))
                    .map(Holiday::kind),
                Some(HolidayKind::Closed),
                "{date:?}"
            );
            assert!(
                !calendar
                    .is_open(sgt(date, (10, 0, 0)))
                    .expect("the date is inside an audited window"),
                "{date:?} is a sourced closure"
            );
        }
        // The half day trades its printed grid: open at 09:30, order-entry
        // only in the 12:30 Pre-Close, tradeable through the 12:35:45
        // Non-Cancel, closed at the end-exclusive 12:36.
        let half = (2017, 1, 27);
        assert!(
            calendar.is_open(sgt(half, (9, 30, 0))).expect("covered"),
            "the half day's trading session is open"
        );
        assert!(
            !calendar.is_open(sgt(half, (12, 32, 0))).expect("covered"),
            "the Pre-Close queue stays out of is_open"
        );
        assert!(
            calendar.is_open(sgt(half, (12, 35, 45))).expect("covered"),
            "the closing Non-Cancel prints"
        );
        assert!(
            !calendar.is_open(sgt(half, (12, 36, 0))).expect("covered"),
            "the printed 12:36 close is end-exclusive"
        );
    }
}

mod lse {
    use super::*;

    fn lse() -> ExchangeCalendar {
        calendar_for_exchange(Exchange::Lse)
    }

    fn london(date: (i16, i8, i8), time: (u32, u32, u32)) -> jiff::Timestamp {
        local_opt(&LONDON, date, time).expect("fixture must be an unambiguous London instant")
    }

    #[test]
    fn closures_per_year_match_the_operators_printed_table() {
        let calendar = lse();
        // Every `NON-trading day.` row of the operator's business-days table,
        // per year: 2025-12-25/26 and the whole 2026 and 2027 sets are printed
        // by the 2025-12-18 capture; the whole 2028 set and 2029-01-01 are
        // printed by the 2026-06-17 capture (2028-01-03 also by the
        // 2025-12-18 capture) and re-read byte-identically from the live API
        // on 2026-10-13.
        let closed = [
            (2025, 12, 25),
            (2025, 12, 26),
            (2026, 1, 1),
            (2026, 4, 3),
            (2026, 4, 6),
            (2026, 5, 4),
            (2026, 5, 25),
            (2026, 8, 31),
            (2026, 12, 25),
            (2026, 12, 28),
            (2027, 1, 1),
            (2027, 3, 26),
            (2027, 3, 29),
            (2027, 5, 3),
            (2027, 5, 31),
            (2027, 8, 30),
            (2027, 12, 27),
            (2027, 12, 28),
            (2028, 1, 3),
            (2028, 4, 14),
            (2028, 4, 17),
            (2028, 5, 1),
            (2028, 5, 29),
            (2028, 8, 28),
            (2028, 12, 25),
            (2028, 12, 26),
            (2029, 1, 1),
        ];
        for date in closed {
            assert_closed(calendar, date, "lse", &london);
        }
        // 2025-01-01, printed by the 2024-02-07 capture: with the second
        // audited window reaching back over 2024, its derivation reads the
        // covered 2024-12-31 and answers end to end (the special behind-window
        // refusal the single-window tables show no longer applies).
        assert_eq!(
            calendar.holiday_on(day(2025, 1, 1)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        assert!(
            calendar
                .is_closed_trade_date(day(2025, 1, 1), SessionKind::Both)
                .expect("the derivation reads covered 2024-12-31"),
            "lse 2025-01-01 has no session in either phase"
        );
        assert!(
            !calendar
                .is_open(london((2025, 1, 1), (11, 0, 0)))
                .expect("covered")
        );
    }

    #[test]
    fn the_pre_2025_eras_answer_through_the_identity_backed_surface() {
        let calendar = lse();
        // One representative closure per pre-2025 audited year, each the
        // operator's own printed row: the 2010 substitute Christmas pair, the
        // 2011 Royal Wedding, the 2012 Diamond Jubilee, the 2013-2014 spring
        // bank holidays, the 2015-2019 lseg.com generations (the 2015
        // substitute Boxing Day, 2016's Summer, 2017's Spring, 2018's Spring,
        // 2019's Spring), 2020's moved VE-Day May holiday and substitute
        // Boxing Day, the 2021 Christmas substitute, 2022's Platinum Jubilee,
        // 2023's Coronation and 2024's Good Friday.
        let closed = [
            (2010, 12, 28),
            (2011, 4, 29),
            (2012, 6, 5),
            (2013, 5, 27),
            (2014, 8, 25),
            (2015, 12, 28),
            (2016, 8, 29),
            (2017, 5, 29),
            (2018, 5, 28),
            (2019, 5, 27),
            (2020, 5, 8),
            (2020, 12, 28),
            (2021, 12, 27),
            (2022, 6, 3),
            (2023, 5, 8),
            (2024, 3, 29),
        ];
        for date in closed {
            assert_closure(calendar, date, "lse");
            assert!(
                !calendar.is_open(london(date, (12, 0, 0))).expect("covered"),
                "lse {date:?} is shut midday"
            );
        }
        // The first row of the first window answers end to end: the engine's
        // behind-derivation reads 2009-12-31 and the support floor carries the
        // baseline, so the closure resolves through the full surface.
        assert_eq!(
            calendar.holiday_on(day(2010, 1, 1)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        assert!(
            calendar
                .is_closed_trade_date(day(2010, 1, 1), SessionKind::Both)
                .expect("the floor carries the baseline behind the first row"),
            "lse 2010-01-01 has no session in either phase"
        );
        assert!(
            !calendar
                .is_open(london((2010, 1, 1), (12, 0, 0)))
                .expect("covered")
        );
        // The last row of the first window answers end to end: its derivation
        // reads 2014-12-31, inside the window.
        assert_closure(calendar, (2015, 1, 1), "lse");
        assert!(
            !calendar
                .is_open(london((2015, 1, 1), (12, 0, 0)))
                .expect("covered")
        );
    }

    #[test]
    fn the_pre_2025_half_days_close_at_the_printed_1230_london_time() {
        let calendar = lse();
        // 2012's Christmas Eve (page-level sentence), 2011's printed Friday
        // 23 December, 2017's printed Friday 22 December (the lseg.com
        // generation) and 2022's printed Friday 30 December: every pre-2025
        // half-day shape, each closing at the operator's 12:30 instant,
        // end-exclusive.
        for date in [
            (2011, 12, 23),
            (2012, 12, 24),
            (2017, 12, 22),
            (2022, 12, 30),
            (2024, 12, 24),
        ] {
            assert_eq!(
                calendar
                    .holiday_on(day(date.0, date.1, date.2))
                    .map(Holiday::kind),
                Some(HolidayKind::EarlyClose { close_ssm: 45_000 }),
                "lse {date:?} carries the printed 12:30 half-day close"
            );
            assert!(
                calendar
                    .is_open(london(date, (12, 29, 59)))
                    .expect("covered"),
                "lse {date:?} still trades at 12:29:59"
            );
            assert!(
                !calendar
                    .is_open(london(date, (12, 30, 0)))
                    .expect("covered"),
                "lse {date:?} is closed at the 12:30 close (end-exclusive)"
            );
            assert!(
                !calendar.is_open(london(date, (14, 0, 0))).expect("covered"),
                "lse {date:?} has no afternoon session"
            );
            assert!(
                calendar.is_open(london(date, (9, 0, 0))).expect("covered"),
                "lse {date:?} trades the morning"
            );
        }
    }

    #[test]
    fn the_former_capture_gaps_answer_from_the_lseg_channel() {
        let calendar = lse();
        // 2015-01-02..2019-12-31 and 2020-01-01..2020-08-30 once survived in
        // no operator capture (#218) and the queries refused; the operator
        // group's own Business days page on lseg.com — reached through the
        // operator's own 2015 announcement pointer — is captured continuously
        // through both spans, so they now answer exactly as printed. A
        // former-gap weekday with no row is audited normal, the former-gap
        // half day carries its printed instant, and the moved 2020 VE-Day May
        // holiday closes.
        for date in [(2016, 6, 13), (2020, 3, 30), (2020, 8, 28)] {
            assert_eq!(
                calendar.holiday_on(day(date.0, date.1, date.2)),
                None,
                "lse {date:?} is inside the former gap, carries no row and is audited normal"
            );
            assert!(
                calendar.is_open(london(date, (12, 0, 0))).expect("covered"),
                "lse {date:?}: the former gap answers, it does not refuse"
            );
        }
        // 2018-12-24 sat in the refused span and now carries the printed half
        // day: open at noon, shut from the 12:30 close (end-exclusive).
        assert_eq!(
            calendar.holiday_on(day(2018, 12, 24)).map(Holiday::kind),
            Some(HolidayKind::EarlyClose { close_ssm: 45_000 })
        );
        assert!(
            calendar
                .is_open(london((2018, 12, 24), (12, 0, 0)))
                .expect("covered")
        );
        assert!(
            !calendar
                .is_open(london((2018, 12, 24), (12, 30, 0)))
                .expect("covered")
        );
        // The 2020 Early May holiday moved to Friday 8 May for the VE Day
        // anniversary, printed as such by the 2019-06-14 capture, and Monday
        // 2020-05-04 is audited normal.
        assert_closure(calendar, (2020, 5, 8), "lse");
        assert_eq!(calendar.holiday_on(day(2020, 5, 4)), None);
        // The second window no longer opens on its own first row: 2020-08-31
        // sits inside one continuous window and its session probes derive
        // end to end.
        assert_eq!(
            calendar.holiday_on(day(2020, 8, 31)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        assert!(
            !calendar
                .is_open(london((2020, 8, 31), (12, 0, 0)))
                .expect("the former gap is covered"),
            "lse 2020-08-31 is the Summer Bank Holiday and derives through the covered 2020-08-28"
        );
        assert!(
            calendar
                .is_closed_trade_date(day(2020, 8, 31), SessionKind::Both)
                .expect("the former gap is covered")
        );
        assert!(
            calendar
                .is_open(london((2020, 9, 1), (12, 0, 0)))
                .expect("covered"),
            "lse 2020-09-01 answers"
        );
    }

    #[test]
    fn the_2025_half_days_keep_their_encoded_close() {
        let calendar = lse();
        for date in [(2025, 12, 24), (2025, 12, 31)] {
            assert_eq!(
                calendar
                    .holiday_on(day(date.0, date.1, date.2))
                    .map(Holiday::kind),
                Some(HolidayKind::EarlyClose { close_ssm: 45_000 }),
                "lse {date:?} carries the printed 12:30 half-day close"
            );
            assert!(
                calendar
                    .is_open(london(date, (12, 29, 59)))
                    .expect("covered"),
                "lse {date:?} still trades at 12:29:59"
            );
            assert!(
                !calendar
                    .is_open(london(date, (12, 30, 0)))
                    .expect("covered"),
                "lse {date:?} is closed at the 12:30 close (end-exclusive)"
            );
            // No afternoon session survives the half-day close, and the
            // morning runs normally.
            assert!(
                !calendar.is_open(london(date, (14, 0, 0))).expect("covered"),
                "lse {date:?} has no afternoon session"
            );
            assert!(
                calendar.is_open(london(date, (9, 0, 0))).expect("covered"),
                "lse {date:?} trades the morning"
            );
        }
    }

    #[test]
    fn the_2015_half_days_include_closing_price_publication_and_crossing() {
        let calendar = lse();
        for date in [(2015, 12, 24), (2015, 12, 31)] {
            let trade_date = day(date.0, date.1, date.2);
            let holiday = calendar.holiday_on(trade_date).unwrap();
            assert!(matches!(holiday.kind(), HolidayKind::ReplacementBlocks(_)));
            assert_eq!(holiday.document_id(), "LSE-MIT-PARAMETERS-2015-07");

            for time in [(7, 49, 59), (12, 40, 0)] {
                assert!(!calendar.is_accepting_orders(london(date, time)).unwrap());
            }
            for time in [(7, 50, 0), (12, 30, 0), (12, 35, 30)] {
                let instant = london(date, time);
                assert!(calendar.is_order_entry_only(instant).unwrap());
                assert!(!calendar.is_open(instant).unwrap());
                assert_eq!(calendar.trade_date(instant).unwrap(), Some(trade_date));
            }
            for time in [
                (8, 0, 0),
                (12, 35, 0),
                (12, 35, 29),
                (12, 35, 31),
                (12, 39, 59),
            ] {
                assert!(calendar.is_open_extended(london(date, time)).unwrap());
            }
            for time in [(8, 0, 30), (12, 0, 0), (12, 29, 59)] {
                assert!(calendar.is_open_regular(london(date, time)).unwrap());
            }
        }
    }

    #[test]
    fn the_published_future_half_days_include_the_closing_call_and_crossing() {
        let calendar = lse();
        for date in [
            (2026, 12, 24),
            (2026, 12, 31),
            (2027, 12, 24),
            (2027, 12, 31),
            (2028, 12, 22),
            (2028, 12, 29),
        ] {
            let trade_date = day(date.0, date.1, date.2);
            assert!(matches!(
                calendar.holiday_on(trade_date).map(Holiday::kind),
                Some(HolidayKind::ReplacementBlocks(_))
            ));
            assert!(
                !calendar
                    .is_accepting_orders(london(date, (5, 5, 0)))
                    .unwrap()
            );
            assert!(
                !calendar
                    .is_accepting_orders(london(date, (7, 49, 59)))
                    .unwrap()
            );
            for time in [(7, 50, 0), (7, 59, 59), (12, 30, 0), (12, 34, 59)] {
                let instant = london(date, time);
                assert!(calendar.is_order_entry_only(instant).unwrap());
                assert!(!calendar.is_open(instant).unwrap());
            }
            for time in [(8, 0, 0), (12, 35, 0), (12, 35, 30), (12, 39, 59)] {
                let instant = london(date, time);
                assert!(calendar.is_open_extended(instant).unwrap());
                assert_eq!(calendar.trade_date(instant).unwrap(), Some(trade_date));
            }
            for time in [(8, 0, 30), (12, 0, 0), (12, 29, 59)] {
                assert!(calendar.is_open_regular(london(date, time)).unwrap());
            }
            for time in [(12, 40, 0), (13, 0, 0)] {
                let instant = london(date, time);
                assert!(!calendar.is_open(instant).unwrap());
                assert!(!calendar.is_accepting_orders(instant).unwrap());
            }
        }
    }

    #[test]
    fn public_operator_table_mirror_closes_the_five_2025_dates() {
        let calendar = lse();
        // Read independently from the operator table screenshot on PDF page 14.
        for date in [
            (2025, 4, 18),
            (2025, 4, 21),
            (2025, 5, 5),
            (2025, 5, 26),
            (2025, 8, 25),
        ] {
            let holiday = calendar.holiday_on(day(date.0, date.1, date.2)).unwrap();
            assert_eq!(holiday.kind(), HolidayKind::Closed);
            assert_eq!(holiday.document_id(), "LSE-BUSDAYS-2025-PUBLIC-MIRROR");
            assert_closure(calendar, date, "lse");
            assert_eq!(
                calendar.is_closed_trade_date(day(date.0, date.1, date.2), SessionKind::Both),
                Ok(true)
            );
        }
    }

    #[test]
    fn an_ordinary_weekday_answers_with_the_end_exclusive_close() {
        let calendar = lse();
        // Wednesday 2026-06-10: inside the window, no row, the normal SETS
        // envelope.
        assert_eq!(calendar.holiday_on(day(2026, 6, 10)), None);
        assert!(
            calendar
                .is_open(london((2026, 6, 10), (12, 0, 0)))
                .expect("covered")
        );
        // The closing-uncross envelope runs to the 16:40 CPX end, end-exclusive.
        assert!(
            calendar
                .is_open(before(&LONDON, (2026, 6, 10), (16, 40, 0)))
                .expect("covered")
        );
        assert!(
            !calendar
                .is_open(london((2026, 6, 10), (16, 40, 0)))
                .expect("covered")
        );
    }

    #[test]
    fn the_window_bounds_and_the_pre_floor_refusal() {
        let calendar = lse();
        let coverage = calendar.holiday_coverage().expect("lse ships a table");
        assert_eq!(coverage.first(), day(2010, 1, 1));
        assert_eq!(coverage.last(), day(2029, 1, 1));
        // A covered date with no row answers None (audited normal) and a date
        // past the live table's print has no answer at all.
        assert_eq!(calendar.holiday_on(day(2017, 6, 13)), None);
        assert_eq!(calendar.holiday_on(day(2028, 6, 13)), None);
        // The extension's endpoints answer: 2028-01-03 (the 2025-12-18
        // capture's own final row) closes, and 2029-01-01 — the last date the
        // rolling table prints — is the audited window's final day.
        assert_eq!(
            calendar.holiday_on(day(2028, 1, 3)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        assert_eq!(
            calendar.holiday_on(day(2029, 1, 1)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        // Before the support floor.
        assert!(matches!(
            calendar
                .is_open(london((2009, 12, 31), (12, 0, 0)))
                .map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::BeforeSupportFloor { .. })
        ));
        // Past the audited window: 2029-01-02 is one day past the rolling
        // table's last print, so the identity refuses rather than answering
        // from an unaudited normal week. The detached snapshot still answers
        // the pure normal week.
        let outside = london((2029, 1, 2), (12, 0, 0));
        assert!(matches!(
            calendar.is_open(outside).map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::OutsideCoveredRange { .. })
        ));
        assert!(
            calendar
                .without_holidays()
                .is_open(outside)
                .expect("a detached snapshot claims no coverage")
        );
        assert_eq!(calendar.without_holidays().holiday_coverage(), None);
    }

    #[test]
    fn shortened_days_excluded_from_the_noon_auction_refuse_unknown_phases() {
        let calendar = lse();
        for (year, christmas, new_year) in [
            (2016, 23, 30),
            (2017, 22, 29),
            (2018, 24, 31),
            (2019, 24, 31),
        ] {
            for december_day in [christmas, new_year] {
                let date = (year, 12, december_day);
                let trade_date = day(year, 12, december_day);
                assert_eq!(
                    calendar.holiday_on(trade_date).map(Holiday::kind),
                    Some(HolidayKind::Unsourced)
                );
                assert!(matches!(
                    calendar.is_open(london(date, (12, 1, 0))).map_err(|error| error.kind()),
                    Err(CalendarQueryErrorKind::UnresolvedGap { date, .. }) if date == trade_date
                ));
            }
        }
    }

    #[test]
    fn every_shipped_row_matches_the_sheet_per_year() {
        let rows = rows_per_year(lse());
        assert_eq!(
            rows.len(),
            195,
            "157 closures, 22 scalar half days, eight replacements and eight withheld dates"
        );
        let expected: [(i16, (usize, usize, usize, usize)); 20] = [
            (2010, (8, 2, 0, 0)),
            (2011, (9, 2, 0, 0)),
            (2012, (9, 2, 0, 0)),
            (2013, (8, 2, 0, 0)),
            (2014, (8, 2, 0, 0)),
            (2015, (8, 0, 2, 0)),
            (2016, (8, 0, 0, 2)),
            (2017, (8, 0, 0, 2)),
            (2018, (8, 0, 0, 2)),
            (2019, (8, 0, 0, 2)),
            (2020, (8, 2, 0, 0)),
            (2021, (8, 2, 0, 0)),
            (2022, (9, 2, 0, 0)),
            (2023, (9, 2, 0, 0)),
            (2024, (8, 2, 0, 0)),
            (2025, (8, 2, 0, 0)),
            (2026, (8, 0, 2, 0)),
            (2027, (8, 0, 2, 0)),
            (2028, (8, 0, 2, 0)),
            (2029, (1, 0, 0, 0)),
        ];
        for (year, tally) in expected {
            assert_eq!(census(&rows, year), tally, "{year} census");
        }
        // The half days are exactly the sheet's printed 12:30 dates — 24/31
        // December every year except 2011 (23/30), 2016 (23/30), 2017 (22/29)
        // and 2022 (23/30), 2023 (22/29) — each stating the printed
        // instant; flipping a row's date, kind or instant breaks the walk.
        for (date, kind, instant) in &rows {
            if kind == "early close" {
                assert_eq!(*instant, Some(45_000), "{date:?} prints 12:30");
                assert!(
                    matches!(date.1, 12) && matches!(date.2, 22 | 23 | 24 | 29 | 30 | 31),
                    "the half days are the sheet's December dates: {date:?}"
                );
            } else {
                assert_eq!(*instant, None, "{date:?} states no scalar instant");
            }
        }
        let half_days: Vec<(i16, i8, i8)> = rows
            .iter()
            .filter(|(_, kind, _)| {
                matches!(kind.as_str(), "early close" | "replacement" | "unsourced")
            })
            .map(|(date, _, _)| *date)
            .collect();
        assert_eq!(
            half_days,
            vec![
                (2010, 12, 24),
                (2010, 12, 31),
                (2011, 12, 23),
                (2011, 12, 30),
                (2012, 12, 24),
                (2012, 12, 31),
                (2013, 12, 24),
                (2013, 12, 31),
                (2014, 12, 24),
                (2014, 12, 31),
                (2015, 12, 24),
                (2015, 12, 31),
                (2016, 12, 23),
                (2016, 12, 30),
                (2017, 12, 22),
                (2017, 12, 29),
                (2018, 12, 24),
                (2018, 12, 31),
                (2019, 12, 24),
                (2019, 12, 31),
                (2020, 12, 24),
                (2020, 12, 31),
                (2021, 12, 24),
                (2021, 12, 31),
                (2022, 12, 23),
                (2022, 12, 30),
                (2023, 12, 22),
                (2023, 12, 29),
                (2024, 12, 24),
                (2024, 12, 31),
                (2025, 12, 24),
                (2025, 12, 31),
                (2026, 12, 24),
                (2026, 12, 31),
                (2027, 12, 24),
                (2027, 12, 31),
                (2028, 12, 22),
                (2028, 12, 29),
            ],
            "the sheet's half days, year by year"
        );
    }
}

mod euronext_paris {
    use super::*;

    fn paris() -> ExchangeCalendar {
        calendar_for_exchange(Exchange::EuronextParis)
    }

    fn paris_time(date: (i16, i8, i8), time: (u32, u32, u32)) -> jiff::Timestamp {
        local_opt(&PARIS, date, time).expect("fixture must be an unambiguous Paris instant")
    }

    #[test]
    fn closures_per_year_match_the_operators_printed_columns() {
        let calendar = paris();
        // Every Paris `Closed` cell: the operator's own per-year press
        // releases and notice for 2010-2012, the 2012 Info-Flash for 2013,
        // the cash-markets calendars of 2014-2021, the 2025 column of the
        // 2025-12-06 page capture and the 2026 column of the live page and
        // its INFO-FLASH and 2027 calendar.
        let closed = [
            (2011, 4, 22),
            (2011, 4, 25),
            (2011, 12, 26),
            (2012, 4, 6),
            (2012, 4, 9),
            (2012, 5, 1),
            (2012, 12, 25),
            (2012, 12, 26),
            (2013, 1, 1),
            (2013, 3, 29),
            (2013, 4, 1),
            (2013, 5, 1),
            (2015, 4, 3),
            (2016, 3, 25),
            (2017, 5, 1),
            (2018, 4, 2),
            (2019, 4, 19),
            (2020, 5, 1),
            (2021, 4, 2),
            (2022, 4, 15),
            (2023, 5, 1),
            (2024, 4, 1),
            (2025, 4, 18),
            (2025, 4, 21),
            (2025, 5, 1),
            (2025, 12, 25),
            (2025, 12, 26),
            (2026, 1, 1),
            (2026, 4, 3),
            (2026, 4, 6),
            (2026, 5, 1),
            (2026, 12, 25),
            (2027, 1, 1),
            (2027, 3, 26),
            (2027, 3, 29),
        ];
        for date in closed {
            assert_closed(calendar, date, "euronext_paris", &paris_time);
        }
        // The 2010 rows sit inside the span the 2026-10-05 no-changes
        // verification sourced from the floor, so the holiday rows and the
        // session questions agree: each printed closure deletes the day.
        for date in [(2010, 1, 1), (2010, 4, 2), (2010, 4, 5)] {
            assert_eq!(
                calendar
                    .holiday_on(day(date.0, date.1, date.2))
                    .map(Holiday::kind),
                Some(HolidayKind::Closed),
                "paris {date:?} carries the printed closure row"
            );
            assert!(
                calendar
                    .is_closed_trade_date(day(date.0, date.1, date.2), SessionKind::Both)
                    .expect("the floor-sourced era answers"),
                "the {date:?} session question answers the printed closure"
            );
            assert!(
                !calendar
                    .is_open(paris_time(date, (12, 0, 0)))
                    .expect("the {date:?} intraday question answers"),
                "the {date:?} intraday question answers closed"
            );
        }
        // 2025-01-01: its behind-derivation reads 2024-12-31, the appendix-
        // dated eve — a sourced early close since the 2024 end-of-year
        // appendix was recovered — so the session questions answer: the day
        // is shut all the way through.
        assert_eq!(
            calendar.holiday_on(day(2025, 1, 1)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        assert!(
            !calendar
                .is_open(paris_time((2025, 1, 1), (12, 0, 0)))
                .expect("the eve's instant is sourced"),
            "2025-01-01 is shut midday like its sourced eve"
        );
        // 2014-01-01: the behind-derivation reads 2013-12-31, inside the
        // recovered 2013 window (a sourced 14:00 half day), so the session
        // probes answer rather than refuse.
        assert_eq!(
            calendar.holiday_on(day(2014, 1, 1)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        assert!(
            !calendar
                .is_open(paris_time((2014, 1, 1), (12, 0, 0)))
                .expect("covered"),
            "2014-01-01 is shut midday"
        );
        // 2024-12-25 and 2024-12-26: the rows answer and their derivation
        // reads 2024-12-24, whose half-day instant the recovered appendix
        // states, so the session questions answer too.
        for date in [(2024, 12, 25), (2024, 12, 26)] {
            assert_eq!(
                calendar
                    .holiday_on(day(date.0, date.1, date.2))
                    .map(Holiday::kind),
                Some(HolidayKind::Closed),
                "paris {date:?} carries the printed closure row"
            );
            assert!(
                !calendar
                    .is_open(paris_time(date, (12, 0, 0)))
                    .expect("covered"),
                "paris {date:?} is shut midday"
            );
        }
    }

    #[test]
    fn the_pre_2025_eras_answer_through_the_identity_backed_surface() {
        let calendar = paris();
        // One printed closure per pre-2025 generation, every one the
        // operator's own calendar line or Paris cell, plus the recovered
        // 2011-2013 press releases, notice and Info-Flash (2010's rows sit
        // below the ledger horizon and are fenced in the closures test).
        for date in [
            (2011, 4, 22),
            (2012, 4, 9),
            (2013, 3, 29),
            (2014, 4, 18),
            (2015, 4, 3),
            (2016, 3, 25),
            (2017, 4, 14),
            (2018, 3, 30),
            (2019, 4, 19),
            (2020, 4, 10),
            (2021, 4, 2),
            (2022, 4, 18),
            (2023, 4, 7),
        ] {
            assert_closure(calendar, date, "euronext_paris");
            assert!(
                !calendar
                    .is_open(paris_time(date, (12, 0, 0)))
                    .expect("covered"),
                "paris {date:?} is shut midday"
            );
        }
        // 2015's New Year's Eve is the one full NYE closure the calendars
        // print (a closed-day list entry, not a half day).
        assert_eq!(
            calendar.holiday_on(day(2015, 12, 31)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        assert!(
            !calendar
                .is_open(paris_time((2015, 12, 31), (12, 0, 0)))
                .expect("covered")
        );
        // 2016 and 2017 print `close at the usual times` for their substitute
        // December Fridays: Paris trades a full day.
        for date in [(2016, 12, 23), (2017, 12, 22)] {
            assert_eq!(calendar.holiday_on(day(date.0, date.1, date.2)), None);
            assert!(
                calendar
                    .is_open(paris_time(date, (15, 0, 0)))
                    .expect("covered"),
                "paris {date:?} trades the afternoon of a usual-times Friday"
            );
        }
        // The 2022 and 2023 December substitutes are Dublin's: their Paris
        // cells read `Full Day Trading`, so Paris trades through them.
        for date in [
            (2022, 12, 23),
            (2022, 12, 30),
            (2023, 12, 22),
            (2023, 12, 29),
        ] {
            assert_eq!(
                calendar.holiday_on(day(date.0, date.1, date.2)),
                None,
                "paris {date:?}: another market's half day prints no Paris row"
            );
            assert!(
                calendar
                    .is_open(paris_time(date, (14, 30, 0)))
                    .expect("covered"),
                "paris {date:?} trades past 14:05 because it never closed early"
            );
        }
    }

    #[test]
    fn the_page_stated_pre_2025_half_days_close_at_1405_cet() {
        let calendar = paris();
        // 2014-2021's calendar pages state `all instruments closing by 14:05
        // CET` for the Amsterdam, Brussels, Lisbon and Paris cash markets:
        // the envelope close is 14:05, end-exclusive.
        for date in [
            (2014, 12, 24),
            (2014, 12, 31),
            (2015, 12, 24),
            (2018, 12, 24),
            (2018, 12, 31),
            (2019, 12, 24),
            (2019, 12, 31),
            (2020, 12, 24),
            (2020, 12, 31),
            (2021, 12, 24),
            (2021, 12, 31),
        ] {
            assert_eq!(
                calendar
                    .holiday_on(day(date.0, date.1, date.2))
                    .map(Holiday::kind),
                Some(HolidayKind::EarlyClose { close_ssm: 50_700 }),
                "paris {date:?} carries the page's 14:05 half day"
            );
            assert!(
                calendar
                    .is_open(paris_time(date, (14, 4, 59)))
                    .expect("covered"),
                "paris {date:?} still trades at 14:04:59"
            );
            assert!(
                !calendar
                    .is_open(paris_time(date, (14, 5, 0)))
                    .expect("covered"),
                "paris {date:?} is closed at the 14:05 close (end-exclusive)"
            );
            assert!(
                calendar
                    .is_open(paris_time(date, (10, 0, 0)))
                    .expect("covered"),
                "paris {date:?} trades the morning"
            );
        }
    }

    #[test]
    fn the_recovered_decade_eves_close_at_their_printed_instants() {
        let calendar = paris();
        // The 2010 appendix's Paris grid prints Trading to 13:55, a 14:00
        // closing uncross and TAL 14:00-14:05, so the envelope close is
        // 14:05 — the same shape the 2025 appendix prints. The horizon starts
        // on the 24th itself, so its row answers the eve's own instants; the
        // carried 23rd refuses when addressed to itself; the 31st's
        // behind-derivation reads 2010-12-30, above the horizon, so its
        // probes answer the 14:05 end-exclusive close.
        for date in [(2010, 12, 24), (2010, 12, 31)] {
            assert_eq!(
                calendar
                    .holiday_on(day(date.0, date.1, date.2))
                    .map(Holiday::kind),
                Some(HolidayKind::EarlyClose { close_ssm: 50_700 }),
                "paris {date:?} carries the 2010 appendix's 14:05 close"
            );
        }
        // The eve's own instants answer from its sourced row: the 14:05 close
        // is stated on 2010-12-24 itself, and no Paris session wraps. The
        // formerly carried 23rd answers too since the 2026-10-05 no-changes
        // verification sourced the legacy grid from the floor: it is an
        // ordinary Wednesday of the 17:40 envelope.
        assert!(
            calendar
                .is_open(paris_time((2010, 12, 23), (12, 0, 0)))
                .expect("the formerly carried day answers"),
            "paris answers 2010-12-23 from the floor-sourced legacy grid"
        );
        assert!(
            calendar
                .is_open(paris_time((2010, 12, 24), (14, 4, 59)))
                .expect("the eve's own sourced close answers"),
            "paris still trades at 14:04:59 on the sourced eve"
        );
        assert!(
            !calendar
                .is_open(paris_time((2010, 12, 24), (14, 5, 0)))
                .expect("the eve's own sourced close answers"),
            "paris is closed at the 14:05 close (end-exclusive)"
        );
        assert!(
            calendar
                .is_open(paris_time((2010, 12, 31), (14, 4, 59)))
                .expect("covered"),
            "paris still trades at 14:04:59 on the sourced eve"
        );
        assert!(
            !calendar
                .is_open(paris_time((2010, 12, 31), (14, 5, 0)))
                .expect("covered"),
            "paris is closed at the 14:05 close (end-exclusive)"
        );
        // The 2011 press release states `close at 5.35 pm CET` — the
        // closing-auction end, five minutes ahead of the 17:40 envelope end.
        for date in [(2011, 12, 23), (2011, 12, 30)] {
            assert_eq!(
                calendar
                    .holiday_on(day(date.0, date.1, date.2))
                    .map(Holiday::kind),
                Some(HolidayKind::EarlyClose { close_ssm: 63_300 }),
                "paris {date:?} carries the printed 17:35 close"
            );
            assert!(
                calendar
                    .is_open(paris_time(date, (17, 34, 59)))
                    .expect("covered"),
                "paris {date:?} still trades at 17:34:59"
            );
            assert!(
                !calendar
                    .is_open(paris_time(date, (17, 35, 0)))
                    .expect("covered"),
                "paris {date:?} is closed at the 17:35 close (end-exclusive)"
            );
        }
        // The 2012 notice and the 2013 Info-Flash state 14:00 (2013's page
        // restatement of 14:05 is held at the narrowest sourced value).
        for date in [
            (2012, 12, 24),
            (2012, 12, 31),
            (2013, 12, 24),
            (2013, 12, 31),
        ] {
            assert_eq!(
                calendar
                    .holiday_on(day(date.0, date.1, date.2))
                    .map(Holiday::kind),
                Some(HolidayKind::EarlyClose { close_ssm: 50_400 }),
                "paris {date:?} carries the stated 14:00 close"
            );
            assert!(
                calendar
                    .is_open(paris_time(date, (13, 59, 59)))
                    .expect("covered"),
                "paris {date:?} still trades at 13:59:59"
            );
            assert!(
                !calendar
                    .is_open(paris_time(date, (14, 0, 0)))
                    .expect("covered"),
                "paris {date:?} is closed at the 14:00 close (end-exclusive)"
            );
        }
    }

    #[test]
    fn the_2026_appendix_keeps_cash_opening_auction_and_trade_at_last_phases() {
        for exchange in [
            Exchange::EuronextParis,
            Exchange::EuronextAmsterdam,
            Exchange::EuronextBrussels,
            Exchange::EuronextLisbon,
        ] {
            let calendar = calendar_for_exchange(exchange);
            for civil_day in [24, 31] {
                let date = (2026, 12, civil_day);
                // The workbook publishes one CET grid. Lisbon's local times
                // are one hour earlier, so the absolute instants agree.
                let at = |hour, minute, second| paris_time(date, (hour, minute, second));
                assert!(
                    matches!(
                        calendar
                            .holiday_on(day(2026, 12, civil_day))
                            .map(Holiday::kind),
                        Some(HolidayKind::ReplacementBlocks(_))
                    ),
                    "{exchange:?} {date:?}"
                );
                assert_eq!(calendar.is_accepting_orders(at(7, 29, 59)), Ok(false));
                assert_eq!(calendar.is_order_entry_only(at(7, 30, 0)), Ok(true));
                assert_eq!(calendar.is_open_regular(at(9, 0, 0)), Ok(true));
                assert_eq!(calendar.is_open_regular(at(13, 54, 59)), Ok(true));
                assert_eq!(calendar.is_open_regular(at(13, 55, 0)), Ok(false));
                assert_eq!(calendar.is_open(at(13, 55, 0)), Ok(true));
                assert_eq!(calendar.is_open(at(14, 4, 59)), Ok(true));
                assert_eq!(calendar.is_open(at(14, 5, 0)), Ok(false));
            }
        }
    }

    #[test]
    fn the_2025_half_days_close_at_the_appendix_printed_1405_cet() {
        let calendar = paris();
        // The 2025 end-of-year appendix prints the Paris equity segments'
        // closing auction at 14:00 and TAL to 14:05 on 24 and 31 December, so
        // the envelope close is 14:05 CET, end-exclusive.
        for date in [(2025, 12, 24), (2025, 12, 31)] {
            assert_eq!(
                calendar
                    .holiday_on(day(date.0, date.1, date.2))
                    .map(Holiday::kind),
                Some(HolidayKind::EarlyClose { close_ssm: 50_700 }),
                "paris {date:?} carries the appendix's 14:05 close"
            );
            assert!(
                calendar
                    .is_open(paris_time(date, (14, 4, 59)))
                    .expect("covered"),
                "paris {date:?} still trades at 14:04:59"
            );
            assert!(
                !calendar
                    .is_open(paris_time(date, (14, 5, 0)))
                    .expect("covered"),
                "paris {date:?} is closed at the 14:05 close (end-exclusive)"
            );
            assert!(
                calendar
                    .is_open(paris_time(date, (9, 30, 0)))
                    .expect("covered"),
                "paris {date:?} trades the morning"
            );
        }
    }

    #[test]
    fn the_2027_half_days_are_announced_but_unstated() {
        let calendar = paris();
        // The 2027 table announces the eves and defers the hours to its appendix.
        for date in [(2027, 12, 24), (2027, 12, 31)] {
            assert_eq!(
                calendar
                    .holiday_on(day(date.0, date.1, date.2))
                    .map(Holiday::kind),
                Some(HolidayKind::Unsourced),
                "paris {date:?}: the half day is announced, its hours are not"
            );
            assert!(
                calendar
                    .is_open(paris_time(date, (12, 0, 0)))
                    .is_err_and(|error| matches!(
                        error.kind(),
                        CalendarQueryErrorKind::UnresolvedGap { .. }
                    )),
                "paris {date:?}: is_open must refuse rather than claim"
            );
            assert!(
                calendar
                    .is_closed_trade_date(day(date.0, date.1, date.2), SessionKind::Both)
                    .is_err_and(|error| matches!(
                        error.kind(),
                        CalendarQueryErrorKind::UnresolvedGap { .. }
                    )),
                "paris {date:?}: the trade-date closure question must refuse"
            );
        }
    }

    #[test]
    fn other_markets_rows_never_clip_paris() {
        let calendar = paris();
        // The "Wednesday before Easter" half day is Oslo-only, the Irish May
        // Bank Holiday is Dublin-only, and Ascension, Whit Monday, Ferragosto
        // and the substitutes print `Full Trading Day` for Paris: no row and
        // no clipped answer.
        for date in [
            (2025, 4, 16),
            (2025, 5, 5),
            (2025, 5, 29),
            (2025, 6, 9),
            (2025, 8, 15),
            (2026, 4, 1),
            (2026, 1, 2),
            (2026, 5, 4),
            (2026, 12, 28),
        ] {
            assert_eq!(
                calendar.holiday_on(day(date.0, date.1, date.2)),
                None,
                "{date:?} is not a Paris row"
            );
            assert!(
                calendar
                    .is_open(paris_time(date, (14, 0, 0)))
                    .expect("covered"),
                "{date:?}: Paris trades through another market's arrangement"
            );
        }
    }

    #[test]
    fn an_ordinary_weekday_answers_with_the_end_exclusive_close() {
        let calendar = paris();
        assert_eq!(calendar.holiday_on(day(2026, 6, 10)), None);
        assert!(
            calendar
                .is_open(paris_time((2026, 6, 10), (12, 0, 0)))
                .expect("covered")
        );
        // The envelope's last tradeable instant is the 17:40 Trading-at-Last
        // end; closes are end-exclusive.
        assert!(
            calendar
                .is_open(before(&PARIS, (2026, 6, 10), (17, 40, 0)))
                .expect("covered")
        );
        assert!(
            !calendar
                .is_open(paris_time((2026, 6, 10), (17, 40, 0)))
                .expect("covered")
        );
    }

    #[test]
    fn the_window_bounds_and_the_pre_floor_refusal() {
        let calendar = paris();
        let coverage = calendar.holiday_coverage().expect("paris ships a table");
        assert_eq!(coverage.first(), day(2010, 1, 1));
        assert_eq!(coverage.last(), day(2027, 12, 31));
        // 2010-01-01 is the window's first row and sits inside the span the
        // 2026-10-05 no-changes verification sourced from the floor: the
        // holiday row and the session probes agree that the day is closed.
        assert_eq!(
            calendar.holiday_on(day(2010, 1, 1)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        assert!(
            !calendar
                .is_open(paris_time((2010, 1, 1), (12, 0, 0)))
                .expect("the floor-sourced era answers"),
            "the printed New Year closure deletes the day"
        );
        // An ordinary day of the recovered 2012 window answers as audited
        // normal.
        assert_eq!(calendar.holiday_on(day(2012, 7, 2)), None);
        assert!(
            calendar
                .is_open(paris_time((2012, 7, 2), (12, 0, 0)))
                .expect("covered")
        );
        assert_eq!(
            calendar.holiday_on(day(2027, 1, 1)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        assert!(matches!(
            calendar
                .is_open(paris_time((2009, 12, 31), (12, 0, 0)))
                .map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::BeforeSupportFloor { .. })
        ));
        // 2027 publishes with the 06 November 2026 notice, so the year is
        // covered; the New Year closure deletes the day. The detached snapshot
        // still answers the pure normal week on the same date.
        let inside_2027 = paris_time((2027, 1, 4), (12, 0, 0));
        assert!(
            calendar
                .is_open(inside_2027)
                .expect("2027-01-04 is the covered Monday after the closure"),
            "the covered 2027 Monday answers from the normal week"
        );
        assert!(
            calendar
                .without_holidays()
                .is_open(inside_2027)
                .expect("a detached snapshot claims no coverage")
        );
        assert_eq!(calendar.without_holidays().holiday_coverage(), None);
    }

    #[test]
    fn every_shipped_row_matches_the_sheets_per_year() {
        let rows = rows_per_year(paris());
        assert_eq!(rows.len(), 113, "86 closures, 25 half days, two gaps");
        let expected: [(i16, (usize, usize, usize, usize)); 18] = [
            (2010, (3, 2, 0, 0)),
            (2011, (3, 2, 0, 0)),
            (2012, (5, 2, 0, 0)),
            (2013, (6, 2, 0, 0)),
            (2014, (6, 2, 0, 0)),
            (2015, (6, 1, 0, 0)),
            (2016, (4, 0, 0, 0)),
            (2017, (5, 0, 0, 0)),
            (2018, (6, 2, 0, 0)),
            (2019, (6, 2, 0, 0)),
            (2020, (5, 2, 0, 0)),
            (2021, (3, 2, 0, 0)),
            (2022, (3, 0, 0, 0)),
            (2023, (5, 0, 0, 0)),
            (2024, (6, 2, 0, 0)),
            (2025, (6, 2, 0, 0)),
            (2026, (5, 0, 2, 0)),
            (2027, (3, 0, 0, 2)),
        ];
        for (year, tally) in expected {
            assert_eq!(census(&rows, year), tally, "{year} census");
        }
        // The half days are exactly the eves the operator's own words give an
        // instant — the appendix-grid 14:05 eves of 2010 and 2024-2025, the
        // page-stated 14:05 eves of 2014-2021, the printed 17:35 eves of
        // 2011 and the 14:00 eves of 2012-2013 — and the gaps are the 2027
        // eves whose appendix instants are announced and unstated.
        for (date, kind, instant) in &rows {
            if kind == "early close" {
                let expected_instant = match *date {
                    (2010 | 2014 | 2015 | 2018 | 2019 | 2020 | 2021 | 2024 | 2025, 12, 24 | 31) => {
                        50_700
                    }
                    (2011, 12, 23 | 30) => 63_300,
                    (2012 | 2013, 12, 24 | 31) => 50_400,
                    other => panic!("unexpected early-close row {other:?}"),
                };
                assert_eq!(
                    *instant,
                    Some(expected_instant),
                    "{date:?} prints its instant"
                );
            } else if kind == "unsourced" {
                assert!(
                    matches!(date, (2027, 12, 24 | 31)),
                    "the gaps are exactly the announced-but-unstated eves: {date:?}"
                );
            } else {
                assert_eq!(*instant, None, "{date:?} states no scalar instant");
            }
        }
    }
}

mod tsx {
    use super::*;

    fn tsx() -> ExchangeCalendar {
        calendar_for_exchange(Exchange::Tsx)
    }

    fn toronto(date: (i16, i8, i8), time: (u32, u32, u32)) -> jiff::Timestamp {
        local_opt(&TORONTO, date, time).expect("fixture must be an unambiguous Toronto instant")
    }

    #[test]
    fn the_pre_2025_lists_answer_through_the_identity_backed_surface() {
        let calendar = tsx();
        // One printed entry per pre-2025 statement, each the operator's own
        // sentence: 2010-2013's per-holiday news releases and schedule tables,
        // 2011's year-end schedule on its Mondo Visione verbatim mirror,
        // 2013-2016's year-end schedules on the wires plus TMX Money's
        // complete-2014 page and the Calendar & Events page's 2015-2016
        // lists, 2017's two in-lieu days, 2018-2020's mid-year print, 2021's
        // double in-lieu December, and 2022-2023's lists.
        let closed = [
            (2010, 1, 1),
            (2010, 2, 15),
            (2010, 4, 2),
            (2010, 5, 24),
            (2010, 8, 2),
            (2010, 9, 6),
            (2010, 10, 11),
            (2010, 12, 27),
            (2010, 12, 28),
            (2011, 1, 3),
            (2011, 2, 21),
            (2011, 4, 22),
            (2011, 5, 23),
            (2011, 7, 1),
            (2011, 8, 1),
            (2011, 9, 5),
            (2011, 10, 10),
            (2011, 12, 26),
            (2011, 12, 27),
            (2012, 1, 2),
            (2012, 2, 20),
            (2012, 4, 6),
            (2012, 5, 21),
            (2012, 7, 2),
            (2012, 8, 6),
            (2012, 9, 3),
            (2012, 10, 8),
            (2012, 12, 25),
            (2012, 12, 26),
            (2013, 1, 1),
            (2013, 2, 18),
            (2013, 3, 29),
            (2013, 5, 20),
            (2013, 7, 1),
            (2013, 8, 5),
            (2013, 9, 2),
            (2013, 10, 14),
            (2013, 12, 25),
            (2013, 12, 26),
            (2014, 1, 1),
            (2014, 2, 17),
            (2014, 4, 18),
            (2014, 5, 19),
            (2014, 7, 1),
            (2014, 8, 4),
            (2014, 9, 1),
            (2014, 10, 13),
            (2014, 12, 25),
            (2014, 12, 26),
            (2015, 1, 1),
            (2015, 2, 16),
            (2015, 4, 3),
            (2015, 5, 18),
            (2015, 7, 1),
            (2015, 8, 3),
            (2015, 9, 7),
            (2015, 10, 12),
            (2015, 12, 25),
            (2015, 12, 28),
            (2016, 1, 1),
            (2016, 2, 15),
            (2016, 3, 25),
            (2016, 5, 23),
            (2016, 7, 1),
            (2016, 8, 1),
            (2016, 9, 5),
            (2016, 10, 10),
            (2016, 12, 26),
            (2016, 12, 27),
            (2017, 1, 2),
            (2017, 7, 3),
            (2018, 3, 30),
            (2019, 4, 19),
            (2020, 4, 10),
            (2020, 12, 28),
            (2021, 4, 2),
            (2021, 12, 27),
            (2022, 4, 15),
            (2022, 12, 27),
            (2023, 4, 7),
            (2024, 3, 29),
        ];
        for date in closed {
            assert_closure(calendar, date, "tsx");
            assert!(
                !calendar
                    .is_open(toronto(date, (12, 0, 0)))
                    .expect("covered"),
                "tsx {date:?} is shut midday"
            );
        }
        // 2022 and 2023 print no Christmas Eve line (24 December fell on a
        // weekend): the Tuesdays/Wednesdays after answer as ordinary trading
        // days.
        assert_eq!(
            calendar.holiday_on(day(2022, 12, 27)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        assert_eq!(
            calendar.holiday_on(day(2023, 12, 25)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
    }

    #[test]
    fn the_page_stated_pre_2025_eves_close_at_1300_toronto_time() {
        let calendar = tsx();
        // 2010 and 2012 print `Open until 1:00 p.m. (EST)` in the Holiday
        // (Operating) Schedule releases' TSX/TSXV tables; 2013, 2014 and
        // 2015 print the same row in the year-end schedules' wire mirrors
        // (2013 corroborated by the operator's trading notice 2013-037);
        // 2018-2020 print `Markets will close at 1:00 PM on December 24th,
        // <year>.`; 2021's January capture printed the same half day
        // `subject to Board Approval` and the 2022 state witnesses it
        // discharged; 2024's row was added to the list between the July and
        // December states.
        for date in [
            (2010, 12, 24),
            (2012, 12, 24),
            (2013, 12, 24),
            (2014, 12, 24),
            (2015, 12, 24),
            (2018, 12, 24),
            (2019, 12, 24),
            (2020, 12, 24),
            (2021, 12, 24),
            (2024, 12, 24),
        ] {
            assert_eq!(
                calendar
                    .holiday_on(day(date.0, date.1, date.2))
                    .map(Holiday::kind),
                Some(HolidayKind::EarlyClose { close_ssm: 46_800 }),
                "tsx {date:?} carries the printed 1:00 PM close"
            );
            assert!(
                calendar
                    .is_open(toronto(date, (12, 59, 59)))
                    .expect("covered"),
                "tsx {date:?} still trades at 12:59:59"
            );
            assert!(
                !calendar
                    .is_open(toronto(date, (13, 0, 0)))
                    .expect("covered"),
                "tsx {date:?} is closed at the 1:00 PM close (end-exclusive)"
            );
        }
    }

    #[test]
    fn closures_per_year_match_the_operators_printed_lists() {
        let calendar = tsx();
        // Every entry of the operator's "Canadian Holidays" lists: the 2025
        // and 2026 "Stock Markets Closed" sections of the live page.
        let closed = [
            (2025, 2, 17),
            (2025, 4, 18),
            (2025, 5, 19),
            (2025, 7, 1),
            (2025, 8, 4),
            (2025, 9, 1),
            (2025, 10, 13),
            (2025, 12, 25),
            (2025, 12, 26),
            (2026, 1, 1),
            (2026, 2, 16),
            (2026, 4, 3),
            (2026, 5, 18),
            (2026, 7, 1),
            (2026, 8, 3),
            (2026, 9, 7),
            (2026, 10, 12),
            (2026, 12, 25),
            (2026, 12, 28),
        ];
        for date in closed {
            assert_closed(calendar, date, "tsx", &toronto);
        }
        // 2025-01-01: the derivation behind it reads 2024-12-24, a resolved
        // early close inside the audited window, so it answers end to end.
        assert_eq!(
            calendar.holiday_on(day(2025, 1, 1)).map(Holiday::kind),
            Some(HolidayKind::Closed)
        );
        assert!(
            calendar
                .is_closed_trade_date(day(2025, 1, 1), SessionKind::Both)
                .expect("the derivation reads a covered 2024-12-24"),
            "tsx 2025-01-01 has no session in either phase"
        );
        assert!(
            !calendar
                .is_open(toronto((2025, 1, 1), (11, 0, 0)))
                .expect("covered")
        );
    }

    #[test]
    fn christmas_eve_closes_at_the_printed_1300_toronto_time() {
        let calendar = tsx();
        // The calendar's footnote: `* Closing at 1:00 PM (TSX/TSXV) and 1:30
        // (ALPHA/ALPHA X/DRK)`. This identity's scope is the TSX/TSXV close;
        // the 1:30 book-system half is outside it.
        for date in [(2024, 12, 24), (2025, 12, 24)] {
            assert_eq!(
                calendar
                    .holiday_on(day(date.0, date.1, date.2))
                    .map(Holiday::kind),
                Some(HolidayKind::EarlyClose { close_ssm: 46_800 }),
                "tsx {date:?} carries the printed 1:00 PM close"
            );
            assert!(
                calendar
                    .is_open(toronto(date, (12, 59, 59)))
                    .expect("covered"),
                "tsx {date:?} still trades at 12:59:59"
            );
            assert!(
                !calendar
                    .is_open(toronto(date, (13, 0, 0)))
                    .expect("covered"),
                "tsx {date:?} is closed at the 1:00 PM close (end-exclusive)"
            );
            // The 16:15 extended-trading session the normal week carries does
            // not survive a 13:00 close.
            assert!(
                !calendar
                    .is_open(toronto(date, (16, 20, 0)))
                    .expect("covered"),
                "tsx {date:?} has no extended session after the early close"
            );
            assert!(
                calendar
                    .is_open(toronto(date, (10, 0, 0)))
                    .expect("covered"),
                "tsx {date:?} trades the morning"
            );
        }
    }

    #[test]
    fn the_2026_christmas_eve_has_a_separate_last_sale_session() {
        let calendar = tsx();
        let date = (2026, 12, 24);
        assert!(matches!(
            calendar.holiday_on(day(2026, 12, 24)).map(Holiday::kind),
            Some(HolidayKind::ReplacementBlocks(_))
        ));
        assert_eq!(
            calendar.is_order_entry_only(toronto(date, (7, 0, 0))),
            Ok(true)
        );
        assert_eq!(
            calendar.is_open_regular(toronto(date, (9, 30, 0))),
            Ok(true)
        );
        assert_eq!(calendar.is_open(toronto(date, (12, 59, 59))), Ok(true));
        assert_eq!(
            calendar.is_open_regular(toronto(date, (13, 0, 0))),
            Ok(false)
        );
        assert_eq!(calendar.is_open(toronto(date, (13, 0, 0))), Ok(true));
        assert_eq!(calendar.is_open(toronto(date, (13, 4, 59))), Ok(true));
        assert_eq!(
            calendar.is_accepting_orders(toronto(date, (13, 5, 0))),
            Ok(false)
        );
        assert_eq!(calendar.is_open(toronto(date, (13, 9, 59))), Ok(false));
        assert_eq!(calendar.is_open(toronto(date, (13, 10, 0))), Ok(true));
        assert_eq!(
            calendar.is_open_regular(toronto(date, (13, 10, 0))),
            Ok(false)
        );
        assert_eq!(calendar.is_open(toronto(date, (13, 29, 59))), Ok(true));
        assert_eq!(calendar.is_open(toronto(date, (13, 30, 0))), Ok(false));
    }

    #[test]
    fn the_us_holiday_list_is_settlement_only_and_never_clips() {
        let calendar = tsx();
        // The same page lists U.S. holidays under a separate heading footnoted
        // `** U.S. Holidays with Special Settlement for Issues trading in USD`
        // — a settlement arrangement, not a trading closure
        // (LAW-SESSION-NOT-EXPIRY).
        for date in [
            (2025, 1, 20),
            (2025, 5, 26),
            (2025, 6, 19),
            (2025, 7, 4),
            (2025, 11, 27),
            (2026, 1, 19),
            (2026, 5, 25),
            (2026, 6, 19),
            (2026, 7, 3),
            (2026, 11, 26),
        ] {
            assert_eq!(
                calendar.holiday_on(day(date.0, date.1, date.2)),
                None,
                "tsx {date:?} is an ordinary trading day, not a settlement-only listing"
            );
            assert!(
                calendar
                    .is_open(toronto(date, (12, 0, 0)))
                    .expect("covered"),
                "tsx {date:?} trades through the U.S. holiday"
            );
        }
    }

    #[test]
    fn the_2027_list_answers_through_the_identity_backed_surface() {
        let calendar = tsx();
        // TMX's 2027 section (TSX-CAL-2026-11-03, retrieved 2026-11-03 UTC):
        // ten closures plus the Christmas Eve 13:00 TSX/TSXV close.
        for date in [
            (2027, 1, 1),
            (2027, 2, 15),
            (2027, 3, 26),
            (2027, 5, 24),
            (2027, 7, 1),
            (2027, 8, 2),
            (2027, 9, 6),
            (2027, 10, 11),
            (2027, 12, 27),
            (2027, 12, 28),
        ] {
            assert_closure(calendar, date, "tsx");
        }
        assert_eq!(
            calendar.holiday_on(day(2027, 12, 24)).map(Holiday::kind),
            Some(HolidayKind::EarlyClose {
                close_ssm: 13 * 3_600
            }),
            "tsx 2027-12-24 carries the printed 1:00 PM close"
        );
        assert!(
            calendar
                .is_open(toronto((2027, 12, 24), (12, 59, 59)))
                .expect("covered"),
            "tsx 2027-12-24 still trades at 12:59:59"
        );
        assert!(
            !calendar
                .is_open(toronto((2027, 12, 24), (13, 0, 0)))
                .expect("covered"),
            "tsx 2027-12-24 is closed at the 1:00 PM close (end-exclusive)"
        );
    }

    #[test]
    fn an_ordinary_weekday_answers_with_the_end_exclusive_close() {
        let calendar = tsx();
        assert_eq!(calendar.holiday_on(day(2026, 6, 10)), None);
        assert!(
            calendar
                .is_open(toronto((2026, 6, 10), (12, 0, 0)))
                .expect("covered")
        );
        // The envelope's last tradeable instant is the 17:00 extended-trading
        // end; closes are end-exclusive.
        assert!(
            calendar
                .is_open(before(&TORONTO, (2026, 6, 10), (17, 0, 0)))
                .expect("covered")
        );
        assert!(
            !calendar
                .is_open(toronto((2026, 6, 10), (17, 0, 0)))
                .expect("covered")
        );
    }

    /// The formerly refused 2012-01-02 answers end to end (issue #257's
    /// window edge dissolved by #221's recovery).
    ///
    /// 2012-01-02 is the day whose missing row used to split the windows: the
    /// 2011-12-12 year-end schedule — recovered 2026-10-03 UTC from the
    /// release series' Mondo Visione verbatim mirror — keys it as the New
    /// Year in-lieu, so the day now answers every entry point and the
    /// resolution-edge verdict the #257 fence pinned is gone.
    #[test]
    fn the_formerly_refused_new_year_in_lieu_answers_through_every_entry_point() {
        let calendar = tsx();
        let in_lieu = day(2012, 1, 2);
        assert_eq!(
            calendar.holiday_on(in_lieu).map(Holiday::kind),
            Some(HolidayKind::Closed),
            "2012-01-02 keys as the printed New Year in-lieu"
        );
        // `is_open` is shut at every probed instant, including the midnight,
        // pre-open and post-close instants whose containing probes used to
        // reach the refused 2012-01-02 from the covered side.
        for time in [
            (0, 0, 0),
            (7, 0, 0),
            (9, 30, 0),
            (12, 0, 0),
            (15, 59, 0),
            (16, 0, 0),
            (16, 20, 0),
            (17, 0, 0),
            (23, 59, 0),
        ] {
            let instant = toronto((2012, 1, 2), time);
            assert!(
                !calendar.is_open(instant).expect("covered"),
                "tsx 2012-01-02 {time:?}: the in-lieu closure is shut"
            );
            assert!(
                !calendar.is_open_regular(instant).expect("covered"),
                "tsx 2012-01-02 {time:?}: no regular session"
            );
        }
        // The closed-day questions answer on the day's own facts.
        assert!(
            calendar
                .is_closed_trade_date(in_lieu, SessionKind::Both)
                .expect("covered"),
            "tsx 2012-01-02 carries no session in either phase"
        );
        assert!(
            calendar
                .is_closed_all_day_at(
                    toronto((2012, 1, 2), (12, 0, 0)),
                    &TORONTO,
                    SessionKind::Both
                )
                .expect("covered"),
            "tsx 2012-01-02 is closed all day"
        );
        // The resolution-edge verdict is gone: the day reads covered, as does
        // the first day after it (2012-01-03, whose #257 fence pinned the
        // edge that no longer exists).
        assert_eq!(
            calendar.coverage().coverage_on(in_lieu),
            DateCoverage::Covered,
            "2012-01-02 sits inside the merged window"
        );
        assert_eq!(
            calendar.coverage().coverage_on(day(2012, 1, 3)),
            DateCoverage::Covered,
            "2012-01-03 lost its resolution-edge verdict"
        );
        // The 2011 side answers too: the schedule's own timetable closes
        // Friday, December 23, 2011 at the regular 4:00 p.m., so the span
        // between the Thanksgiving release and the in-lieu rows reads as
        // ordinary trading days.
        for date in [(2011, 10, 11), (2011, 11, 11), (2011, 12, 23)] {
            assert!(
                calendar
                    .is_open(toronto(date, (12, 0, 0)))
                    .expect("covered"),
                "tsx {date:?} answers as an ordinary trading day"
            );
        }
    }

    #[test]
    fn the_window_bounds_and_the_pre_floor_refusal() {
        let calendar = tsx();
        let coverage = calendar.holiday_coverage().expect("tsx ships a table");
        assert_eq!(coverage.first(), day(2010, 1, 1));
        assert_eq!(coverage.last(), day(2027, 12, 31));
        // The 2011-2012 release-era capture gap closed 2026-10-03 UTC: the
        // 2011-12-12 year-end schedule keys the in-lieu rows, 2011-12-23
        // trades to its regular 4:00 p.m. close per the same timetable, and
        // 2012-01-02 is the New Year in-lieu the release names.
        for (year, month, date) in [(2011, 12, 26), (2011, 12, 27), (2012, 1, 2)] {
            assert_eq!(
                calendar
                    .holiday_on(day(year, month, date))
                    .map(Holiday::kind),
                Some(HolidayKind::Closed),
                "tsx {year}-{month:02}-{date:02} keys the printed in-lieu row"
            );
        }
        for (year, month, date) in [(2011, 10, 11), (2011, 12, 23), (2012, 1, 3)] {
            assert!(
                calendar
                    .is_open(toronto((year, month, date), (12, 0, 0)))
                    .expect("the merged window covers the span"),
                "tsx {year}-{month:02}-{date:02} answers as an ordinary trading day"
            );
        }
        // The formerly refusing spans answer end to end: 2014-07-02 is the
        // day after the last sourced 2014 release (the year-end schedule's
        // own `December 31 Open` runs the window past it), and 2015-07-02 is
        // an ordinary weekday inside the Calendar & Events page's audited
        // 2015 list.
        for (year, month, date) in [(2014, 7, 2), (2015, 7, 2)] {
            assert!(
                calendar
                    .is_open(toronto((year, month, date), (12, 0, 0)))
                    .expect("the 2013-2016 recovery covers the span"),
                "tsx {year}-{month:02}-{date:02} answers as an ordinary trading day"
            );
        }
        assert!(matches!(
            calendar
                .is_open(toronto((2009, 12, 31), (12, 0, 0)))
                .map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::BeforeSupportFloor { .. })
        ));
        // 2028 is not published: TMX adds the next year in Q4, so queries past
        // 2027-12-31 refuse rather than answer from an unaudited normal week.
        let outside = toronto((2028, 1, 3), (12, 0, 0));
        assert!(matches!(
            calendar.is_open(outside).map_err(|error| error.kind()),
            Err(CalendarQueryErrorKind::OutsideCoveredRange { .. })
        ));
        assert!(
            calendar
                .without_holidays()
                .is_open(outside)
                .expect("a detached snapshot claims no coverage")
        );
        assert_eq!(calendar.without_holidays().holiday_coverage(), None);
    }

    #[test]
    fn every_shipped_row_matches_the_sheet_per_year() {
        let rows = rows_per_year(tsx());
        assert_eq!(
            rows.len(),
            192,
            "179 closures and thirteen Christmas Eve closes — the 2011 in-lieu \
             rows and 2012 New Year in-lieu key the 2011-12-12 schedule"
        );
        let expected: [(i16, (usize, usize, usize, usize)); 18] = [
            (2010, (9, 1, 0, 0)),
            (2011, (10, 0, 0, 0)),
            (2012, (10, 1, 0, 0)),
            (2013, (10, 1, 0, 0)),
            (2014, (10, 1, 0, 0)),
            (2015, (10, 1, 0, 0)),
            (2016, (10, 0, 0, 0)),
            (2017, (10, 0, 0, 0)),
            (2018, (10, 1, 0, 0)),
            (2019, (10, 1, 0, 0)),
            (2020, (10, 1, 0, 0)),
            (2021, (10, 1, 0, 0)),
            (2022, (10, 0, 0, 0)),
            (2023, (10, 0, 0, 0)),
            (2024, (10, 1, 0, 0)),
            (2025, (10, 1, 0, 0)),
            (2026, (10, 0, 1, 0)),
            (2027, (10, 1, 0, 0)),
        ];
        for (year, tally) in expected {
            assert_eq!(census(&rows, year), tally, "{year} census");
        }
        // The early closes are exactly the printed Christmas Eve half days of
        // 2010, 2012–2015, 2018–2021, 2024, 2025 and 2027. The 2026 day
        // has its own replacement blocks.
        for (date, kind, instant) in &rows {
            if kind == "early close" {
                assert!(
                    matches!(
                        date,
                        (
                            2010 | 2012
                                | 2013
                                | 2014
                                | 2015
                                | 2018
                                | 2019
                                | 2020
                                | 2021
                                | 2024
                                | 2025
                                | 2027,
                            12,
                            24
                        )
                    ),
                    "the half days are exactly the printed Christmas Eves: {date:?}"
                );
                assert_eq!(*instant, Some(46_800), "{date:?} prints 1:00 PM");
            } else {
                assert_eq!(*instant, None, "{date:?} states no scalar instant");
            }
        }
        assert_eq!(
            census(&rows, 2025),
            (10, 1, 0, 0),
            "2025: ten closures and the printed Christmas Eve close"
        );
        assert_eq!(
            census(&rows, 2026),
            (10, 0, 1, 0),
            "2026: ten closures and the Christmas Eve replacement"
        );
    }
}
