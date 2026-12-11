// SPDX-License-Identifier: MIT-0

//! Nasdaq Stock Market current snapshot and sourced historical contracts.

use super::prelude::*;
use crate::support::PROFILE_INSTANT;
use jiff::SignedDuration;

#[test]
fn nasdaq_bx_current_snapshot_uses_texas_0700_to_1900_hours() {
    // Nasdaq's current system-hours sheet names the venue Nasdaq Texas after
    // its 2026 rename. The crate intentionally preserves the stable BX wire
    // identity while using the operator's 07:00–19:00 ET schedule.
    // https://www.nasdaqtrader.com/content/technicalsupport/nasdaq_sys_hours.pdf
    let hours = hours_for_exchange(Exchange::NasdaqBx, PROFILE_INSTANT);
    let monday = (2026, 4, 20);

    assert!(!hours.is_open(et(monday, (6, 59, 59))));
    assert!(hours.is_open_extended(et(monday, (7, 0, 0))));
    assert!(hours.is_open_regular(et(monday, (9, 30, 0))));
    assert!(hours.is_open_extended(et(monday, (18, 59, 59))));
    assert!(!hours.is_open(et(monday, (19, 0, 0))));
    assert!(!hours.is_open(et((2026, 4, 25), (12, 0, 0))));
    assert_eq!(
        serde_json::to_string(&Exchange::NasdaqBx).unwrap(),
        "\"nasdaq_bx\""
    );
}

#[test]
fn nasdaq_psx_current_snapshot_uses_0800_to_1700_hours() {
    // PSX Rule 3100 defines System Hours 08:00–17:00 ET, with Market Hours
    // 09:30–16:00 ET.
    // https://listingcenter.nasdaq.com/rulebook/phlx/rules/phlx-psx-legacy-3000
    let hours = hours_for_exchange(Exchange::NasdaqPsx, PROFILE_INSTANT);
    let monday = (2026, 4, 20);

    assert!(!hours.is_open(et(monday, (7, 59, 59))));
    assert!(hours.is_open_extended(et(monday, (8, 0, 0))));
    assert!(hours.is_open_regular(et(monday, (9, 30, 0))));
    assert!(hours.is_open_extended(et(monday, (16, 59, 59))));
    assert!(!hours.is_open(et(monday, (17, 0, 0))));
    assert!(!hours.is_open(et((2026, 4, 25), (12, 0, 0))));
    assert_eq!(
        serde_json::to_string(&Exchange::NasdaqPsx).unwrap(),
        "\"nasdaq_psx\""
    );
}

#[test]
fn nasdaq_0400_premarket_started_on_2013_03_18() {
    // Nasdaq Equity Trader Alert 2013-21 explicitly moved the pre-market open
    // from 07:00 to 04:00 ET on Monday 2013-03-18; the operator's own
    // SR-NASDAQ-2013-033 filing marks Rule 4120(b)(4)(B)'s in-force "[7:00]"
    // text and states the same implementation day.
    // https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2013-21
    // https://listingcenter.nasdaq.com/assets/rulebook/nasdaq/filings/SR-NASDAQ-2013-033.pdf
    let cutover = et((2013, 3, 18), (0, 0, 0));
    let before = hours_for_exchange(Exchange::Nasdaq, cutover - SignedDuration::from_secs(1));
    let after = hours_for_exchange(Exchange::Nasdaq, cutover);

    assert!(!before.is_open(et((2013, 3, 18), (6, 59, 59))));
    assert!(before.is_open_extended(et((2013, 3, 18), (7, 0, 0))));
    assert!(!after.is_open(et((2013, 3, 18), (3, 59, 59))));
    assert!(after.is_open_extended(et((2013, 3, 18), (4, 0, 0))));

    // Both sides of the cutover now answer through the date-aware calendar:
    // the normal week sources to the 2010-01-01 floor (the operator's own SEC
    // filings and archived Trading Hours page — see docs/evidence/nasdaq.md),
    // so 2013-03-15 and 2013-03-18 are covered dates, not refusals.
    let calendar = calendar_for_exchange(Exchange::Nasdaq);
    assert!(
        !calendar
            .is_open_extended(et((2013, 3, 15), (6, 59, 59)))
            .expect("2013-03-15 is inside the sourced span"),
        "the Friday before the cutover keeps the 07:00 pre-market closed at 06:59:59"
    );
    assert!(
        calendar
            .is_open_extended(et((2013, 3, 15), (7, 0, 0)))
            .expect("2013-03-15 is inside the sourced span"),
        "the Friday before the cutover still opens its pre-market at 07:00"
    );
    assert!(
        !calendar
            .is_open_extended(et((2013, 3, 18), (3, 59, 59)))
            .expect("2013-03-18 is inside the sourced span"),
        "the cutover day is closed at 03:59:59"
    );
    assert!(
        calendar
            .is_open_extended(et((2013, 3, 18), (4, 0, 0)))
            .expect("2013-03-18 is inside the sourced span"),
        "the cutover day opens its pre-market at 04:00"
    );
}

#[test]
fn nasdaq_below_bound_dates_answer_from_the_sourced_floor() {
    // The 07:00–20:00 grid below 2013-03-18 sources to the 2010-01-01 floor
    // from the operator's own statements: SR-NASDAQ-2010-008's quoted in-force
    // rulebook text ("Nasdaq market hours (7 a.m. to 8 p.m. ET)"), the Rule
    // 4120(b)(4) three-session footnotes in the 2012-2013 filings, the
    // operator's archived pre-2013 Trading Hours page, and SR-NASDAQ-2013-033's
    // marked "[7:00]" rule text. The dates the horizon used to leave carried
    // therefore answer through the date-aware calendar instead of refusing.
    // https://www.federalregister.gov/documents/full_text/text/2010/02/23/2010-3394.txt
    // https://www.federalregister.gov/documents/full_text/text/2013/03/21/2013-06479.txt
    let calendar = calendar_for_exchange(Exchange::Nasdaq);

    // The first floor-era weekday and a mid-era Tuesday state the same grid:
    // extended 07:00–09:30 and 16:00–20:00 around the 09:30–16:00 core, with
    // the end-exclusive close.
    for day in [(2010, 1, 4), (2012, 6, 5)] {
        let (y, m, d) = day;
        let open = calendar
            .is_open(et(day, (9, 30, 0)))
            .unwrap_or_else(|error| {
                panic!("{y}-{m:02}-{d:02} is inside the sourced span, not {error:?}")
            });
        assert!(open, "{y}-{m:02}-{d:02} core session is open at 09:30");
    }
    assert!(
        !calendar
            .is_open(et((2012, 6, 5), (6, 59, 59)))
            .expect("2012-06-05 is inside the sourced span"),
        "the carried grid opens nothing before 07:00"
    );
    assert!(
        calendar
            .is_open_extended(et((2012, 6, 5), (7, 0, 0)))
            .expect("2012-06-05 is inside the sourced span"),
        "the carried grid opens its pre-market at 07:00"
    );
    assert!(
        calendar
            .is_open_regular(et((2012, 6, 5), (9, 30, 0)))
            .expect("2012-06-05 is inside the sourced span"),
        "the carried grid's core session starts at 09:30"
    );
    assert!(
        calendar
            .is_open_extended(et((2012, 6, 5), (16, 0, 0)))
            .expect("2012-06-05 is inside the sourced span"),
        "the carried grid opens its post-market at 16:00"
    );
    assert!(
        calendar
            .is_open_extended(et((2012, 6, 5), (19, 59, 59)))
            .expect("2012-06-05 is inside the sourced span"),
        "the carried grid's post-market runs to its 20:00 close"
    );
    assert!(
        !calendar
            .is_open(et((2012, 6, 5), (20, 0, 0)))
            .expect("2012-06-05 is inside the sourced span"),
        "the carried grid's 20:00 close is end-exclusive"
    );
    assert!(
        !calendar
            .is_open(et((2012, 6, 9), (12, 0, 0)))
            .expect("2012-06-09 is inside the sourced span"),
        "the Saturday inside the sourced week is closed"
    );
}

#[test]
fn nasdaq_psx_launch_and_0800_expansion_use_sourced_dates() {
    // Nasdaq dated the PSX launch to 2010-10-08. SR-Phlx-2010-172 then named
    // 2010-12-13 for the expansion from a 09:00 to an 08:00 ET system open.
    // https://www.nasdaqtrader.com/TraderNews.aspx?id=ETA2010-56
    // https://www.sec.gov/files/rules/sro/phlx/2010/34-63492.pdf
    let launch = et((2010, 10, 8), (0, 0, 0));
    let closed = hours_for_exchange(Exchange::NasdaqPsx, launch - SignedDuration::from_secs(1));
    let launched = hours_for_exchange(Exchange::NasdaqPsx, launch);

    assert!(closed.regular.is_empty());
    assert!(closed.extended.is_empty());
    assert!(!launched.is_open(et((2010, 10, 8), (8, 59, 59))));
    assert!(launched.is_open_extended(et((2010, 10, 8), (9, 0, 0))));
    assert!(launched.is_open_regular(et((2010, 10, 8), (9, 30, 0))));
    assert!(launched.is_open_extended(et((2010, 10, 8), (16, 0, 0))));
    assert!(!launched.is_open(et((2010, 10, 8), (17, 0, 0))));

    let expansion = et((2010, 12, 13), (0, 0, 0));
    let before = hours_for_exchange(
        Exchange::NasdaqPsx,
        expansion - SignedDuration::from_secs(1),
    );
    let after = hours_for_exchange(Exchange::NasdaqPsx, expansion);

    assert!(!before.is_open(et((2010, 12, 13), (8, 0, 0))));
    assert!(after.is_open_extended(et((2010, 12, 13), (8, 0, 0))));

    // Both dated changes are pre-floor, so the date-aware calendar state them
    // nowhere: `2010-12-13` is a venue-local date before the 2025-01-01 floor
    // and the calendar refuses it as `BeforeSupportFloor`. The 08:00 ET
    // expansion stays asserted above through `hours_for_exchange`, which is the
    // surface this cutover is sourced from.
    let calendar = calendar_for_exchange(Exchange::NasdaqPsx);
    assert_refuses_before_floor(
        calendar.is_open_extended(et((2010, 12, 13), (8, 0, 0))),
        calendar,
        et((2010, 12, 13), (8, 0, 0)),
    );
}

#[test]
fn nasdaq_night_session_starts_at_the_exact_production_launch() {
    let calendar = calendar_for_exchange(Exchange::Nasdaq);
    let sunday = (2026, 12, 6);
    let monday = (2026, 12, 7);
    let open = et(sunday, (21, 0, 0));
    let close = et(monday, (3, 55, 0));
    let just_before = open - SignedDuration::from_secs(1);

    assert!(!calendar.hours_at(just_before).is_open(open));
    assert!(calendar.hours_at(open).is_open_extended(open));
    assert!(!calendar.is_open(just_before).unwrap());
    assert_eq!(
        calendar.next_session_open_after(just_before).unwrap(),
        Some(open)
    );
    assert_eq!(calendar.session_bounds(open).unwrap(), Some((open, close)));
    assert_eq!(
        calendar.trade_date(open).unwrap(),
        Some(jiff::civil::date(2026, 12, 7))
    );
    assert_eq!(
        calendar.trade_date(et(monday, (0, 0, 0))).unwrap(),
        Some(jiff::civil::date(2026, 12, 7))
    );
    assert!(
        calendar
            .is_open_extended(close - SignedDuration::from_secs(1))
            .unwrap()
    );
    assert!(!calendar.is_accepting_orders(close).unwrap());
    assert_eq!(calendar.session_state(close).unwrap(), SessionState::Closed);
    assert!(calendar.is_open_extended(et(monday, (4, 0, 0))).unwrap());
    assert!(calendar.is_open_regular(et(monday, (9, 30, 0))).unwrap());
    assert!(calendar.is_open_extended(et(monday, (16, 0, 0))).unwrap());
    assert_eq!(
        calendar.session_state(et(monday, (20, 0, 0))).unwrap(),
        SessionState::Maintenance
    );
    assert!(
        !calendar
            .is_accepting_orders(et(monday, (20, 59, 59)))
            .unwrap()
    );
    assert!(calendar.is_open_extended(et(monday, (21, 0, 0))).unwrap());
    assert!(!calendar.is_open(et((2026, 12, 11), (21, 0, 0))).unwrap());
}

#[test]
fn nasdaq_night_session_obeys_the_next_trade_dates_holiday_status() {
    let calendar = calendar_for_exchange(Exchange::Nasdaq);
    let new_years_eve = (2026, 12, 31);

    assert!(
        calendar
            .is_open_extended(et(new_years_eve, (19, 59, 59)))
            .unwrap()
    );
    assert!(!calendar.is_open(et(new_years_eve, (21, 0, 0))).unwrap());
    assert!(!calendar.is_open(et((2027, 1, 1), (3, 54, 59))).unwrap());
    assert_eq!(
        calendar
            .next_session_open_after(et(new_years_eve, (20, 0, 0)))
            .unwrap(),
        Some(et((2027, 1, 3), (21, 0, 0)))
    );
    // The Sunday night leg for the Monday MLK Day closure is absent. The
    // Monday evening leg for Tuesday still opens.
    assert!(!calendar.is_open(et((2027, 1, 17), (21, 0, 0))).unwrap());
    assert!(
        calendar
            .is_open_extended(et((2027, 1, 18), (21, 0, 0)))
            .unwrap()
    );
    assert_eq!(calendar.is_open(et((2026, 12, 25), (3, 0, 0))), Ok(false));
    for (evening, trade_day) in [
        ((2026, 12, 23), (2026, 12, 24)),
        ((2027, 11, 25), (2027, 11, 26)),
    ] {
        let open = et(evening, (21, 0, 0));
        let close = et(trade_day, (3, 55, 0));
        assert_eq!(calendar.session_bounds(open), Ok(Some((open, close))));
        assert_eq!(
            calendar.trade_date(open).unwrap(),
            Some(jiff::civil::date(trade_day.0, trade_day.1, trade_day.2))
        );
        assert_eq!(calendar.is_accepting_orders(close), Ok(false));
        assert_eq!(calendar.is_open(et(trade_day, (21, 0, 0))), Ok(false));
    }
}
