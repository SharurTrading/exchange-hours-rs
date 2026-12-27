// SPDX-License-Identifier: MIT-0

//! `globex_cryptocurrency` holiday-table contracts, over the public surface.
//!
//! Every probe below is stated in America/Chicago wall clock — the zone CME
//! publishes in and the zone the rows are keyed in — and converted here, so a
//! daylight-saving slip cannot hide behind a hard-coded UTC literal.
//!
//! The family spans both holiday regimes the design memo names, and the two
//! answer differently on purpose:
//!
//! - the five-day 17:00-16:00 CT era closes over the weekend, so a `Closed`
//!   trade date deletes its whole trading day, wrap included;
//! - the 24/7 era from trade date 2026-05-30 assigns a block to the following
//!   open business date, so a `Closed` trade date is *skipped by that roll* and
//!   trading continues through the holiday under the next business date.
//!
//! Both are asserted. If the table and the business-date roll were wired up in
//! the wrong order the 24/7 family would go dark on every holiday, which is the
//! single highest-risk interaction in the whole feature.

use crate::support::zones::{US_CENTRAL, UTC};
use crate::support::{date_opt, elapsed_days, local_opt};
use exchange_hours::{
    CalendarQueryErrorKind, CalendarResolution, EvidenceTier, ExceptionBlock, ExceptionBlockKind,
    ExchangeCalendar, Holiday, HolidayKind, MarketHoursKey, SessionKind, SessionState,
    calendar_for_market_hours_key,
};
use jiff::civil::{Date, Weekday};
use jiff::{SignedDuration, Timestamp};

/// The family under test, as a date-aware calendar.
fn crypto() -> ExchangeCalendar {
    calendar_for_market_hours_key(MarketHoursKey::GlobexCryptocurrency)
}

/// An America/Chicago wall clock, converted to the UTC the surface takes.
fn ct(year: i16, month: i8, day: i8, hour: u32, minute: u32) -> Timestamp {
    local_opt(&US_CENTRAL, (year, month, day), (hour, minute, 0))
        .expect("fixture must name an unambiguous Central wall clock")
}

fn day(year: i16, month: i8, date: i8) -> Date {
    date_opt(year, month, date).expect("fixture must be a valid date")
}

fn kind_on(date: Date) -> Option<HolidayKind> {
    crypto().holiday_on(date).map(Holiday::kind)
}

// ---------------------------------------------------------------------------
// 1. A closed day.
// ---------------------------------------------------------------------------

/// Christmas 2025 falls in the five-day era, where a closed trade date removes
/// the complete trading day — including the Wednesday-evening block that would
/// have fed it.
///
/// The civil-day half of that claim still answers (`is_open` is false on the
/// whole day, and on the eve's leg). The trade-date half does not: resolving an
/// instant on the closed day reads a phase the family declares it cannot state,
/// so Stage 2B refuses it as `OutsideCoveredRange` rather than answering "no
/// trade date".
#[test]
fn a_closed_trade_date_has_no_session_and_no_trade_date() {
    let calendar = crypto();

    assert_eq!(kind_on(day(2025, 12, 25)), Some(HolidayKind::Closed));
    assert!(
        calendar
            .is_closed_trade_date(day(2025, 12, 25), SessionKind::Both)
            .expect("the coverage contract must answer a covered date")
    );

    for probe in [
        ct(2025, 12, 25, 0, 30),
        ct(2025, 12, 25, 9, 0),
        ct(2025, 12, 25, 15, 0),
    ] {
        assert!(
            !calendar
                .is_open(probe)
                .expect("the coverage contract must answer a covered date"),
            "2025-12-25 must be shut at {probe}"
        );
        // The trade-date half of the name: no session and no queue holds a
        // probe on the closed day — the era's order-entry phases are served
        // nowhere in the normal week, the residual the 2026-10-04 convention
        // discloses — so the walk answers absence rather than refusing.
        assert_eq!(
            calendar
                .trade_date(probe)
                .expect("the coverage contract must answer a covered date"),
            None,
            "2025-12-25's trade date is absent, not refused",
        );
    }

    // The eve's own 17:00 CT open would carry trade date 2025-12-25, so the
    // closure deletes it rather than leaving an orphaned evening leg. This
    // one still answers — the deletion is a fact about the shipped row, not
    // about the phase-gapped order-entry window.
    assert!(
        !calendar
            .is_open(ct(2025, 12, 24, 17, 30))
            .expect("the coverage contract must answer a covered date"),
        "the eve's evening leg belongs to the closed trade date"
    );
}

/// The five-day era's `[N3]` holidays are a trade-date merge, not a closure:
/// CME published a 16:00 CT pre-open in place of the 16:00 CT final close, with
/// no `[N6]` predecessor on the preceding evening, so matching ran from Sunday
/// 17:00 CT through to 16:00 CT as on a normal Monday and only the trade-date
/// label moved.
///
/// The holiday itself still carries no row — the operator assigns the span the
/// following business day's trade date — but the crate no longer answers its
/// own date for it: the merged span ships as a `ReplacementBlocks` row keyed to
/// 2025-01-21, so the Sunday evening, the holiday and the Tuesday close all
/// carry the operator's own label.
#[test]
fn a_trade_date_merge_keeps_the_sunday_evening_block() {
    let calendar = crypto();

    assert_eq!(kind_on(day(2025, 1, 20)), None);
    for probe in [
        ct(2025, 1, 19, 18, 0),
        ct(2025, 1, 20, 9, 0),
        ct(2025, 1, 20, 15, 0),
    ] {
        assert!(
            calendar
                .is_open(probe)
                .expect("the coverage contract must answer a covered date"),
            "2025-01-20 matched at {probe}"
        );
        assert_eq!(
            calendar
                .trade_date(probe)
                .expect("the coverage contract must answer a covered date"),
            Some(day(2025, 1, 21))
        );
    }
    assert!(
        !calendar
            .is_open(ct(2025, 1, 20, 16, 0))
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        calendar
            .is_open(ct(2025, 1, 20, 17, 30))
            .expect("the coverage contract must answer a covered date")
    );
    assert_eq!(
        calendar
            .trade_date(ct(2025, 1, 20, 17, 30))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2025, 1, 21))
    );
}

// ---------------------------------------------------------------------------
// 2 and 3. An early close, on each side of the cutoff.
// ---------------------------------------------------------------------------

/// Independence Day 2025: the session opened Thursday at 17:00 CT and the
/// early close is stated on Friday's trade date, so the clip lands on the
/// correct civil day.
#[test]
fn an_early_close_ends_a_day_that_opened_the_previous_evening() {
    let calendar = crypto();
    let cutoff = ct(2025, 7, 4, 12, 0);

    assert_eq!(
        kind_on(day(2025, 7, 4)),
        Some(HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600
        })
    );

    assert!(
        calendar
            .is_open(cutoff - SignedDuration::from_secs(1))
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        !calendar
            .is_open(cutoff)
            .expect("the coverage contract must answer a covered date")
    );

    let (open, close) = calendar
        .session_bounds(ct(2025, 7, 4, 9, 0))
        .expect("the coverage contract must answer a covered date")
        .expect("a covered date must resolve the queried value");
    assert_eq!(open, ct(2025, 7, 3, 17, 0));
    assert_eq!(close, cutoff);
    assert_eq!(
        calendar
            .candle_end(ct(2025, 7, 4, 9, 0), CalendarResolution::Daily)
            .expect("the coverage contract must answer a covered date"),
        Some(cutoff)
    );

    // Nothing re-opens behind the cutoff on that civil day.
    assert!(
        !calendar
            .is_open(ct(2025, 7, 4, 13, 0))
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        !calendar
            .is_open(ct(2025, 7, 4, 18, 0))
            .expect("the coverage contract must answer a covered date")
    );
}

/// The day after Thanksgiving 2025 stops at 13:45 CT, inside a trade date the
/// Thursday holiday merged into it: the span opens on Wednesday evening, pauses
/// at 07:00 CT and reopens at 07:30 CT before the final close.
#[test]
fn an_early_close_stands_without_a_closed_neighbour() {
    let calendar = crypto();
    let cutoff = ct(2025, 11, 28, 13, 45);

    assert_eq!(kind_on(day(2025, 11, 27)), None);
    assert!(
        matches!(
            kind_on(day(2025, 11, 28)),
            Some(HolidayKind::ReplacementBlocks(_))
        ),
        "2025-11-28 states its complete trading day"
    );

    assert!(
        calendar
            .is_open(cutoff - SignedDuration::from_secs(1))
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        !calendar
            .is_open(cutoff)
            .expect("the coverage contract must answer a covered date")
    );
    assert_eq!(
        calendar
            .trade_date(cutoff - SignedDuration::from_secs(1))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2025, 11, 28))
    );
    // Thursday's 17:00 CT open feeds Friday's trade date, so the Thanksgiving
    // merge must not take it: it is the `-1` matching block's own opening.
    assert!(
        calendar
            .is_open(ct(2025, 11, 27, 18, 0))
            .expect("the coverage contract must answer a covered date")
    );
    assert_eq!(
        calendar
            .trade_date(ct(2025, 11, 27, 18, 0))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2025, 11, 28))
    );
}

// ---------------------------------------------------------------------------
// 4. A late open.
// ---------------------------------------------------------------------------

/// This family ships no late open, in either era, and that is a claim rather
/// than an omission.
///
/// CME never re-opens cryptocurrency later than its normal first open on a
/// holiday: what a holiday removes is the trade date, not the start of trading.
/// Asserting the absence keeps the claim honest — the moment a later wave keys
/// a `LateOpen` row here this fails, which is what forces the two-branch
/// cutoff test the design memo requires for a late open.
#[test]
fn the_family_keys_no_late_open_row() {
    let calendar = crypto();
    let coverage = calendar
        .holiday_coverage()
        .expect("the family ships a holiday table");

    let mut date = coverage.first();
    while date <= coverage.last() {
        if let Some(holiday) = calendar.holiday_on(date) {
            // `Unsourced` joined the vocabulary with the 2022-2024 wave: it
            // states that a date inside a window was audited and clips nothing.
            // `ReplacementBlocks` joined it for the merged trade dates and the
            // special sessions, which state a day's blocks rather than a scalar
            // boundary. The claim this test fences — no `LateOpen` anywhere — is
            // unchanged and is asserted again explicitly below.
            assert!(
                matches!(
                    holiday.kind(),
                    HolidayKind::Closed
                        | HolidayKind::EarlyClose { .. }
                        | HolidayKind::ReplacementBlocks(_)
                        | HolidayKind::Unsourced
                ),
                "{date} ships {:?}; a late open needs its own two-branch cutoff test",
                holiday.kind()
            );
            assert!(
                !matches!(
                    holiday.kind(),
                    HolidayKind::LateOpen { .. } | HolidayKind::LateOpenAndEarlyClose { .. }
                ),
                "{date} ships {:?}; a late open needs its own two-branch cutoff test",
                holiday.kind()
            );
        }
        date = date
            .tomorrow()
            .expect("the coverage window is representable");
    }
}

// ---------------------------------------------------------------------------
// 5. A wrap removed by a closure.
// ---------------------------------------------------------------------------

/// Christmas Eve 2025 closes at 12:45 CT and does not re-open, because the
/// block that would have opened at 17:00 CT carries the closed Christmas trade
/// date. The next session is Christmas evening, feeding Boxing Day.
#[test]
fn a_closure_removes_the_previous_evenings_wrap() {
    let calendar = crypto();

    assert_eq!(
        kind_on(day(2025, 12, 24)),
        Some(HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600 + 45 * 60
        })
    );

    assert!(
        calendar
            .is_open(ct(2025, 12, 24, 12, 44))
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        !calendar
            .is_open(ct(2025, 12, 24, 12, 45))
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        !calendar
            .is_open(ct(2025, 12, 24, 17, 30))
            .expect("the coverage contract must answer a covered date")
    );

    let (open, _close) = calendar
        .next_session_after(ct(2025, 12, 24, 12, 20))
        .expect("the coverage contract must answer a covered date")
        .expect("a covered date must resolve the queried value");
    assert_eq!(open, ct(2025, 12, 25, 17, 0));
}

// ---------------------------------------------------------------------------
// 6. The trade-date consequence, in both eras.
// ---------------------------------------------------------------------------

/// Five-day era: a shortened day keeps its own trade date, and the holiday
/// evening's block already belongs to the following date.
#[test]
fn the_five_day_era_keeps_the_holidays_own_trade_dates() {
    let calendar = crypto();

    assert_eq!(
        calendar
            .trade_date(ct(2025, 7, 4, 9, 0))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2025, 7, 4))
    );
    assert_eq!(
        calendar
            .trade_date(ct(2025, 12, 23, 18, 0))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2025, 12, 24))
    );
    assert_eq!(
        calendar
            .trade_date(ct(2025, 12, 25, 17, 30))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2025, 12, 26))
    );
}

// ---------------------------------------------------------------------------
// 6b. The nine merged trade dates CME publishes for the five-day era.
// ---------------------------------------------------------------------------

/// One merged-date fixture: the span's opening day (`-2`), the holiday whose own
/// trade date disappears (`-1`), and the trade date the operator assigns it.
type MergedDates = ((i16, i8, i8), (i16, i8, i8), (i16, i8, i8));

/// The nine merged trade dates of the five-day era, with the span's eve and the
/// holiday between them.
///
/// The operator's own service prints every event of the span with the following
/// business day's `tradingDate`, so the crate answers that date and not the
/// holiday's. Eight spans open on a Sunday evening; the Juneteenth one opens on
/// a Wednesday, because CME observed that holiday on the Thursday.
const MERGED_TRADE_DATES: [MergedDates; 9] = [
    ((2025, 1, 19), (2025, 1, 20), (2025, 1, 21)),
    ((2025, 2, 16), (2025, 2, 17), (2025, 2, 18)),
    ((2025, 5, 25), (2025, 5, 26), (2025, 5, 27)),
    ((2025, 6, 18), (2025, 6, 19), (2025, 6, 20)),
    ((2025, 8, 31), (2025, 9, 1), (2025, 9, 2)),
    ((2025, 11, 26), (2025, 11, 27), (2025, 11, 28)),
    ((2026, 1, 18), (2026, 1, 19), (2026, 1, 20)),
    ((2026, 2, 15), (2026, 2, 16), (2026, 2, 17)),
    ((2026, 5, 24), (2026, 5, 25), (2026, 5, 26)),
];

/// The replacement-block set the row keyed to `trade_date` declares, as
/// `(kind, opening day offset, open, close)` tuples.
fn declared_blocks(trade_date: (i16, i8, i8)) -> Vec<(ExceptionBlockKind, i8, u32, u32)> {
    let date = day(trade_date.0, trade_date.1, trade_date.2);
    let blocks = match crypto().holiday_on(date).map(Holiday::kind) {
        Some(HolidayKind::ReplacementBlocks(blocks)) => blocks,
        other => panic!("{trade_date:?} must carry a replacement row, got {other:?}"),
    };
    blocks
        .iter()
        .map(|block: &ExceptionBlock| {
            (
                block.kind(),
                block.open_day_offset(),
                block.open_ssm(),
                block.close_ssm(),
            )
        })
        .collect()
}

/// Every one of the nine rows ships the operator's complete day, block for
/// block, and each block set ends at the row's own close.
///
/// The block tuples are written out rather than derived from the module: the
/// fence is compared against the captured service bytes, so a row whose queue,
/// opening instant or close moves fails here even though `is_open` on the
/// unmutated minutes would still agree.
#[test]
fn the_nine_merged_rows_state_the_operators_own_blocks() {
    const QUEUE_16: (ExceptionBlockKind, i8, u32, u32) =
        (ExceptionBlockKind::OrderEntry, -2, 16 * 3_600, 17 * 3_600);
    const SESSION_16: (ExceptionBlockKind, i8, u32, u32) =
        (ExceptionBlockKind::Extended, -2, 17 * 3_600, 16 * 3_600);
    const HOLIDAY_QUEUE: (ExceptionBlockKind, i8, u32, u32) =
        (ExceptionBlockKind::OrderEntry, -1, 16 * 3_600, 17 * 3_600);
    const HOLIDAY_SESSION: (ExceptionBlockKind, i8, u32, u32) =
        (ExceptionBlockKind::Extended, -1, 17 * 3_600, 16 * 3_600);
    const QUEUE_1645: (ExceptionBlockKind, i8, u32, u32) = (
        ExceptionBlockKind::OrderEntry,
        -2,
        16 * 3_600 + 45 * 60,
        17 * 3_600,
    );

    let mut checked = 0_usize;
    for (eve, _holiday, trade_date) in MERGED_TRADE_DATES {
        // The Juneteenth span opens on a Wednesday, whose queue the operator
        // prints at the family's ordinary weekday 16:45 CT; every other span
        // opens on the Sunday this family's week begins, at 16:00 CT.
        let weekday_open = eve == (2025, 6, 18);
        let expected = if trade_date == (2025, 11, 28) {
            // The finalised publication adds the 07:00 preopen; 07:30 open
            // pause, so this day is six blocks and its `-1` leg stops at 07:00.
            vec![
                QUEUE_1645,
                SESSION_16,
                HOLIDAY_QUEUE,
                (ExceptionBlockKind::Extended, -1, 17 * 3_600, 7 * 3_600),
                (
                    ExceptionBlockKind::OrderEntry,
                    0,
                    7 * 3_600,
                    7 * 3_600 + 30 * 60,
                ),
                (
                    ExceptionBlockKind::Extended,
                    0,
                    7 * 3_600 + 30 * 60,
                    13 * 3_600 + 45 * 60,
                ),
            ]
        } else if weekday_open {
            vec![QUEUE_1645, SESSION_16, HOLIDAY_QUEUE, HOLIDAY_SESSION]
        } else {
            vec![QUEUE_16, SESSION_16, HOLIDAY_QUEUE, HOLIDAY_SESSION]
        };
        assert_eq!(
            declared_blocks(trade_date),
            expected,
            "{trade_date:?}: the row must state the operator's own blocks"
        );
        assert!(
            declared_blocks(trade_date)
                .windows(2)
                .all(|pair| (pair[0].1, pair[0].2) <= (pair[1].1, pair[1].2)),
            "{trade_date:?}: the row's blocks are ordered by opening day then open time"
        );
        checked += 1;
    }
    assert_eq!(checked, 9, "the five-day era's merged trade dates");
}

/// The evening legs of a merged span carry the operator's trade date, not the
/// holiday's.
///
/// This is the acceptance question the captured bytes answer: on 2025-01-19 the
/// service prints `17:00 open` with `tradingDate 2025-01-21`, and the crate once
/// answered 2025-01-20 for it. Both the eve's evening open and the holiday's own
/// evening open are probed, on both sides of the merge.
#[test]
fn the_merged_evening_legs_carry_the_operators_trade_date() {
    let calendar = crypto();
    for (eve, holiday, trade_date) in MERGED_TRADE_DATES {
        let merged = day(trade_date.0, trade_date.1, trade_date.2);
        for probe in [eve, holiday] {
            let instant = ct(probe.0, probe.1, probe.2, 18, 0);
            assert!(
                calendar
                    .is_open(instant)
                    .expect("the coverage contract must answer a covered date"),
                "{probe:?} 18:00 CT is inside the merged span and is traded"
            );
            assert_eq!(
                calendar
                    .trade_date(instant)
                    .expect("the coverage contract must answer a covered date"),
                Some(merged),
                "{probe:?} 18:00 CT must carry the operator's own trade date"
            );
        }
        // The holiday's morning is inside the span the operator ran, under the
        // same label.
        assert_eq!(
            calendar
                .trade_date(ct(holiday.0, holiday.1, holiday.2, 10, 0))
                .expect("the coverage contract must answer a covered date"),
            Some(merged),
            "{holiday:?} 10:00 CT is inside the merged span"
        );
    }
}

/// The span's own close is the row's, and the last matching second before it
/// carries the row's trade date.
///
/// A merge relabels the span; it must not swallow the ordinary week that resumes
/// behind the close.
#[test]
fn the_merged_spans_close_on_their_own_trade_date() {
    let calendar = crypto();
    for (_eve, _holiday, trade_date) in MERGED_TRADE_DATES {
        let merged = day(trade_date.0, trade_date.1, trade_date.2);
        let (close_hour, close_minute) = if trade_date == (2025, 11, 28) {
            (13, 45)
        } else {
            (16, 0)
        };
        let close = ct(
            trade_date.0,
            trade_date.1,
            trade_date.2,
            close_hour,
            close_minute,
        );
        assert_eq!(
            calendar
                .trade_date(close - SignedDuration::from_secs(1))
                .expect("the coverage contract must answer a covered date"),
            Some(merged),
            "{trade_date:?}: the final matching second carries the row's trade date"
        );
        assert!(
            calendar
                .is_open(close - SignedDuration::from_secs(1))
                .expect("the coverage contract must answer a covered date"),
            "{trade_date:?}: the final matching second is open"
        );
        assert!(
            !calendar
                .is_open(close)
                .expect("the coverage contract must answer a covered date"),
            "{trade_date:?}: the close is end-exclusive"
        );
    }
}

/// The day after Thanksgiving 2025 pauses between 07:00 and 07:30 CT.
///
/// The pre-holiday capture of the service prints only the 13:45 CT close, and a
/// four-block row built from it would keep serving 07:00-07:30 CT as matching.
/// The finalised publication adds `07:00 preopen; 07:30 open`, which is the
/// six-block row this test fences at both of the pause's edges.
#[test]
fn the_thanksgiving_merge_pauses_before_its_early_close() {
    let calendar = crypto();
    let trade_date = day(2025, 11, 28);

    assert!(
        matches!(kind_on(trade_date), Some(HolidayKind::ReplacementBlocks(_))),
        "2025-11-28 states its complete trading day, not a scalar early close"
    );

    // The `-1` session runs from the Wednesday evening leg to the pause.
    for (hour, minute) in [(0, 1), (6, 59)] {
        assert!(
            calendar
                .is_open(ct(2025, 11, 28, hour, minute))
                .expect("the coverage contract must answer a covered date"),
            "2025-11-28 {hour:02}:{minute:02} CT is inside the overnight session"
        );
    }
    for (hour, minute) in [(7, 0), (7, 15), (7, 29)] {
        assert!(
            !calendar
                .is_open(ct(2025, 11, 28, hour, minute))
                .expect("the coverage contract must answer a covered date"),
            "2025-11-28 {hour:02}:{minute:02} CT is inside the published pause"
        );
    }
    for (hour, minute) in [(7, 30), (9, 0), (13, 44)] {
        let instant = ct(2025, 11, 28, hour, minute);
        assert!(
            calendar
                .is_open(instant)
                .expect("the coverage contract must answer a covered date"),
            "2025-11-28 {hour:02}:{minute:02} CT is inside the final session"
        );
        assert_eq!(
            calendar
                .trade_date(instant)
                .expect("the coverage contract must answer a covered date"),
            Some(trade_date),
            "the reopened session still carries 2025-11-28"
        );
    }
    assert!(
        !calendar
            .is_open(ct(2025, 11, 28, 13, 45))
            .expect("the coverage contract must answer a covered date")
    );

    // The Wednesday-evening leg that opens the span, and its queue.
    assert!(
        calendar
            .is_open(ct(2025, 11, 26, 17, 1))
            .expect("the coverage contract must answer a covered date"),
        "the 2025-11-26 17:00 CT leg opens the merged span"
    );
    assert_eq!(
        calendar
            .trade_date(ct(2025, 11, 26, 17, 1))
            .expect("the coverage contract must answer a covered date"),
        Some(trade_date)
    );
}

/// The 2025 rows keep a strictly ascending, duplicate-free table, and the nine
/// merged dates are rows on it.
///
/// `holidays!` proves the order at build time; this reads it back through the
/// public surface, because the change replaced an existing 2025-11-28 row and a
/// second row on that date would have made one of the two unreachable.
#[test]
fn the_merged_rows_join_a_strictly_ascending_table() {
    let calendar = crypto();
    let coverage = calendar
        .holiday_coverage()
        .expect("the family ships a holiday table");

    let mut previous: Option<Date> = None;
    let mut date = coverage.first();
    while date <= coverage.last() {
        if calendar.holiday_on(date).is_some() {
            assert!(
                previous.is_none_or(|earlier| earlier < date),
                "{date} repeats or precedes the row before it"
            );
            previous = Some(date);
        }
        date = date.tomorrow().expect("the window is representable");
    }

    for (_eve, holiday, trade_date) in MERGED_TRADE_DATES {
        let merged = day(trade_date.0, trade_date.1, trade_date.2);
        assert!(
            matches!(kind_on(merged), Some(HolidayKind::ReplacementBlocks(_))),
            "{merged} ships the merged span"
        );
        assert_eq!(
            kind_on(day(holiday.0, holiday.1, holiday.2)),
            None,
            "{holiday:?} carries no row of its own: the operator gives it no trade date"
        );
    }
}

/// 24/7 era: the row deletes no trading. It makes the business-date roll skip
/// the holiday, so `is_open` stays true across the whole civil day while the
/// trade date moves to the next open business date — a Monday holiday to the
/// Tuesday, a Thursday holiday to the Friday, and a Friday holiday across the
/// weekend to the Monday.
#[test]
fn the_twenty_four_seven_era_rolls_the_trade_date_without_deleting_a_day() {
    let calendar = crypto();

    for (probe, rolled_to) in [
        // Labor Day 2026, a Monday.
        (ct(2026, 9, 7, 9, 0), day(2026, 9, 8)),
        // Thanksgiving 2026, a Thursday.
        (ct(2026, 11, 26, 9, 0), day(2026, 11, 27)),
        // Christmas 2026, a Friday: the roll crosses the weekend.
        (ct(2026, 12, 25, 9, 0), day(2026, 12, 28)),
        // Globex's closed Friday before Christmas 2027.
        (ct(2027, 12, 24, 9, 0), day(2027, 12, 27)),
    ] {
        assert!(
            calendar
                .is_open(probe)
                .expect("the coverage contract must answer a covered date"),
            "24/7 cryptocurrency must keep trading at {probe}"
        );
        assert_eq!(
            calendar
                .trade_date(probe)
                .expect("the coverage contract must answer a covered date"),
            Some(rolled_to),
            "the business-date roll must skip the closed trade date at {probe}"
        );
    }

    for closed in [
        day(2026, 9, 7),
        day(2026, 11, 26),
        day(2026, 12, 25),
        day(2027, 12, 24),
    ] {
        assert_eq!(kind_on(closed), Some(HolidayKind::Closed));
        assert!(
            calendar
                .is_closed_trade_date(closed, SessionKind::Both)
                .expect("the coverage contract must answer a covered date")
        );
        // The charter's own surprise: a full closure is not a closed civil day
        // for this family, because trading never stops.
        assert!(
            !calendar
                .is_closed_all_day_on(closed, SessionKind::Both)
                .expect("the coverage contract must answer a covered date")
        );
    }

    // The Thursday before the closed 2027-12-24 settles its own trade date.
    assert_eq!(
        calendar
            .trade_date(ct(2027, 12, 23, 9, 0))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2027, 12, 23))
    );
}

// ---------------------------------------------------------------------------
// 6c. The eight 24/7-era merged trade dates CME publishes.
// ---------------------------------------------------------------------------

/// One 24/7-era merged-date fixture: the holiday whose own trade date
/// disappears, the trade date the operator assigns its merged span, and the
/// pre-holiday weekday that span opens on.
type Merged24x7Dates = ((i16, i8, i8), (i16, i8, i8), (i16, i8, i8));

/// The eight 24/7-era merged trade dates, with the holiday between them and the
/// weekday the merged span opens on.
///
/// Six Monday holidays roll the weekend block forward, so their spans open on
/// the **pre-holiday Friday**; the two Thursday holidays open on the Wednesday.
const MERGED_24X7_TRADE_DATES: [Merged24x7Dates; 8] = [
    ((2026, 9, 4), (2026, 9, 7), (2026, 9, 8)),
    ((2026, 11, 25), (2026, 11, 26), (2026, 11, 27)),
    ((2027, 1, 15), (2027, 1, 18), (2027, 1, 19)),
    ((2027, 2, 12), (2027, 2, 15), (2027, 2, 16)),
    ((2027, 5, 28), (2027, 5, 31), (2027, 6, 1)),
    ((2027, 7, 2), (2027, 7, 5), (2027, 7, 6)),
    ((2027, 9, 3), (2027, 9, 6), (2027, 9, 7)),
    ((2027, 11, 24), (2027, 11, 25), (2027, 11, 26)),
];

/// Every one of the eight rows ships the complete merged day, block for block,
/// in two shapes.
///
/// A Monday holiday's merged day opens on the pre-holiday **Friday** 16:02 CT
/// and runs to the Tuesday 16:00 CT close, so its blocks sit at offsets `-4`
/// through `0`; a Thursday holiday's opens on the **Wednesday** 16:02 CT and
/// runs to the Friday 16:00 CT close, at `-2` through `0`. The tuples are
/// written out rather than derived from the module: they are compared against
/// the captured service bytes, so a row whose queue, opening instant or close
/// moves fails here even though `is_open` on the unmutated minutes would still
/// agree.
#[test]
fn the_eight_24x7_merged_rows_state_the_operators_own_blocks() {
    const MIDNIGHT: u32 = 0;
    const SATURDAY_QUEUE: (ExceptionBlockKind, i8, u32, u32) = (
        ExceptionBlockKind::OrderEntry,
        -3,
        3 * 3_600 + 45 * 60,
        4 * 3_600,
    );
    const SATURDAY_SESSION: (ExceptionBlockKind, i8, u32, u32) =
        (ExceptionBlockKind::Extended, -3, 4 * 3_600, 24 * 3_600);
    const SUNDAY_SESSION: (ExceptionBlockKind, i8, u32, u32) =
        (ExceptionBlockKind::Extended, -2, MIDNIGHT, 24 * 3_600);
    const HOLIDAY_SESSION: (ExceptionBlockKind, i8, u32, u32) =
        (ExceptionBlockKind::Extended, -1, MIDNIGHT, 16 * 3_600 + 60);
    const HOLIDAY_QUEUE: (ExceptionBlockKind, i8, u32, u32) = (
        ExceptionBlockKind::OrderEntry,
        -1,
        16 * 3_600 + 60,
        16 * 3_600 + 120,
    );
    const HOLIDAY_EVENING: (ExceptionBlockKind, i8, u32, u32) = (
        ExceptionBlockKind::Extended,
        -1,
        16 * 3_600 + 120,
        24 * 3_600,
    );
    const TRADE_DATE_SESSION: (ExceptionBlockKind, i8, u32, u32) =
        (ExceptionBlockKind::Extended, 0, MIDNIGHT, 16 * 3_600);
    // The merged day's own opening blocks: the pre-holiday Friday's queue and
    // evening session for a Monday holiday, the Wednesday's for a Thursday one.
    let opening = |offset: i8| {
        [
            (
                ExceptionBlockKind::OrderEntry,
                offset,
                16 * 3_600 + 60,
                16 * 3_600 + 120,
            ),
            (
                ExceptionBlockKind::Extended,
                offset,
                16 * 3_600 + 120,
                24 * 3_600,
            ),
        ]
    };

    let mut checked = 0_usize;
    for (eve, holiday, trade_date) in MERGED_24X7_TRADE_DATES {
        let monday_holiday = day(holiday.0, holiday.1, holiday.2).weekday() == Weekday::Monday;
        let mut expected = Vec::new();
        if monday_holiday {
            // Friday 16:01/16:02 and Friday evening, then the Saturday
            // maintenance window with its queue and the Sunday session.
            expected.extend(opening(-4));
            expected.push((ExceptionBlockKind::Extended, -3, MIDNIGHT, 2 * 3_600));
            expected.push(SATURDAY_QUEUE);
            expected.push(SATURDAY_SESSION);
            expected.push(SUNDAY_SESSION);
        } else {
            expected.extend(opening(-2));
        }
        expected.push(HOLIDAY_SESSION);
        expected.push(HOLIDAY_QUEUE);
        expected.push(HOLIDAY_EVENING);
        expected.push(TRADE_DATE_SESSION);

        assert_eq!(
            declared_blocks(trade_date),
            expected,
            "{trade_date:?} (holiday {holiday:?}, opening {eve:?}): the row must state \
             the operator's own complete merged day"
        );
        assert!(
            declared_blocks(trade_date)
                .windows(2)
                .all(|pair| (pair[0].1, pair[0].2) <= (pair[1].1, pair[1].2)),
            "{trade_date:?}: the row's blocks are ordered by opening day then open time"
        );
        checked += 1;
    }
    assert_eq!(checked, 8, "the 24/7 era's merged trade dates");
}

/// The 24/7-era holiday's own 16:00-16:01 CT minute is traded, because CME
/// prints no `closed` event at 16:00 on those dates.
///
/// This is the acceptance question the captured bytes answer. The operator's
/// service prints `16:01 preopen; 16:02 open` and no `16:00 closed` on the eight
/// 24/7-era Monday and Thursday holidays, while printing the close on every
/// ordinary weekday of the reference week and on all seven of the era's Friday
/// holidays — so matching ran across the minute the ordinary week stops at, and
/// `is_open` must answer true there. The 16:01-16:02 CT Pre-Open stays
/// `order_entry`: it accepts orders and is not a session. The following trade
/// date keeps the ordinary window unchanged, so the fix widens by one minute and
/// no more.
#[test]
fn the_24x7_holidays_sixteen_hundred_minute_is_traded() {
    let calendar = crypto();
    let mut checked = 0_usize;

    for (_eve, holiday, trade_date) in MERGED_24X7_TRADE_DATES {
        let holiday_day = day(holiday.0, holiday.1, holiday.2);
        let trade_day = day(trade_date.0, trade_date.1, trade_date.2);
        assert_eq!(
            kind_on(holiday_day),
            Some(HolidayKind::Closed),
            "{holiday_day}: the holiday itself still keys the Closed row the roll reads"
        );
        match crypto().holiday_on(trade_day).map(Holiday::kind) {
            Some(HolidayKind::ReplacementBlocks(_)) => {}
            other => panic!("{trade_day} must carry a replacement row, got {other:?}"),
        }

        let sixteen = ct(holiday.0, holiday.1, holiday.2, 16, 0);
        // The whole minute the ordinary week breaks at, both ends included.
        for probe in [sixteen, sixteen + SignedDuration::from_secs(59)] {
            assert!(
                calendar
                    .is_open(probe)
                    .expect("the coverage contract must answer a covered date"),
                "the operator printed no 16:00 closed on {holiday_day}, so matching runs \
                 at {probe}"
            );
            assert_eq!(
                calendar
                    .trade_date(probe)
                    .expect("the coverage contract must answer a covered date"),
                Some(trade_day),
                "the minute carries the merged span's trade date at {probe}"
            );
        }

        // The Pre-Open queue is the operator's `16:01 preopen`: order entry, no
        // matching.
        let queue = ct(holiday.0, holiday.1, holiday.2, 16, 1);
        assert!(
            !calendar
                .is_open(queue)
                .expect("the coverage contract must answer a covered date"),
            "the 16:01-16:02 CT Pre-Open is an order-entry window at {queue}"
        );
        assert!(
            calendar
                .is_accepting_orders(queue)
                .expect("the coverage contract must answer a covered date"),
            "the Pre-Open accepts orders at {queue}"
        );
        assert!(
            calendar
                .is_open(ct(holiday.0, holiday.1, holiday.2, 16, 2))
                .expect("the coverage contract must answer a covered date"),
            "matching resumes at the operator's 16:02 open on {holiday_day}"
        );

        // Unchanged: the trade date's own 16:00 CT maintenance window, and the
        // instant before it.
        assert!(
            calendar
                .is_open(ct(trade_date.0, trade_date.1, trade_date.2, 15, 59))
                .expect("the coverage contract must answer a covered date"),
            "{trade_day} trades up to its own 16:00 CT close"
        );
        let close = ct(trade_date.0, trade_date.1, trade_date.2, 16, 0);
        assert!(
            !calendar
                .is_open(close)
                .expect("the coverage contract must answer a covered date"),
            "the trade date's own 16:00 CT final close is end-exclusive at {close}"
        );
        checked += 1;
    }
    assert_eq!(checked, 8, "the 24/7 era's merged trade dates");
}

/// The instants around the fix that must **not** move.
///
/// An ordinary 24/7 weekday keeps the 16:00-16:02 CT window: no matching from
/// 16:00, the queue at 16:01, matching from 16:02. A 24/7-era **Friday**
/// holiday keeps its printed `16:00 closed` and so keeps the same window. And
/// the Saturday maintenance window keeps its queue. If the merged rows' blocks
/// were stated a minute wide, this is the fence that fails.
#[test]
fn the_ordinary_24x7_windows_are_unchanged() {
    let calendar = crypto();

    for (label, y, m, d) in [
        ("an ordinary Tuesday", 2026, 10, 20),
        ("Christmas Day 2026, a Friday holiday", 2026, 12, 25),
    ] {
        assert!(
            !calendar
                .is_open(ct(y, m, d, 16, 0))
                .expect("the coverage contract must answer a covered date"),
            "{label}: the operator prints a 16:00 closed, so matching stops"
        );
        assert!(
            !calendar
                .is_open(ct(y, m, d, 16, 0) + SignedDuration::from_secs(59))
                .expect("the coverage contract must answer a covered date"),
            "{label}: the 16:00-16:01 CT minute stays closed"
        );
        assert!(
            calendar
                .is_accepting_orders(ct(y, m, d, 16, 1))
                .expect("the coverage contract must answer a covered date"),
            "{label}: the 16:01-16:02 CT Pre-Open still accepts orders"
        );
        assert!(
            !calendar
                .is_open(ct(y, m, d, 16, 1))
                .expect("the coverage contract must answer a covered date"),
            "{label}: the Pre-Open is never a session"
        );
        assert!(
            calendar
                .is_open(ct(y, m, d, 16, 2))
                .expect("the coverage contract must answer a covered date"),
            "{label}: matching resumes at 16:02 CT"
        );
    }

    // The era's Friday holiday settles no trade date of its own: every event it
    // prints carries the following Monday, and the crate rolls it there.
    assert_eq!(
        calendar
            .trade_date(ct(2026, 12, 25, 9, 0))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2026, 12, 28))
    );

    // The Saturday maintenance window and its queue are untouched.
    assert!(
        !calendar
            .is_open(ct(2026, 6, 6, 2, 0))
            .expect("the coverage contract must answer a covered date"),
        "the Saturday 02:00-04:00 CT maintenance window is unchanged"
    );
    assert!(
        calendar
            .is_accepting_orders(ct(2026, 6, 6, 3, 45))
            .expect("the coverage contract must answer a covered date"),
        "the Saturday 03:45-04:00 CT Pre-Open is unchanged"
    );
    assert!(
        !calendar
            .is_open(ct(2026, 6, 6, 3, 45))
            .expect("the coverage contract must answer a covered date"),
        "the Saturday Pre-Open is never a session"
    );
    assert!(
        calendar
            .is_open(ct(2026, 6, 6, 4, 0))
            .expect("the coverage contract must answer a covered date"),
        "Saturday matching resumes at 04:00 CT"
    );
}

// ---------------------------------------------------------------------------
// 7. Both edges of the coverage window.
// ---------------------------------------------------------------------------

/// Inside the window a date with no row is audited normal; outside it the table
/// has no answer at all, and must not silently extend to a neighbouring year's
/// holidays.
///
/// The date-aware side of that edge is a refusal, not an answer: 2018-12-25
/// precedes the 2025 floor and 2028-01-01 lies outside every audited window, so
/// each earns its own variant — and the detached snapshot answers the normal
/// week only for the post-floor one.
#[test]
fn the_coverage_window_has_two_hard_edges() {
    let calendar = crypto();
    let coverage = calendar
        .holiday_coverage()
        .expect("the family ships a holiday table");

    // The window opened at 2019-01-01 when the 2019-2021 wave shipped and
    // moved down to the 2017-12-17 launch when the 2026-10-15 market-data
    // work-up audited the launch-to-2018 span; the four declared spans are
    // contiguous, so the outer edges are what this fence pins and `windows()`
    // in the era sections below pins the split.
    assert_eq!(coverage.first(), day(2017, 12, 17));
    assert_eq!(coverage.last(), day(2028, 4, 14));
    assert!(coverage.contains(day(2017, 12, 17)));
    assert!(coverage.contains(day(2027, 12, 31)));
    assert!(!coverage.contains(day(2017, 12, 16)));
    assert!(!coverage.contains(day(2028, 1, 1)));

    assert_eq!(kind_on(day(2025, 1, 1)), Some(HolidayKind::Closed));
    assert_eq!(calendar.holiday_on(day(2024, 12, 31)), None);
    assert_eq!(calendar.holiday_on(day(2028, 1, 1)), None);
    // 2024-12-31 is inside the 2022-2024 span, so its `None` is an audited
    // normal date rather than silence — and Christmas 2024 is now a row.
    assert!(coverage.contains(day(2024, 12, 31)));
    assert_eq!(
        kind_on(day(2024, 12, 25)),
        Some(HolidayKind::Closed),
        "the 2022-2024 wave audits Christmas 2024"
    );

    // Christmas 2018 is a market-data-confirmed closure inside the first
    // audited window (2026-10-15): the day answers closed on the attached
    // identity while the detached grid keeps its ordinary week.
    let bare = calendar.without_holidays();
    for probe in [ct(2018, 12, 25, 9, 0), ct(2018, 12, 25, 12, 0)] {
        assert_eq!(
            calendar.is_open(probe),
            Ok(false),
            "{probe}: the closure answers closed"
        );
        assert!(
            bare.is_open(probe)
                .expect("the coverage contract must answer a covered date"),
            "{probe}: the detached grid keeps the ordinary week"
        );
        assert!(
            calendar
                .is_closed_trade_date(
                    probe.to_zoned_datetime(US_CENTRAL).date(),
                    SessionKind::Both
                )
                .expect("the coverage contract must answer a covered date"),
            "the 2018 classification answers: the window brackets the date"
        );
    }
    assert_eq!(
        calendar.holiday_on(day(2018, 12, 25)).map(Holiday::kind),
        Some(HolidayKind::Closed)
    );
    // The closure day's own evening serves the next trade date: the witnessed
    // 17:00 CT re-open answers (the closure-evening queue itself is
    // arrangement data the scalar Closed row does not carry, exactly as the
    // 2019+ closure rows it joins).
    assert_eq!(
        calendar.is_open(ct(2018, 12, 25, 17, 30)),
        Ok(true),
        "the 17:00 CT re-open serves the next trade date"
    );

    // One day past the window the attached identity refuses and the detached
    // calendar states the ordinary week.
    for probe in [ct(2028, 4, 15, 9, 0), ct(2028, 4, 15, 20, 0)] {
        assert!(
            calendar.is_open(probe).is_err_and(|error| matches!(
                error.kind(),
                CalendarQueryErrorKind::OutsideCoveredRange { .. }
            )),
            "{probe} is past the audited window"
        );
        assert!(
            bare.is_open(probe)
                .expect("the coverage contract must answer a covered date")
        );
    }
}

// ---------------------------------------------------------------------------
// `without_holidays` restores the pre-table answer.
// ---------------------------------------------------------------------------

/// The consumer's escape hatch detaches the table outright: no rows, no
/// coverage, and every query answers as it did before the family shipped one.
#[test]
fn without_holidays_restores_the_normal_week_answer() {
    let bare = crypto().without_holidays();

    assert_eq!(bare.holiday_coverage(), None);
    assert_eq!(bare.holiday_on(day(2025, 12, 25)), None);
    assert_eq!(bare.holiday_on(day(2026, 12, 25)), None);

    // Five-day era: the deleted Christmas day comes back.
    assert!(
        !crypto()
            .is_open(ct(2025, 12, 25, 9, 0))
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        bare.is_open(ct(2025, 12, 25, 9, 0))
            .expect("the coverage contract must answer a covered date")
    );
    assert_eq!(
        bare.trade_date(ct(2025, 12, 25, 9, 0))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2025, 12, 25))
    );

    // Five-day era: the clipped Independence Day runs to its normal 16:00 CT.
    assert!(
        !crypto()
            .is_open(ct(2025, 7, 4, 13, 0))
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        bare.is_open(ct(2025, 7, 4, 13, 0))
            .expect("the coverage contract must answer a covered date")
    );
    assert_eq!(
        bare.session_bounds(ct(2025, 7, 4, 13, 0))
            .expect("the coverage contract must answer a covered date")
            .map(|(_open, close)| close),
        Some(ct(2025, 7, 4, 16, 0))
    );

    // 24/7 era: the business-date roll stops rolling.
    assert_eq!(
        crypto()
            .trade_date(ct(2026, 12, 25, 9, 0))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2026, 12, 28))
    );
    assert_eq!(
        bare.trade_date(ct(2026, 12, 25, 9, 0))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2026, 12, 25))
    );
}

// ---------------------------------------------------------------------------
// The 2022-2024 rows, all inside the five-day era.
// ---------------------------------------------------------------------------

/// 12:45 CT, the Thanksgiving Friday and Christmas Eve early closes.
const ERA_TWELVE_FORTY_FIVE: u32 = 12 * 3_600 + 45 * 60;
/// 10:15 CT, the Good Friday early close read from the operator's own summary
/// sheet.
const ERA_TEN_FIFTEEN: u32 = 10 * 3_600 + 15 * 60;

/// Every row the 2022-2024 window ships, in table order: the venue-local trade
/// date, the kind with the instant the module's own `early_close(..)` payload
/// carries, and the tier beside the row.
///
/// This is the era-wide instant fence: the sweep below walks the whole window
/// and compares against this list row for row, so a dropped, added or moved
/// row fails as loudly as a wrong instant. A sample would let a slipped close
/// move unnoticed on the dates nobody probed.
const ERA_ROWS: &[((i16, i8, i8), HolidayKind, EvidenceTier)] = &[
    ((2022, 4, 15), HolidayKind::Closed, EvidenceTier::T1),
    (
        (2022, 11, 25),
        HolidayKind::EarlyClose {
            close_ssm: ERA_TWELVE_FORTY_FIVE,
        },
        EvidenceTier::T1,
    ),
    ((2022, 12, 26), HolidayKind::Closed, EvidenceTier::T1),
    ((2023, 1, 2), HolidayKind::Closed, EvidenceTier::T1),
    (
        (2023, 4, 7),
        HolidayKind::EarlyClose {
            close_ssm: 10 * 3_600 + 15 * 60,
        },
        EvidenceTier::T1,
    ),
    (
        (2023, 11, 24),
        HolidayKind::EarlyClose {
            close_ssm: ERA_TWELVE_FORTY_FIVE,
        },
        EvidenceTier::T1,
    ),
    ((2023, 12, 25), HolidayKind::Closed, EvidenceTier::T1),
    ((2024, 1, 1), HolidayKind::Closed, EvidenceTier::T1),
    ((2024, 3, 29), HolidayKind::Closed, EvidenceTier::T2),
    (
        (2024, 11, 29),
        HolidayKind::EarlyClose {
            close_ssm: ERA_TWELVE_FORTY_FIVE,
        },
        EvidenceTier::T2,
    ),
    (
        (2024, 12, 24),
        HolidayKind::EarlyClose {
            close_ssm: ERA_TWELVE_FORTY_FIVE,
        },
        EvidenceTier::T2,
    ),
    ((2024, 12, 25), HolidayKind::Closed, EvidenceTier::T2),
];

/// `ct` for a date the walk computed rather than spelled, so day arithmetic
/// cannot drift out of step with a hand-written tuple.
fn ct_on(date: Date, hour: u32, minute: u32) -> Timestamp {
    ct(date.year(), date.month(), date.day(), hour, minute)
}

fn day_before(date: Date) -> Date {
    date.checked_sub(elapsed_days(1))
        .expect("the era is far from the representable bound")
}

/// The ordinary 17:00 CT evening open that follows a closed trade date: this
/// civil date's own leg when the week has one, otherwise the Sunday evening
/// that opens the next week — the five-day grid closes over the weekend and has
/// no Friday-evening occurrence.
fn era_reopen_after_closure(date: Date) -> Timestamp {
    let reopen = if date.weekday() == Weekday::Friday {
        date.checked_add(elapsed_days(2))
            .expect("the era is far from the representable bound")
    } else {
        date
    };
    ct_on(reopen, 17, 0)
}

fn day_after(date: Date) -> Date {
    date.checked_add(elapsed_days(1))
        .expect("the era is far from the representable bound")
}

/// The era-wide sweep: every shipped date's kind, instant and tier, with both
/// sides of every moved boundary and the trading day's stated end derived from
/// the row itself.
///
/// The era precedes the 2025 floor, so each derived instant is fenced by the
/// refusal it earns — `BeforeSupportFloor` — instead of by the open state,
/// bounds or candle the crate used to state for it.
#[test]
fn era_2022_2024_sweeps_every_row_kind_tier_and_instant() {
    let calendar = crypto();
    let mut index = 0_usize;
    let (mut twelve_forty_five, mut ten_fifteen, mut closures, mut unsourced) =
        (0_usize, 0_usize, 0_usize, 0_usize);
    let mut date = day(2022, 1, 1);
    while date <= day(2024, 12, 31) {
        if let Some(row) = calendar.holiday_on(date) {
            let (expected, kind, tier) = ERA_ROWS[index];
            assert_eq!(
                (date.year(), date.month(), date.day()),
                expected,
                "the era's rows must ship in order, with none added"
            );
            assert_eq!(row.kind(), kind, "{date}");
            assert_eq!(row.tier(), tier, "{date}");
            match kind {
                HolidayKind::EarlyClose { close_ssm } => {
                    match close_ssm {
                        ERA_TWELVE_FORTY_FIVE => twelve_forty_five += 1,
                        ERA_TEN_FIFTEEN => ten_fifteen += 1,
                        other => panic!("{date}: the era ships no {other} CT close"),
                    }
                    let cutoff = ct_on(date, close_ssm / 3_600, (close_ssm % 3_600) / 60);
                    // The wrap that opened this trade date is clipped, not
                    // deleted, and it still carries the trade date.
                    assert!(
                        calendar
                            .is_open(ct_on(day_before(date), 17, 0))
                            .expect("the coverage contract must answer a covered date"),
                        "{date}"
                    );
                    assert!(
                        calendar
                            .is_open(ct_on(day_before(date), 19, 30))
                            .expect("the coverage contract must answer a covered date"),
                        "{date}"
                    );
                    assert_eq!(
                        calendar
                            .trade_date(ct_on(day_before(date), 18, 0))
                            .expect("the coverage contract must answer a covered date"),
                        Some(date),
                        "{date}"
                    );
                    // One second before the close is open; at it, closed.
                    assert!(
                        calendar
                            .is_open(cutoff - SignedDuration::from_secs(1))
                            .expect("the coverage contract must answer a covered date"),
                        "{date}"
                    );
                    assert!(
                        !calendar
                            .is_open(cutoff)
                            .expect("the coverage contract must answer a covered date"),
                        "{date}: end-exclusive"
                    );
                    // The trading day's bounds end at the printed instant.
                    assert_eq!(
                        calendar
                            .session_bounds(ct_on(date, 9, 0))
                            .expect("the coverage contract must answer a covered date"),
                        Some((ct_on(day_before(date), 17, 0), cutoff)),
                        "{date}"
                    );
                    assert_eq!(
                        calendar
                            .candle_end(ct_on(date, 9, 0), CalendarResolution::Daily)
                            .expect("the coverage contract must answer a covered date"),
                        Some(cutoff),
                        "{date}"
                    );
                    assert_eq!(
                        calendar
                            .trade_date(cutoff - SignedDuration::from_secs(1))
                            .expect("the coverage contract must answer a covered date"),
                        Some(date),
                        "{date}"
                    );
                }
                HolidayKind::Closed => closures += 1,
                HolidayKind::Unsourced => unsourced += 1,
                other => panic!("{date}: the era ships no {other:?}"),
            }
            index += 1;
        }
        date = date.tomorrow().expect("the era ends well before the bound");
    }
    assert_eq!(index, ERA_ROWS.len(), "every planned row ships");
    assert_eq!(
        (twelve_forty_five, ten_fifteen, closures, unsourced),
        (4, 1, 7, 0),
        "the era's shape"
    );
}

/// The five-day weekend roll on every closure: the trade date's whole trading
/// day goes, including the evening block that opened it, and the next session
/// the family offers is the ordinary 17:00 CT evening open — on a Friday closure
/// that is Sunday's leg into the next week's first trade date.
///
/// Every closure this era ships precedes the 2025 floor, so each of those
/// answers is refused now. The fence holds the trade-date refusal
/// (`OutsideCoveredRange`, from the withheld Pre-Open phase) and the floor
/// refusal beside it.
#[test]
fn era_2022_2024_closures_keep_the_five_day_weekend_roll() {
    let calendar = crypto();
    let mut closures = 0_usize;
    for (date, kind, _) in ERA_ROWS {
        if *kind != HolidayKind::Closed {
            continue;
        }
        closures += 1;
        let date = day(date.0, date.1, date.2);
        assert!(
            calendar
                .is_closed_trade_date(date, SessionKind::Both)
                .expect("the coverage contract must answer a covered date"),
            "{date}"
        );
        // The evening block that would have carried this trade date is gone,
        // and so is the trade date's own civil day.
        assert!(
            !calendar
                .is_open(ct_on(day_before(date), 17, 0))
                .expect("the coverage contract must answer a covered date"),
            "{date}"
        );
        assert!(
            !calendar
                .is_open(ct_on(day_before(date), 19, 30))
                .expect("the coverage contract must answer a covered date"),
            "{date}"
        );
        assert!(
            !calendar
                .is_open(ct_on(date, 9, 0))
                .expect("the coverage contract must answer a covered date"),
            "{date}"
        );
        assert!(
            !calendar
                .is_open(ct_on(date, 15, 59))
                .expect("the coverage contract must answer a covered date"),
            "{date}"
        );
        // No session holds this instant — the closure deleted the trade date —
        // and the five-day era serves no normal-week queue to date the probe
        // by, so the walk answers absence. The era's omitted queues are the
        // residual the 2026-10-04 convention discloses (#123), not a refusal.
        assert_eq!(
            calendar
                .trade_date(ct_on(date, 10, 0))
                .expect("the coverage contract must answer a covered date"),
            None,
            "{date}: the trade-date walk answers absence on the closed day"
        );

        let reopen = era_reopen_after_closure(date);
        assert_eq!(
            calendar
                .next_session_open_after(ct_on(date, 10, 0))
                .expect("the coverage contract must answer a covered date"),
            Some(reopen),
            "{date}: the next session is the ordinary evening open"
        );
        // A Friday closure takes the whole civil day; a Monday one leaves its
        // own evening leg, which opens the next trade date.
        assert_eq!(
            calendar
                .is_closed_all_day_on(date, SessionKind::Both)
                .expect("the coverage contract must answer a covered date"),
            date.weekday() == Weekday::Friday,
            "{date}"
        );
        if reopen == ct_on(date, 17, 0) {
            assert_eq!(
                calendar
                    .trade_date(reopen)
                    .expect("the coverage contract must answer a covered date"),
                Some(day_after(date)),
                "{date}"
            );
        }
    }
    assert_eq!(closures, 7, "the era's closures");
}

/// The era's four early closes are 12:45 CT, all on days that opened the
/// previous evening at 17:00 CT, and each deletes the rest of the ordinary
/// 17:00-16:00 CT grid up to the next 17:00 open.
///
/// The rows' payloads are fenced as before; the grid consequences are refused,
/// because the era precedes the 2025 floor. The plain-Friday tail of the test
/// is refused the same way.
#[test]
fn era_2022_2024_early_closes_are_twelve_forty_five_central() {
    let calendar = crypto();

    for date in [
        (2022, 11, 25),
        (2023, 11, 24),
        (2024, 11, 29),
        (2024, 12, 24),
    ] {
        assert_eq!(
            calendar
                .holiday_on(day(date.0, date.1, date.2))
                .map(Holiday::kind),
            Some(HolidayKind::EarlyClose {
                close_ssm: ERA_TWELVE_FORTY_FIVE
            }),
            "{date:?}"
        );
        // The ordinary 16:00 CT final close is not reached.
        assert!(
            !calendar
                .is_open(ct(date.0, date.1, date.2, 16, 0))
                .expect("the coverage contract must answer a covered date"),
            "{date:?}"
        );
        assert!(
            !calendar
                .is_open(ct(date.0, date.1, date.2, 13, 0))
                .expect("the coverage contract must answer a covered date"),
            "{date:?}"
        );
        assert!(
            calendar
                .is_open(ct(date.0, date.1, date.2, 12, 44))
                .expect("the coverage contract must answer a covered date"),
            "{date:?}"
        );
    }

    // The era's weekend roll on a plain Friday: the 16:00 CT close ends the
    // trade date, no evening block follows, and Sunday 17:00 CT opens Monday.
    assert!(
        calendar
            .is_open(ct(2022, 4, 14, 15, 59))
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        !calendar
            .is_open(ct(2022, 4, 14, 16, 0))
            .expect("the coverage contract must answer a covered date")
    );
    assert_eq!(
        calendar
            .trade_date(ct(2022, 4, 14, 15, 59))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2022, 4, 14))
    );
    assert!(
        !calendar
            .is_open(ct(2022, 4, 15, 17, 0))
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        !calendar
            .is_open(ct(2022, 4, 16, 12, 0))
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        !calendar
            .is_open(ct(2022, 4, 17, 12, 0))
            .expect("the coverage contract must answer a covered date")
    );
    assert!(
        calendar
            .is_open(ct(2022, 4, 17, 17, 0))
            .expect("the coverage contract must answer a covered date")
    );
    assert_eq!(
        calendar
            .trade_date(ct(2022, 4, 17, 17, 0))
            .expect("the coverage contract must answer a covered date"),
        Some(day(2022, 4, 18))
    );
}

/// Asserts what an `Unsourced` row still states and what it can no longer
/// state.
///
/// The row itself is unchanged: the date ships as `Unsourced`, at its recorded
/// tier, so the table expressly withholds a scheduling claim. The observable
/// neutrality this helper used to fence — "every query answers exactly as the
/// detached calendar does" — is gone, because the date precedes the 2025 floor
/// and every date-aware query about it is refused, on the identity and on the
/// detached snapshot alike.
fn assert_unsourced_changes_nothing(date: Date, row: Holiday, tier: EvidenceTier) {
    let calendar = crypto();
    let detached = calendar.without_holidays();
    assert_eq!(row.kind(), HolidayKind::Unsourced, "{date}");
    assert_eq!(row.tier(), tier, "{date}");
    // The withheld row contributes no clip, so the detached grid keeps the
    // ordinary week; the attached identity refuses the date and every
    // derivation that reads it as `UnresolvedGap` — never as a claimed
    // closure. The date-keyed closure question is asked *about* the date, so
    // it refuses on a withheld weekend too (issue #107's explicit day gate).
    if matches!(date.weekday(), Weekday::Saturday | Weekday::Sunday) {
        // A withheld weekend is still withheld (issue #107's explicit day
        // gate): the closure question is asked *about* the date, so the
        // attached identity refuses it rather than letting the normal week
        // describe a day its row withholds — an unknown date is never a
        // market closure. The detached grid keeps its NormalWeekOnly
        // relaxation and answers from the sourced week, whose weekends
        // carry no session for this family.
        assert!(
            calendar
                .is_closed_trade_date(date, SessionKind::Both)
                .is_err_and(|error| matches!(
                    error.kind(),
                    CalendarQueryErrorKind::UnresolvedGap { .. }
                )),
            "{date}: a withheld date is refused, never reported closed"
        );
        assert!(
            detached
                .is_closed_trade_date(date, SessionKind::Both)
                .expect("the detached grid keeps its normal-week relaxation"),
            "{date}"
        );
    } else {
        assert!(
            calendar
                .is_closed_trade_date(date, SessionKind::Both)
                .is_err_and(|error| matches!(
                    error.kind(),
                    CalendarQueryErrorKind::UnresolvedGap { .. }
                )),
            "{date}: a withheld date is never reported closed"
        );
    }
    for probe in [
        ct_on(day_before(date), 18, 0),
        ct_on(date, 9, 0),
        ct_on(date, 15, 59),
        ct_on(date, 18, 0),
    ] {
        // Where the attached identity answers it answers exactly the ordinary
        // week; where its derivation reads the withheld date it refuses as a
        // coverage error — never as a claimed closure.
        let detached_open = detached
            .is_open(probe)
            .expect("the coverage contract must answer a covered date");
        match calendar.is_open(probe) {
            Ok(answered) => assert_eq!(
                answered, detached_open,
                "{probe}: the row changes no answer"
            ),
            Err(error) => assert!(
                matches!(
                    error.kind(),
                    CalendarQueryErrorKind::UnresolvedGap { .. }
                        | CalendarQueryErrorKind::OutsideCoveredRange { .. }
                ),
                "{probe}: {error} is not a coverage refusal"
            ),
        }
    }
}

#[test]
fn era_2022_2024_the_confirmed_normal_date_ships_no_row() {
    let calendar = crypto();
    // 2023-01-16 was the era's one remaining `Unsourced` row until the
    // 2026-10-15 (UTC) market-data confirmation witnessed the family trading
    // its ordinary Monday, so the row is removed and the date is audited
    // normal: it ships no row and answers.
    let date = day(2023, 1, 16);
    assert_eq!(calendar.holiday_on(date), None, "{date} is audited normal");
    assert!(
        !calendar
            .is_closed_trade_date(date, SessionKind::Both)
            .expect("the coverage contract must answer a covered date"),
        "{date} is a trading day"
    );
}

/// The 2022-2024 span is the second of the three declared windows, and the
/// pre-2019 interval below it stays unaudited. (The 2019-2021 span this test
/// used to fence became a window of its own when that wave shipped; the
/// section below fences it.)
///
/// The unaudited 2018 dates used to answer from the pure normal week; they
/// precede the 2025 floor, so the identity and the detached snapshot both
/// refuse them and the equality that once held is replaced by the shared
/// refusal.
#[test]
fn era_2022_2024_window_sits_second_and_the_pre_2019_interval_is_unaudited() {
    let calendar = crypto();
    let bare = calendar.without_holidays();
    let coverage = calendar
        .holiday_coverage()
        .expect("the family ships a table");

    assert_eq!(
        coverage.windows(),
        vec![
            (day(2017, 12, 17), day(2018, 12, 31)),
            (day(2019, 1, 1), day(2021, 12, 31)),
            (day(2022, 1, 1), day(2024, 12, 31)),
            (day(2025, 1, 1), day(2027, 12, 31)),
            (day(2028, 1, 17), day(2028, 1, 18)),
            (day(2028, 2, 21), day(2028, 2, 22)),
            (day(2028, 4, 13), day(2028, 4, 14)),
        ]
    );
    assert!(coverage.contains(day(2022, 1, 1)));
    assert!(coverage.contains(day(2024, 12, 31)));
    assert!(coverage.contains(day(2021, 12, 31)));
    assert_eq!(calendar.holiday_on(day(2022, 1, 1)), None);
    assert_eq!(calendar.holiday_on(day(2024, 12, 31)), None);

    // Since the 2026-10-15 market-data work-up the launch-to-2018 span is the
    // first audited window: both 2018 closures answer inside it.
    for date in [(2018, 1, 1), (2018, 12, 25)] {
        assert!(coverage.contains(day(date.0, date.1, date.2)), "{date:?}");
        assert_eq!(
            calendar
                .holiday_on(day(date.0, date.1, date.2))
                .map(Holiday::kind),
            Some(HolidayKind::Closed),
            "{date:?}"
        );
    }
    // Christmas 2018 answers closed inside the window while the detached grid
    // keeps its ordinary week, and Christmas Eve's witnessed 12:15 CT final
    // close leaves no evening session until the closure day's own 17:00 CT
    // re-open for the following trade date.
    for probe in [ct(2018, 12, 25, 9, 0), ct(2018, 12, 24, 18, 0)] {
        assert_eq!(
            calendar.is_open(probe),
            Ok(false),
            "{probe}: the closure and the early-closed eve answer closed"
        );
        assert!(
            bare.is_open(probe)
                .expect("the coverage contract must answer a covered date"),
            "{probe}: the detached grid keeps the ordinary week"
        );
    }
    assert!(
        calendar
            .is_closed_trade_date(day(2018, 12, 25), SessionKind::Both)
            .expect("the coverage contract must answer a covered date"),
        "the 2018 classification answers: the window brackets the date"
    );
}

// ---------------------------------------------------------------------------
// The 2019-2021 rows, all inside the five-day era.
// ---------------------------------------------------------------------------

/// 12:45 CT, the Thanksgiving Friday close of **2021-11-26**: the one date CME
/// moves this family half an hour later than the rest of the complex's 12:15 CT.
/// The wave-3 constant of the same name and value is the 2022-2024 era's own.
/// The era-wide sweep: every row the 2019-2021 window ships, read from the
/// module rather than copied beside it, with both sides of every instant it
/// states.
///
/// The walk covers the whole window, so a dropped or added row fails on the
/// era's total, a moved instant fails on the count for the instant it moved
/// from or to, and a kind this family does not ship fails outright. Both sides
/// of an early close's instant, and the trade date and opening leg of a
/// closure, are still derived from the row and fenced — but the era precedes
/// the 2025 floor, so what they assert is the refusal, except for the trade
/// date, which the withheld Pre-Open phase refuses as `OutsideCoveredRange`.

#[test]
fn era_2019_2021_sweeps_every_shipped_row_kind_and_instant() {
    let calendar = crypto();
    let (mut early_closes, mut closures, mut unsourced) = (0_usize, 0, 0);
    let mut rows = 0_usize;
    let mut date = day(2019, 1, 1);
    while date <= day(2021, 12, 31) {
        if let Some(row) = calendar.holiday_on(date) {
            assert_eq!(row.tier(), EvidenceTier::T1, "{date}");
            assert!(!row.document_id().is_empty(), "{date} cites no artifact");
            match row.kind() {
                HolidayKind::EarlyClose { close_ssm } => {
                    early_closes += 1;
                    let cutoff = ct_on(date, close_ssm / 3_600, (close_ssm % 3_600) / 60);
                    // The block that opened this trade date is clipped, not
                    // deleted, and it still carries the trade date.
                    assert!(
                        calendar
                            .is_open(ct_on(day_before(date), 17, 0))
                            .expect("must answer"),
                        "{date}"
                    );
                    assert!(
                        calendar
                            .is_open(ct_on(day_before(date), 19, 30))
                            .expect("must answer"),
                        "{date}"
                    );
                    assert_eq!(
                        calendar
                            .trade_date(ct_on(day_before(date), 18, 0))
                            .expect("must answer"),
                        Some(date),
                        "{date}"
                    );
                    // One second before the close is open; at it, closed.
                    assert!(
                        calendar
                            .is_open(cutoff - SignedDuration::from_secs(1))
                            .expect("must answer"),
                        "{date}"
                    );
                    assert!(
                        !calendar.is_open(cutoff).expect("must answer"),
                        "{date}: end-exclusive"
                    );
                    // The trading day's bounds end at the printed instant, and
                    // so does the daily candle. The probe sits just inside the
                    // session: on the 08:15 Good Friday close an ordinary
                    // 09:00 CT probe would already be past the cutoff.
                    let inside = cutoff - SignedDuration::from_mins(1);
                    assert_eq!(
                        calendar.session_bounds(inside).expect("must answer"),
                        Some((ct_on(day_before(date), 17, 0), cutoff)),
                        "{date}"
                    );
                    assert_eq!(
                        calendar
                            .candle_end(inside, CalendarResolution::Daily)
                            .expect("must answer"),
                        Some(cutoff),
                        "{date}"
                    );
                    assert_eq!(
                        calendar
                            .trade_date(cutoff - SignedDuration::from_secs(1))
                            .expect("must answer"),
                        Some(date),
                        "{date}"
                    );
                }
                HolidayKind::Closed => {
                    closures += 1;
                    // 2019-01-01's derivations read 2018-12-31, a one-flank
                    // bridged date whose session facts answer since the
                    // 2026-10-07 ruling (#296), so every closure of the era
                    // answers from its own row beside the sourced derivation.
                    assert!(
                        calendar
                            .is_closed_trade_date(date, SessionKind::Both)
                            .expect("must answer"),
                        "{date}"
                    );

                    // The evening block that would have carried this trade date
                    // is gone, and so is the trade date's own session. The
                    // 2019-01-01 probes read 2018-12-31, a one-flank bridged
                    // date whose session facts answer since the 2026-10-07
                    // ruling (#296), so every closure's probes answer.
                    for (probe_day, hour, minute) in [
                        (day_before(date), 17, 0),
                        (day_before(date), 19, 30),
                        (date, 9, 0),
                        (date, 15, 59),
                    ] {
                        assert!(
                            !calendar
                                .is_open(ct_on(probe_day, hour, minute))
                                .expect("must answer"),
                            "{date}"
                        );
                    }
                    // The era serves no normal-week queue for the
                    // no-session trade-date probe to date by — the
                    // omitted queues are the residual the 2026-10-04
                    // convention discloses (#123) — so the walk answers
                    // absence on this era too, 2019-01-01 included now that
                    // its eve answers (the 2026-10-07 ruling, #296).
                    assert_eq!(
                        calendar
                            .trade_date(ct_on(date, 10, 0))
                            .expect("the coverage contract must answer a covered date"),
                        None,
                        "{date}: the trade-date walk answers absence"
                    );
                }
                HolidayKind::Unsourced => unsourced += 1,
                other => panic!("{date}: this era ships no {other:?}"),
            }
            rows += 1;
        }
        date = date.tomorrow().expect("the era ends well before the bound");
    }
    assert_eq!(rows, 33, "the era's rows");
    assert_eq!(
        (early_closes, closures, unsourced),
        (25, 8, 0),
        "the era's shape"
    );
}

/// Every `Unsourced` row the era ships: the row states that the date was
/// audited, makes no scheduling claim, and clips nothing. The era ships none
/// now — the Juneteenth dates the 2019-2021 wave used to withhold are audited
/// normal and ship no row at all — so the walk fences their absence and the
/// three dates are asserted rowless directly.
///
/// Any row that did ship would precede the 2025 floor, so the queries that used
/// to demonstrate neutrality would refuse it instead;
/// `assert_unsourced_changes_nothing` states what survives and why.
#[test]
fn era_2019_2021_unsourced_rows_change_no_answer() {
    let calendar = crypto();
    let mut checked = 0_usize;
    let mut date = day(2019, 1, 1);
    while date <= day(2021, 12, 31) {
        if let Some(row) = calendar.holiday_on(date)
            && row.kind() == HolidayKind::Unsourced
        {
            assert_unsourced_changes_nothing(date, row, EvidenceTier::T1);
            checked += 1;
        }
        date = date.tomorrow().expect("the era ends well before the bound");
    }
    assert_eq!(checked, 0, "the era's `Unsourced` rows");
    for date in [(2019, 6, 19), (2020, 6, 19), (2021, 6, 19)] {
        assert_eq!(
            calendar.holiday_on(day(date.0, date.1, date.2)),
            None,
            "{date:?} is audited normal and ships no row"
        );
    }
}

/// The era is its own declared window: 2019-01-01 and 2021-12-31 are inside
/// it, while 2018-12-31 and 2022-01-01 lie outside it and belong to the
/// unaudited interval below the table and to the 2022-2024 wave above it.
///
/// The window and its rows are unchanged. Its last day is no longer answered,
/// though: 2021-12-31 precedes the 2025 floor, so the date-aware question takes
/// the explicit refusal rather than a normal-week answer.
#[test]
fn era_2019_2021_window_edges_answer_as_the_module_declares() {
    let calendar = crypto();
    let coverage = calendar
        .holiday_coverage()
        .expect("globex_cryptocurrency ships a table");
    let era = (day(2019, 1, 1), day(2021, 12, 31));

    assert!(
        coverage.windows().contains(&era),
        "the 2019-2021 window is declared as a window of its own"
    );
    let inside = |date: Date| era.0 <= date && date <= era.1;
    assert!(inside(day(2019, 1, 1)));
    assert!(inside(day(2021, 12, 31)));
    assert!(
        !inside(day(2018, 12, 31)),
        "2018-12-31 lies below the table's first window"
    );
    assert!(
        !inside(day(2022, 1, 1)),
        "2022-01-01 belongs to the 2022-2024 wave, not to this era"
    );

    // The era's own edges answer for themselves: its first day is the shipped
    // New Year closure, and its last is an ordinary Friday this table audited.
    assert_eq!(
        calendar.holiday_on(day(2019, 1, 1)).map(Holiday::kind),
        Some(HolidayKind::Closed)
    );
    assert_eq!(calendar.holiday_on(day(2021, 12, 31)), None);
    assert!(
        calendar
            .is_open(ct(2021, 12, 31, 9, 0))
            .expect("the coverage contract must answer a covered date")
    );
    // The neighbouring dates carry no row of this era.
    assert_eq!(calendar.holiday_on(day(2018, 12, 31)), None);
    assert_eq!(calendar.holiday_on(day(2022, 1, 1)), None);
}

/// The family's coverage names its windows in order, and the 2019-2021 window
/// is one of them: every row the era ships lies inside it, and no row ships on
/// the era's outer neighbours.
#[test]
fn era_2019_2021_window_is_declared_in_order_and_bounds_every_row() {
    let calendar = crypto();
    let coverage = calendar
        .holiday_coverage()
        .expect("globex_cryptocurrency ships a table");

    assert_eq!(
        coverage.windows(),
        vec![
            (day(2017, 12, 17), day(2018, 12, 31)),
            (day(2019, 1, 1), day(2021, 12, 31)),
            (day(2022, 1, 1), day(2024, 12, 31)),
            (day(2025, 1, 1), day(2027, 12, 31)),
            (day(2028, 1, 17), day(2028, 1, 18)),
            (day(2028, 2, 21), day(2028, 2, 22)),
            (day(2028, 4, 13), day(2028, 4, 14)),
        ]
    );

    // Every shipped row of the era is inside the era's own window: the walk
    // reads the module, and the declared window is what must contain it.
    let mut rows = 0_usize;
    let mut date = day(2019, 1, 1);
    while date <= day(2021, 12, 31) {
        if calendar.holiday_on(date).is_some() {
            assert!(coverage.contains(date), "{date} ships outside its window");
            rows += 1;
        }
        date = date.tomorrow().expect("the era ends well before the bound");
    }
    assert_eq!(rows, 33, "the era's rows");
    for probe in [day(2018, 12, 31), day(2022, 1, 1)] {
        assert_eq!(calendar.holiday_on(probe), None, "{probe}");
    }
}

/// The 2019-2021 rows as the block records them: date, kind and tier in order,
/// handwritten here rather than read back from the module. The era-wide sweep
/// counts kinds and instants, which a row moved to another audited date with
/// the same kind and instant would leave unchanged; this pins the date set
/// itself, in the order `holiday_on` must answer it.
const ERA_2019_2021_ROWS: &[((i16, i8, i8), HolidayKind, EvidenceTier)] = &[
    ((2019, 1, 1), HolidayKind::Closed, EvidenceTier::T1),
    (
        (2019, 1, 21),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2019, 2, 18),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    ((2019, 4, 19), HolidayKind::Closed, EvidenceTier::T1),
    (
        (2019, 5, 27),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2019, 7, 3),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600 + 15 * 60,
        },
        EvidenceTier::T1,
    ),
    (
        (2019, 7, 4),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2019, 9, 2),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2019, 11, 28),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2019, 11, 29),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600 + 15 * 60,
        },
        EvidenceTier::T1,
    ),
    (
        (2019, 12, 24),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600 + 15 * 60,
        },
        EvidenceTier::T1,
    ),
    ((2019, 12, 25), HolidayKind::Closed, EvidenceTier::T1),
    ((2020, 1, 1), HolidayKind::Closed, EvidenceTier::T1),
    (
        (2020, 1, 20),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2020, 2, 17),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    ((2020, 4, 10), HolidayKind::Closed, EvidenceTier::T1),
    (
        (2020, 5, 25),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2020, 7, 3),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2020, 9, 7),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2020, 11, 26),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2020, 11, 27),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600 + 15 * 60,
        },
        EvidenceTier::T1,
    ),
    (
        (2020, 12, 24),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600 + 15 * 60,
        },
        EvidenceTier::T1,
    ),
    ((2020, 12, 25), HolidayKind::Closed, EvidenceTier::T1),
    ((2021, 1, 1), HolidayKind::Closed, EvidenceTier::T1),
    (
        (2021, 1, 18),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2021, 2, 15),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2021, 4, 2),
        HolidayKind::EarlyClose {
            close_ssm: 8 * 3_600 + 15 * 60,
        },
        EvidenceTier::T1,
    ),
    (
        (2021, 5, 31),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2021, 7, 5),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2021, 9, 6),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2021, 11, 25),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600,
        },
        EvidenceTier::T1,
    ),
    (
        (2021, 11, 26),
        HolidayKind::EarlyClose {
            close_ssm: 12 * 3_600 + 45 * 60,
        },
        EvidenceTier::T1,
    ),
    ((2021, 12, 24), HolidayKind::Closed, EvidenceTier::T1),
];

/// The era's audited date, kind and tier set, in order.
#[test]
fn era_2019_2021_rows_are_the_audited_date_kind_and_tier_set() {
    let calendar = crypto();
    let mut index = 0_usize;
    let mut date = day(2019, 1, 1);
    while date <= day(2021, 12, 31) {
        if let Some(row) = calendar.holiday_on(date) {
            let (expected, kind, tier) = *ERA_2019_2021_ROWS.get(index).unwrap_or_else(|| {
                panic!("{date}: a row ships in the 2019-2021 window that the block does not record")
            });
            assert_eq!(
                (date.year(), date.month(), date.day()),
                expected,
                "the 2019-2021 rows must ship in order, with none added"
            );
            assert_eq!(row.kind(), kind, "{date}");
            assert_eq!(row.tier(), tier, "{date}");
            index += 1;
        }
        date = date.tomorrow().expect("the era ends well before the bound");
    }
    assert_eq!(index, ERA_2019_2021_ROWS.len(), "every recorded row ships");
}

/// The January 23 multicast migration (#446) uses the ordinary Saturday break.
#[test]
fn january_2027_market_data_migration_preserves_saturdays_cryptocurrency_session() {
    let calendar = crypto();
    let monday = day(2027, 1, 25);
    let pause = ct(2027, 1, 23, 2, 0);
    let queue = ct(2027, 1, 23, 3, 45);
    let open = ct(2027, 1, 23, 4, 0);
    let second = SignedDuration::from_secs(1);

    assert_eq!(calendar.holiday_on(monday), None);
    assert_eq!(calendar.trade_date(pause - second), Ok(Some(monday)));
    assert_eq!(calendar.is_open(pause - second), Ok(true));
    assert_eq!(calendar.session_state(pause), Ok(SessionState::Maintenance));
    assert_eq!(calendar.is_accepting_orders(queue - second), Ok(false));
    assert_eq!(calendar.is_order_entry_only(queue), Ok(true));
    assert_eq!(calendar.is_open(open - second), Ok(false));
    assert_eq!(calendar.is_open(open), Ok(true));
    assert_eq!(calendar.trade_date(open), Ok(Some(monday)));
}

/// CME's complete service windows assign extended-maintenance Saturdays to
/// the following Monday and state the last fifteen minutes as Pre-Open.
#[test]
fn saturday_maintenance_rows_preserve_the_weekend_and_exact_queues() {
    let calendar = crypto();
    for (saturday, friday, monday, preopen, reopen, closed_state) in [
        (
            (10, 3),
            (10, 2),
            (10, 5),
            (4, 45),
            (5, 0),
            SessionState::Maintenance,
        ),
        (
            (10, 24),
            (10, 23),
            (10, 26),
            (15, 15),
            (15, 30),
            SessionState::Closed,
        ),
        (
            (10, 31),
            (10, 30),
            (11, 2),
            (4, 45),
            (5, 0),
            SessionState::Maintenance,
        ),
        (
            (12, 12),
            (12, 11),
            (12, 14),
            (7, 45),
            (8, 0),
            SessionState::Closed,
        ),
    ] {
        let trade_date = day(2026, monday.0, monday.1);
        let row = calendar
            .holiday_on(trade_date)
            .expect("a sourced replacement row");
        assert_eq!(row.tier(), EvidenceTier::T2);
        assert!(matches!(row.kind(), HolidayKind::ReplacementBlocks(_)));
        let before = ct(2026, saturday.0, saturday.1, 1, 59);
        assert_eq!(calendar.is_open(before), Ok(true));
        assert_eq!(calendar.trade_date(before), Ok(Some(trade_date)));
        let closed = ct(2026, saturday.0, saturday.1, 2, 0);
        assert_eq!(calendar.is_open(closed), Ok(false));
        assert_eq!(calendar.session_state(closed), Ok(closed_state));
        assert_eq!(calendar.is_accepting_orders(closed), Ok(false));
        let queue = ct(2026, saturday.0, saturday.1, preopen.0, preopen.1);
        assert_eq!(
            calendar.is_accepting_orders(queue - SignedDuration::from_secs(1)),
            Ok(false)
        );
        assert_eq!(calendar.is_order_entry_only(queue), Ok(true));
        assert_eq!(calendar.is_open(queue), Ok(false));
        assert_eq!(calendar.session_state(queue), Ok(SessionState::OrderEntry));
        let open = ct(2026, saturday.0, saturday.1, reopen.0, reopen.1);
        assert_eq!(
            calendar.is_order_entry_only(open - SignedDuration::from_secs(1)),
            Ok(true)
        );
        assert_eq!(
            calendar.is_open(open - SignedDuration::from_secs(1)),
            Ok(false)
        );
        assert_eq!(calendar.is_open(open), Ok(true));
        assert_eq!(calendar.trade_date(open), Ok(Some(trade_date)));
        assert_eq!(calendar.next_session_open_after(closed), Ok(Some(open)));
        assert_eq!(
            calendar.candle_end(open, CalendarResolution::Daily),
            Ok(Some(ct(2026, monday.0, monday.1, 16, 0))),
        );
        let friday_queue = ct(2026, friday.0, friday.1, 16, 1);
        assert_eq!(calendar.is_order_entry_only(friday_queue), Ok(true));
        assert_eq!(
            calendar.is_open(friday_queue + SignedDuration::from_mins(1)),
            Ok(true)
        );
        let monday_close = ct(2026, monday.0, monday.1, 16, 0);
        assert_eq!(
            calendar.is_open(monday_close - SignedDuration::from_secs(1)),
            Ok(true)
        );
        assert_eq!(calendar.is_open(monday_close), Ok(false));
        assert_eq!(
            calendar.is_order_entry_only(monday_close + SignedDuration::from_mins(1)),
            Ok(true)
        );
        assert_eq!(
            calendar.is_open(monday_close + SignedDuration::from_mins(2)),
            Ok(true)
        );
    }
}

/// A replacement covering the US clock change includes both copies of the
/// repeated Sunday hour and restores the standard Saturday queue next week.
#[test]
fn october_31_replacement_covers_both_dst_fold_instants_and_restores_the_week() {
    let calendar = crypto();
    for fold in [
        local_opt(&UTC, (2026, 11, 1), (6, 30, 0)).expect("valid UTC instant"),
        local_opt(&UTC, (2026, 11, 1), (7, 30, 0)).expect("valid UTC instant"),
    ] {
        assert_eq!(calendar.is_open(fold), Ok(true));
        assert_eq!(calendar.trade_date(fold), Ok(Some(day(2026, 11, 2))));
    }
    assert_eq!(
        calendar.is_order_entry_only(ct(2026, 11, 7, 3, 45)),
        Ok(true)
    );
    assert_eq!(calendar.is_open(ct(2026, 11, 7, 4, 0)), Ok(true));
    let inside_exception = ct(2026, 10, 31, 4, 30);
    assert!(
        exchange_hours::hours_for_market_hours_key(
            MarketHoursKey::GlobexCryptocurrency,
            inside_exception,
        )
        .is_open(inside_exception),
        "a detached normal-week snapshot has no date exceptions"
    );
    assert_eq!(calendar.is_open(inside_exception), Ok(false));
}

#[test]
fn the_2028_rows_carry_their_sourced_kinds() {
    let calendar = crypto();
    assert_eq!(
        calendar.holiday_on(day(2028, 1, 17)).map(Holiday::kind),
        Some(HolidayKind::Closed)
    );
    assert_eq!(
        calendar.holiday_on(day(2028, 4, 14)).map(Holiday::kind),
        Some(HolidayKind::Closed)
    );
}
