// SPDX-License-Identifier: MIT-0

//! Point-in-time Hong Kong and mainland-China schedule revisions.

use super::prelude::*;
use crate::support::zones::{HONG_KONG, SHANGHAI};

#[test]
fn hkex_pre_2011_grid_matches_the_phase_one_current_column() {
    // HKEX-NEWS-PHASE1 gives all four periods of the old opening auction.
    for probe in [(2010, 5, 25), (2011, 3, 4)] {
        let h = hours_for_exchange(Exchange::Hkex, local(&HONG_KONG, probe, (12, 0, 0)));
        assert!(!h.is_open(local(&HONG_KONG, probe, (9, 15, 0))));
        assert!(h.is_order_entry_only(local(&HONG_KONG, probe, (9, 30, 0))));
        assert!(h.is_order_entry_only(local(&HONG_KONG, probe, (9, 49, 59))));
        assert!(h.is_open_extended(local(&HONG_KONG, probe, (9, 50, 0))));
        assert!(h.is_open_extended(local(&HONG_KONG, probe, (9, 57, 59))));
        assert!(!h.is_accepting_orders(local(&HONG_KONG, probe, (9, 58, 0))));
        assert!(!h.is_open(local(&HONG_KONG, probe, (9, 59, 59))));
        assert!(h.is_open_regular(local(&HONG_KONG, probe, (10, 0, 0))));
        assert!(h.is_open_regular(local(&HONG_KONG, probe, (13, 30, 0))));
        assert!(h.is_open_regular(local(&HONG_KONG, probe, (15, 59, 0))));
        assert!(!h.is_open(local(&HONG_KONG, probe, (16, 0, 0))));
        assert!(!h.is_open(local(&HONG_KONG, probe, (16, 5, 0))));
    }
}

#[test]
fn hong_kong_cutovers() {
    let tz = HONG_KONG;
    let probe = (2026, 8, 19);
    let (pre, post) = cutover_sides(Exchange::Hkex, &tz, (2011, 3, 7));
    assert!(!pre.is_open(local(&tz, probe, (9, 20, 0))));
    assert!(post.is_open_extended(local(&tz, probe, (9, 20, 0))));
    assert!(post.is_open_extended(local(&tz, probe, (9, 27, 59))));
    assert!(!post.is_accepting_orders(local(&tz, probe, (9, 28, 0))));
    let at_0945 = local(&tz, probe, (9, 45, 0));
    assert!(!pre.is_open_regular(at_0945));
    assert!(post.is_open_regular(at_0945));
    let at_1300 = local(&tz, probe, (13, 0, 0));
    assert!(pre.is_open_regular(at_1300));
    assert!(post.is_open_regular(at_1300));

    let (pre, post) = cutover_sides(Exchange::Hkex, &tz, (2016, 7, 25));
    let at_1605 = local(&tz, probe, (16, 5, 0));
    assert!(!pre.is_open(at_1605));
    assert!(post.is_order_entry_only(at_1605));
    let at_1608 = local(&tz, probe, (16, 8, 0));
    assert!(!pre.is_open(at_1608));
    assert!(post.is_open_extended(at_1608));

    let (pre, post) = cutover_sides(Exchange::Hkex, &tz, (2020, 10, 19));
    let at_0922 = local(&tz, probe, (9, 22, 0));
    assert!(pre.is_open_extended(at_0922));
    assert!(!pre.is_accepting_orders(local(&tz, probe, (9, 28, 0))));
    assert!(post.is_open_extended(local(&tz, probe, (9, 21, 59))));
    assert!(!post.is_accepting_orders(at_0922));
    assert!(post.is_open_regular(local(&tz, probe, (9, 30, 0))));
}

#[test]
fn mainland_china_cutovers() {
    let tz = SHANGHAI;
    let probe = (2026, 8, 19);
    let (pre, post) = cutover_sides(Exchange::Sse, &tz, (2018, 8, 20));
    let at_1458 = local(&tz, probe, (14, 58, 0));
    assert!(pre.is_open_regular(at_1458));
    assert!(!post.is_open_regular(at_1458));
    assert!(post.is_open_extended(at_1458));

    let (pre, post) = cutover_sides(Exchange::Szse, &tz, (2016, 5, 9));
    let at_0927 = local(&tz, probe, (9, 27, 0));
    // SZSE call-auction order entry before the 2016 change; nothing matched.
    assert!(pre.is_order_entry_only(at_0927));
    assert!(!post.is_open(at_0927));

    for exchange in [Exchange::Sse, Exchange::Szse] {
        let baseline = hours_for_exchange(exchange, local(&tz, (2010, 1, 4), (12, 0, 0)));
        assert!(baseline.is_open_extended(local(&tz, probe, (15, 20, 0))));
        assert!(!baseline.is_open(local(&tz, probe, (15, 30, 0))));
    }
}
