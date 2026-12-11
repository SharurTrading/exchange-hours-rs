// SPDX-License-Identifier: MIT-0

//! Point-in-time schedule amendments for global cash-equity venues.

use super::prelude::*;
use crate::support::date_opt;
use crate::support::zones::{
    AMSTERDAM, BERLIN, BRUSSELS, COPENHAGEN, DUBLIN, HELSINKI, ISTANBUL, JOHANNESBURG, LISBON,
    LONDON, MADRID, PARIS, RIYADH, ROME, STOCKHOLM, VIENNA, ZURICH,
};
use exchange_hours::CalendarQueryErrorKind;
use jiff::SignedDuration;
use jiff::civil::Date;
use jiff::tz::TimeZone;

fn cutover_sides(
    exchange: Exchange,
    tz: &TimeZone,
    date: (i16, i8, i8),
) -> (MarketHours, MarketHours) {
    let midnight = local(tz, date, (0, 0, 0));
    (
        hours_for_exchange(exchange, midnight - SignedDuration::from_nanos(1)),
        hours_for_exchange(exchange, midnight),
    )
}

#[test]
fn lse_cutovers() {
    let tz = &LONDON;
    let probe = (2026, 8, 19);

    let (pre, post) = cutover_sides(Exchange::Lse, tz, (2012, 4, 30));
    let at_1638 = local(tz, probe, (16, 38, 0));
    assert!(!pre.is_open(at_1638));
    assert!(post.is_open_extended(at_1638));

    let (pre, post) = cutover_sides(Exchange::Lse, tz, (2016, 3, 21));
    let at_1201 = local(tz, probe, (12, 1, 0));
    assert!(pre.is_open_regular(at_1201));
    assert!(!post.is_open_regular(at_1201));
    assert!(post.is_open_extended(at_1201));

    let (pre, post) = cutover_sides(Exchange::Lse, tz, (2020, 9, 21));
    assert!(pre.is_open_extended(at_1201));
    assert!(!pre.is_open_regular(at_1201));
    assert!(post.is_open_regular(at_1201));
    assert!(!post.is_open_extended(at_1201));
    for profile in [pre, post] {
        assert!(profile.is_open_extended(at_1638));
        assert!(!profile.is_accepting_orders(local(tz, probe, (16, 40, 0))));
    }
}

#[test]
fn lse_sets_opens_order_entry_at_the_auction_call_across_eras() {
    let calendar = exchange_hours::calendar_for_exchange(Exchange::Lse);
    for date in [
        (2010, 1, 11),
        (2011, 2, 14),
        (2015, 7, 1),
        (2017, 7, 3),
        (2026, 8, 19),
    ] {
        assert_eq!(
            calendar.is_accepting_orders(local(&LONDON, date, (7, 0, 0))),
            Ok(false)
        );
        assert_eq!(
            calendar.is_accepting_orders(local(&LONDON, date, (7, 49, 59))),
            Ok(false)
        );
        assert_eq!(
            calendar.is_order_entry_only(local(&LONDON, date, (7, 50, 0))),
            Ok(true)
        );
    }
}

#[test]
fn xetra_cutovers() {
    let tz = &BERLIN;
    let probe = (2026, 8, 19);

    let (pre, post) = cutover_sides(Exchange::Xetra, tz, (2020, 11, 24));
    let at_1740 = local(tz, probe, (17, 40, 0));
    // Xetra post-trading: the order book is closed to matching.
    assert!(pre.is_order_entry_only(at_1740));
    assert!(post.is_open_extended(at_1740));
    // Both post-trading phases are order-entry now, so they have no extended
    // session bounds; probe their trailing edges instead.
    assert!(pre.is_order_entry_only(local(tz, probe, (20, 29, 0))));
    assert!(!pre.is_open(local(tz, probe, (20, 30, 0))));
    // Post-TAC, 17:44 falls in Trade-at-Close, which executes at the closing
    // price and therefore stays tradeable.
    assert!(post.is_open_extended(local(tz, probe, (17, 44, 0))));
    assert!(post.is_order_entry_only(local(tz, probe, (17, 46, 0))));

    let (pre, post) = cutover_sides(Exchange::Xetra, tz, (2025, 12, 1));
    let at_0715 = local(tz, probe, (7, 15, 0));
    assert!(!pre.is_open(at_0715));
    // The 2025 change moved Xetra's pre-trading start earlier; 07:15 sits in
    // that order-entry phase, with the order book still closed to matching.
    assert!(post.is_order_entry_only(at_0715));
}

#[test]
fn euronext_core_pre_open_cutovers() {
    for (exchange, tz, pre_open_probe, regular_open, auction_open, tal_open, close) in [
        (
            Exchange::EuronextParis,
            &PARIS,
            (7, 20, 0),
            (9, 0, 0),
            (17, 30, 0),
            (17, 35, 0),
            (17, 40, 0),
        ),
        (
            Exchange::EuronextAmsterdam,
            &AMSTERDAM,
            (7, 20, 0),
            (9, 0, 0),
            (17, 30, 0),
            (17, 35, 0),
            (17, 40, 0),
        ),
        (
            Exchange::EuronextBrussels,
            &BRUSSELS,
            (7, 20, 0),
            (9, 0, 0),
            (17, 30, 0),
            (17, 35, 0),
            (17, 40, 0),
        ),
        (
            Exchange::EuronextLisbon,
            &LISBON,
            (6, 20, 0),
            (8, 0, 0),
            (16, 30, 0),
            (16, 35, 0),
            (16, 40, 0),
        ),
    ] {
        let (pre, post) = cutover_sides(exchange, tz, (2023, 3, 20));
        let probe = local(tz, (2026, 8, 19), pre_open_probe);
        // Pre-2023 these venues ran an order-accumulation phase here.
        assert!(pre.is_order_entry_only(probe), "{exchange:?}");
        assert!(!post.is_open(probe), "{exchange:?}");

        let open = local(tz, (2026, 8, 19), regular_open);
        assert!(
            pre.is_order_entry_only(open - SignedDuration::from_secs(1)),
            "{exchange:?}"
        );
        assert!(
            post.is_order_entry_only(open - SignedDuration::from_secs(1)),
            "{exchange:?}"
        );
        assert!(pre.is_open_regular(open), "{exchange:?}");
        assert!(post.is_open_regular(open), "{exchange:?}");
        assert!(!pre.is_open_extended(open), "{exchange:?}");
        assert!(!post.is_open_extended(open), "{exchange:?}");

        let auction_open = local(tz, (2026, 8, 19), auction_open);
        let tal_open = local(tz, (2026, 8, 19), tal_open);
        let close = local(tz, (2026, 8, 19), close);
        for hours in [&pre, &post] {
            assert!(
                hours.is_open_regular(auction_open - SignedDuration::from_secs(1)),
                "{exchange:?}"
            );
            assert!(hours.is_open_extended(auction_open), "{exchange:?}");
            assert!(!hours.is_open_regular(auction_open), "{exchange:?}");

            let (_, auction_close) = exchange_hours::session_bounds_with(
                hours,
                tal_open - SignedDuration::from_secs(1),
                exchange_hours::SessionKind::Extended,
            )
            .expect("Euronext closing auction");
            assert_eq!(auction_close, tal_open, "{exchange:?}");

            let (actual_tal_open, tal_close) = exchange_hours::session_bounds_with(
                hours,
                tal_open,
                exchange_hours::SessionKind::Extended,
            )
            .expect("Euronext Trading-at-Last");
            assert_eq!(actual_tal_open, tal_open, "{exchange:?}");
            assert_eq!(tal_close, close, "{exchange:?}");
            assert!(!hours.is_open(close), "{exchange:?}");
        }
    }
}

#[test]
fn euronext_dublin_cutovers() {
    let tz = &DUBLIN;
    let probe = (2026, 8, 19);

    // ISE's archived pre-2010 timetable, successive order-book models, and 2018
    // calendar establish this complete baseline at the repository's history floor.
    let legacy_date = (2010, 1, 4);
    let legacy = hours_for_exchange(Exchange::EuronextDublin, local(tz, legacy_date, (12, 0, 0)));
    assert!(!legacy.is_open(local(tz, legacy_date, (6, 29, 59))));
    assert!(legacy.is_open_extended(local(tz, legacy_date, (6, 30, 0))));
    assert!(legacy.is_open_extended(local(tz, legacy_date, (7, 59, 59))));
    assert!(legacy.is_open_regular(local(tz, legacy_date, (8, 0, 0))));
    assert!(legacy.is_open_regular(local(tz, legacy_date, (16, 27, 59))));
    assert!(legacy.is_open_extended(local(tz, legacy_date, (16, 28, 0))));
    assert!(legacy.is_open_extended(local(tz, legacy_date, (17, 14, 59))));
    assert!(!legacy.is_open(local(tz, legacy_date, (17, 15, 0))));

    let (pre, post) = cutover_sides(Exchange::EuronextDublin, tz, (2019, 2, 4));
    let at_0620 = local(tz, probe, (6, 20, 0));
    assert!(!pre.is_open(at_0620));
    // Optiq-era pre-trading: order entry before the opening auction.
    assert!(post.is_order_entry_only(at_0620));
    assert!(post.is_open_extended(local(tz, probe, (8, 0, 29))));
    assert!(post.is_open_regular(local(tz, probe, (8, 0, 30))));
    let close_auction_probe = local(tz, probe, (16, 30, 29));
    let (_, close_auction_end) = exchange_hours::session_bounds_with(
        &post,
        close_auction_probe,
        exchange_hours::SessionKind::Extended,
    )
    .expect("post-Optiq Dublin close auction");
    assert_eq!(close_auction_end, local(tz, probe, (16, 30, 30)));
    let tal_probe = local(tz, probe, (16, 30, 30));
    let (tal_start, tal_end) = exchange_hours::session_bounds_with(
        &post,
        tal_probe,
        exchange_hours::SessionKind::Extended,
    )
    .expect("post-Optiq Dublin Trading-at-Last");
    assert_eq!(tal_start, tal_probe);
    assert_eq!(tal_end, local(tz, probe, (16, 40, 0)));
    let at_1700 = local(tz, probe, (17, 0, 0));
    assert!(pre.is_open_extended(at_1700));
    assert!(!post.is_open(at_1700));

    let (pre, post) = cutover_sides(Exchange::EuronextDublin, tz, (2023, 3, 20));
    assert!(pre.is_order_entry_only(at_0620));
    assert!(!post.is_open(at_0620));
}

#[test]
fn euronext_milan_cutovers() {
    let tz = &ROME;
    let probe = (2026, 8, 19);

    let (pre, post) = cutover_sides(Exchange::EuronextMilan, tz, (2013, 9, 30));
    let at_1735 = local(tz, probe, (17, 35, 0));
    assert!(!pre.is_open(at_1735));
    assert!(post.is_open_extended(at_1735));

    let (pre, post) = cutover_sides(Exchange::EuronextMilan, tz, (2015, 11, 23));
    let at_1728 = local(tz, probe, (17, 28, 0));
    assert!(!pre.is_open_regular(at_1728));
    assert!(post.is_open_regular(at_1728));

    let (pre, post) = cutover_sides(Exchange::EuronextMilan, tz, (2023, 3, 27));
    let at_090045 = local(tz, probe, (9, 0, 45));
    assert!(pre.is_open_extended(at_090045));
    assert!(post.is_open_regular(at_090045));
}

#[test]
fn nasdaq_nordic_cutovers() {
    for (exchange, tz, probe_time) in [
        (Exchange::NasdaqStockholm, &STOCKHOLM, (9, 0, 3)),
        (Exchange::NasdaqHelsinki, &HELSINKI, (10, 0, 3)),
        (Exchange::NasdaqCopenhagen, &COPENHAGEN, (9, 0, 3)),
    ] {
        let (pre, post) = cutover_sides(exchange, tz, (2015, 11, 16));
        let probe = local(tz, (2026, 8, 19), probe_time);
        assert!(pre.is_open_regular(probe), "{exchange:?}");
        assert!(!post.is_open_regular(probe), "{exchange:?}");
        assert!(post.is_open_extended(probe), "{exchange:?}");
    }

    let tz = &COPENHAGEN;
    let (pre, post) = cutover_sides(Exchange::NasdaqCopenhagen, tz, (2019, 5, 1));
    let at_1705 = local(tz, (2026, 8, 19), (17, 5, 0));
    // Both sides are extended: pre-launch this is non-executable post-trading;
    // afterward it is executable Trading@Closing Price. The public rule table
    // preserves the sourced phase boundary even though `SessionKind` groups
    // both under `Extended`.
    assert!(pre.is_open_extended(at_1705));
    assert!(post.is_open_extended(at_1705));
    assert_ne!(pre.extended, post.extended);
}

#[test]
fn jse_cutovers() {
    let tz = &JOHANNESBURG;
    let probe = (2026, 8, 19);

    let (pre, post) = cutover_sides(Exchange::Jse, tz, (2012, 7, 2));
    let at_0832 = local(tz, probe, (8, 32, 0));
    assert!(!pre.is_open(at_0832));
    assert!(post.is_open_extended(at_0832));

    let (pre, post) = cutover_sides(Exchange::Jse, tz, (2013, 11, 11));
    let at_1706 = local(tz, probe, (17, 6, 0));
    assert!(!pre.is_open(at_1706));
    assert!(post.is_open_extended(at_1706));

    let (pre, post) = cutover_sides(Exchange::Jse, tz, (2016, 9, 26));
    let at_1712 = local(tz, probe, (17, 12, 0));
    assert!(!pre.is_open(at_1712));
    assert!(post.is_open_extended(at_1712));

    let (pre, post) = cutover_sides(Exchange::Jse, tz, (2020, 8, 24));
    assert!(pre.is_open_extended(at_1712));
    assert!(!post.is_open(at_1712));

    let (pre, post) = cutover_sides(Exchange::Jse, tz, (2021, 2, 1));
    let at_170130 = local(tz, probe, (17, 1, 30));
    assert!(!pre.is_open(at_170130));
    assert!(post.is_open_extended(at_170130));

    let (pre, post) = cutover_sides(Exchange::Jse, tz, (2021, 2, 15));
    assert!(pre.is_open_extended(at_170130));
    assert!(!post.is_open(at_170130));
    assert!(post.is_open_extended(local(tz, probe, (17, 2, 0))));
}

#[test]
fn borsa_istanbul_cutovers() {
    let tz = &ISTANBUL;
    let probe = (2026, 8, 19);

    let (pre, post) = cutover_sides(Exchange::BorsaIstanbul, tz, (2012, 3, 2));
    let at_1720 = local(tz, probe, (17, 20, 0));
    assert!(pre.is_open_regular(at_1720));
    assert!(!post.is_open_regular(at_1720));
    assert!(post.is_open_extended(at_1720));

    let (pre, post) = cutover_sides(Exchange::BorsaIstanbul, tz, (2012, 7, 16));
    let at_1725 = local(tz, probe, (17, 25, 0));
    assert!(!pre.is_open_regular(at_1725));
    assert!(pre.is_open_extended(at_1725));
    assert!(post.is_open_regular(at_1725));

    let (pre, post) = cutover_sides(Exchange::BorsaIstanbul, tz, (2013, 4, 5));
    let at_0947 = local(tz, probe, (9, 47, 0));
    assert!(pre.is_open_extended(at_0947));
    assert!(post.is_open_regular(at_0947));

    let (pre, post) = cutover_sides(Exchange::BorsaIstanbul, tz, (2013, 6, 10));
    let at_0940 = local(tz, probe, (9, 40, 0));
    assert!(pre.is_open_extended(at_0940));
    assert!(post.is_open_regular(at_0940));

    let (pre, post) = cutover_sides(Exchange::BorsaIstanbul, tz, (2015, 11, 30));
    let at_1300 = local(tz, probe, (13, 0, 0));
    assert!(!pre.is_open(at_1300));
    assert!(post.is_open_extended(at_1300));

    let (pre, post) = cutover_sides(Exchange::BorsaIstanbul, tz, (2016, 3, 28));
    let at_1345 = local(tz, probe, (13, 45, 0));
    assert!(pre.is_open_regular(at_1345));
    assert!(!post.is_open_regular(at_1345));
    assert!(post.is_open_extended(at_1345));

    let (pre, post) = cutover_sides(Exchange::BorsaIstanbul, tz, (2016, 11, 14));
    let at_1745 = local(tz, probe, (17, 45, 0));
    assert!(!pre.is_open(at_1745));
    assert!(post.is_open_regular(at_1745));

    let (pre, post) = cutover_sides(Exchange::BorsaIstanbul, tz, (2019, 10, 4));
    let at_1330 = local(tz, probe, (13, 30, 0));
    assert!(!pre.is_open_regular(at_1330));
    assert!(pre.is_open_extended(at_1330));
    assert!(post.is_open_regular(at_1330));
}

#[test]
fn tadawul_cutovers() {
    let tz = &RIYADH;
    let probe = (2026, 8, 19);

    let (pre, post) = cutover_sides(Exchange::Tadawul, tz, (2013, 6, 29));
    let saturday_noon = local(tz, (2026, 8, 22), (12, 0, 0));
    assert!(pre.is_open_regular(saturday_noon));
    assert!(!post.is_open(saturday_noon));

    let (pre, post) = cutover_sides(Exchange::Tadawul, tz, (2016, 4, 3));
    let at_1030 = local(tz, probe, (10, 30, 0));
    assert!(!pre.is_open_regular(at_1030));
    // Pre-2016 Tadawul opened later, but its opening-auction order window is
    // not primary-sourced, so 10:30 reads closed in that era rather than
    // order entry.
    assert!(!pre.is_accepting_orders(at_1030));
    assert!(post.is_open_regular(at_1030));

    let (pre, post) = cutover_sides(Exchange::Tadawul, tz, (2018, 5, 27));
    let at_1505 = local(tz, probe, (15, 5, 0));
    assert!(!pre.is_open(at_1505));
    assert!(post.is_open_extended(at_1505));

    let (pre, post) = cutover_sides(Exchange::Tadawul, tz, (2019, 5, 12));
    let at_1515 = local(tz, probe, (15, 15, 0));
    assert!(!pre.is_open(at_1515));
    assert!(post.is_open_extended(at_1515));

    let (pre, post) = cutover_sides(Exchange::Tadawul, tz, (2020, 3, 26));
    let at_1330 = local(tz, probe, (13, 30, 0));
    assert!(pre.is_open_regular(at_1330));
    assert!(!post.is_open(at_1330));

    let (pre, post) = cutover_sides(Exchange::Tadawul, tz, (2020, 5, 31));
    assert!(!pre.is_open(at_1330));
    assert!(post.is_open_regular(at_1330));
}

#[test]
fn borsa_istanbul_pre_2012_grid_is_the_imkb_page_print() {
    // IMKB's İşlem Saatleri page as served 2010-03-25 prints 1. Seans
    // 09:30-12:30 (Açılış 09:30-09:50, Sürekli Müzayede 09:50-12:30) and
    // 2. Seans 14:00-17:30 (Açılış 14:00-14:20, Sürekli Müzayede 14:20-17:30),
    // and the same bounds stand on the revision eve
    // (docs/evidence/borsa_istanbul.md, Normal week).
    for probe in [(2010, 3, 26), (2012, 3, 1)] {
        let h = hours_for_exchange(Exchange::BorsaIstanbul, local(&ISTANBUL, probe, (12, 0, 0)));
        assert!(h.is_open_extended(local(&ISTANBUL, probe, (9, 35, 0))));
        assert!(!h.is_open_regular(local(&ISTANBUL, probe, (9, 35, 0))));
        assert!(h.is_open_regular(local(&ISTANBUL, probe, (9, 50, 0))));
        assert!(h.is_open_regular(local(&ISTANBUL, probe, (12, 29, 0))));
        assert!(!h.is_open(local(&ISTANBUL, probe, (12, 45, 0))));
        assert!(h.is_open_extended(local(&ISTANBUL, probe, (14, 5, 0))));
        assert!(h.is_open_regular(local(&ISTANBUL, probe, (14, 20, 0))));
        assert!(h.is_open_regular(local(&ISTANBUL, probe, (17, 29, 0))));
        assert!(!h.is_open(local(&ISTANBUL, probe, (17, 30, 0))));
    }
}

#[test]
fn tadawul_pre_2013_grid_is_the_trading_times_print() {
    // The operator's Trading Times page (Arabic capture 2010-01-12, English
    // capture 2011-04-29) states one Saturday-to-Wednesday session,
    // 11:00 a.m. to 3:30 p.m., and the same grid stands on the last Sat-Wed
    // trade date before the operator's dated 2013-06-29 week change
    // (docs/evidence/tadawul.md, Normal week). The 2010-01-12 bytes are
    // byte-identical to the page as captured 2009-09-12 and 2009-11-12, so
    // the grid is sourced to the 2010-01-01 support floor with nothing
    // carried below it (2026-10-06 domain-lineage sweep).
    for probe in [(2010, 1, 13), (2013, 6, 26)] {
        let h = hours_for_exchange(Exchange::Tadawul, local(&RIYADH, probe, (12, 0, 0)));
        assert!(!h.is_open(local(&RIYADH, probe, (10, 59, 0))));
        assert!(h.is_open_regular(local(&RIYADH, probe, (11, 0, 0))));
        assert!(h.is_open_regular(local(&RIYADH, probe, (15, 29, 0))));
        assert!(!h.is_open(local(&RIYADH, probe, (15, 30, 0))));
    }
    // Thursday sits outside the Saturday-Wednesday week; Saturday trades.
    let thursday = hours_for_exchange(Exchange::Tadawul, local(&RIYADH, (2010, 1, 14), (12, 0, 0)));
    assert!(!thursday.is_open(local(&RIYADH, (2010, 1, 14), (11, 0, 0))));
    let saturday = hours_for_exchange(Exchange::Tadawul, local(&RIYADH, (2010, 1, 16), (12, 0, 0)));
    assert!(saturday.is_open_regular(local(&RIYADH, (2010, 1, 16), (11, 30, 0))));
}

#[test]
fn six_trading_at_last_cutover() {
    let tz = &ZURICH;
    let probe = local(tz, (2026, 8, 19), (17, 35, 0));
    let (pre, post) = cutover_sides(Exchange::Six, tz, (2020, 6, 22));

    // SIX post-trading before the TAL cutover: the guide lists Executions: None.
    assert!(pre.is_order_entry_only(probe));
    assert!(post.is_open_extended(probe));
    // Pre-TAL post-trading is an order-entry phase now, so it has no extended
    // session bounds; probe its edges directly instead.
    assert!(pre.is_order_entry_only(local(tz, (2026, 8, 19), (21, 59, 0))));
    assert!(!pre.is_open(local(tz, (2026, 8, 19), (22, 0, 0))));
    let (post_phase_open, post_phase_close) =
        exchange_hours::session_bounds_with(&post, probe, exchange_hours::SessionKind::Extended)
            .expect("TAL phase");
    assert_eq!(post_phase_open, local(tz, (2026, 8, 19), (17, 32, 0)));
    assert_eq!(post_phase_close, local(tz, (2026, 8, 19), (17, 40, 0)));

    let last_randomized_auction_second = local(tz, (2026, 8, 19), (17, 31, 59));
    let randomized_auction_close = local(tz, (2026, 8, 19), (17, 32, 0));
    assert!(pre.is_open_extended(last_randomized_auction_second));
    // 17:32 is where pre-TAL SIX entered post-trading, which is order entry.
    assert!(pre.is_order_entry_only(randomized_auction_close));
    assert!(post.is_open_extended(randomized_auction_close));
}

#[test]
fn bme_trading_at_last_cutover() {
    let tz = &MADRID;
    let probe = local(tz, (2026, 8, 19), (17, 40, 0));
    let (pre, post) = cutover_sides(Exchange::Bme, tz, (2023, 12, 4));

    assert!(!pre.is_open(probe));
    assert!(post.is_open_extended(probe));

    let last_randomized_auction_second = local(tz, (2026, 8, 19), (17, 35, 29));
    let randomized_auction_close = local(tz, (2026, 8, 19), (17, 35, 30));
    assert!(pre.is_open_extended(last_randomized_auction_second));
    assert!(!pre.is_open(randomized_auction_close));
    assert!(post.is_open_extended(randomized_auction_close));
}

#[test]
fn vienna_xetra_t7_migration_and_closing_extension() {
    let tz = &VIENNA;
    let probe_day = (2026, 8, 19);

    let (pre, post) = cutover_sides(Exchange::Vienna, tz, (2017, 7, 31));
    let at_090045 = local(tz, probe_day, (9, 0, 45));
    assert!(pre.is_open_extended(at_090045));
    assert!(post.is_open_regular(at_090045));
    let at_120345 = local(tz, probe_day, (12, 3, 45));
    assert!(pre.is_open_extended(at_120345));
    assert!(post.is_open_regular(at_120345));

    let (pre, post) = cutover_sides(Exchange::Vienna, tz, (2019, 5, 2));
    let at_1734 = local(tz, probe_day, (17, 34, 0));
    let (post_open, post_close) =
        exchange_hours::session_bounds_with(&post, at_1734, exchange_hours::SessionKind::Extended)
            .expect("extended closing auction");
    // The pre-extension phase at 17:34 is order entry, not an extended session.
    assert!(pre.is_order_entry_only(at_1734));
    assert_eq!(post_open, local(tz, probe_day, (17, 30, 0)));
    assert_eq!(post_close, local(tz, probe_day, (17, 35, 30)));
}

#[test]
fn vienna_trade_at_close_cutover() {
    let tz = &VIENNA;
    let probe = local(tz, (2026, 8, 19), (17, 47, 0));
    let (pre, post) = cutover_sides(Exchange::Vienna, tz, (2020, 12, 1));

    assert!(!pre.is_open(probe));
    // Vienna post-TAC post-trading: order maintenance only.
    assert!(post.is_order_entry_only(probe));
    assert!(post.is_order_entry_only(local(tz, (2026, 8, 19), (17, 49, 0))));
    assert!(!post.is_open(local(tz, (2026, 8, 19), (17, 50, 0))));
}

#[test]
fn vienna_third_friday_settlement_grid_is_date_aware() {
    let tz = &VIENNA;
    let calendar = exchange_hours::calendar_for_exchange(Exchange::Vienna);

    // The grid itself belongs to the **fixed snapshot**: which profile an
    // instant resolves to is a dated selection, and `hours_for_exchange` states
    // it whether or not the identity has an audited answer for the calendar
    // date. Every grid probe below therefore reads that surface, exactly as the
    // other Vienna fixtures in this file do through `cutover_sides`.
    let hours = |instant| hours_for_exchange(Exchange::Vienna, instant);

    let ordinary = local(tz, (2026, 8, 14), (12, 4, 0));
    let third_friday = local(tz, (2026, 8, 21), (12, 4, 0));
    assert!(
        hours(ordinary).is_open_regular(ordinary),
        "an ordinary Friday still trades in the regular session at 12:04"
    );
    assert!(
        !hours(third_friday).is_open_regular(third_friday),
        "the third Friday's settlement grid leaves the regular session at 12:04"
    );
    assert!(
        hours(third_friday).is_open_extended(third_friday),
        "and the same instant is extended instead"
    );

    let legacy_ordinary = local(tz, (2010, 1, 8), (9, 1, 30));
    let legacy_third_friday = local(tz, (2010, 1, 15), (9, 1, 30));
    assert!(
        hours(legacy_ordinary).is_open_regular(legacy_ordinary),
        "the 2010 grid's ordinary Friday trades at 09:01:30"
    );
    assert!(
        !hours(legacy_third_friday).is_open_regular(legacy_third_friday),
        "and its third Friday does not"
    );
    assert!(
        hours(legacy_third_friday).is_open_extended(legacy_third_friday),
        "the 2010 third Friday is extended at the same instant"
    );

    // The identity-backed calendar states none of it, for the two reasons the
    // coverage contract names: 2026-08-14 is inside no audited Vienna window,
    // and 2010-01-08 precedes the permanent 2025 floor (LAW-COVERAGE). A
    // refusal is never a closure, so a date-aware consumer must handle both.
    assert_outside_coverage(
        calendar.is_open_regular(ordinary),
        CalendarSource::Exchange(Exchange::Vienna),
        date_opt(2026, 8, 14).expect("fixture date"),
        "the third-Friday grid in 2026",
    );
    assert_refusal(
        calendar.is_open_regular(legacy_ordinary),
        CalendarQueryErrorKind::OutsideCoveredRange {
            source: CalendarSource::Exchange(Exchange::Vienna),
            date: date_opt(2010, 1, 8).expect("fixture date"),
        },
        "the third-Friday grid in 2010",
    );
}

/// Asserts an identity-backed query returns exactly `expected`, the coverage
/// error the shipped data declares. The variant, identity and date are all part
/// of the contract: a refusal that named the wrong day would be as wrong as an
/// answer.
fn assert_refusal<T>(
    answer: Result<T, CalendarQueryError>,
    expected: exchange_hours::CalendarQueryErrorKind,
    label: &str,
) {
    assert_eq!(
        answer.err().map(|error| error.kind()),
        Some(expected),
        "{label}: the query must state the refusal its identity declares"
    );
}

/// Asserts a query refuses `date` because the identity has no sourced answer for
/// it at or above the floor.
fn assert_outside_coverage<T: std::fmt::Debug>(
    answer: Result<T, CalendarQueryError>,
    source: CalendarSource,
    date: Date,
    label: &str,
) {
    assert_refusal(
        answer,
        CalendarQueryErrorKind::OutsideCoveredRange { source, date },
        label,
    );
}
