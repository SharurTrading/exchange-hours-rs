// SPDX-License-Identifier: MIT-0

//! December 2026 US equities and trade-reporting cutovers.

use super::prelude::*;
use jiff::{SignedDuration, civil::date};

#[test]
fn overnight_availability_starts_with_the_first_production_phase() {
    let sunday = (2026, 12, 6);
    let monday = (2026, 12, 7);
    let open = et(sunday, (21, 0, 0));
    let second = SignedDuration::from_secs(1);
    for (exchange, start) in [
        (Exchange::CboeEdgx, et(sunday, (20, 55, 0))),
        (Exchange::NyseArca, et(sunday, (20, 59, 0))),
        (Exchange::TwentyFourX, open),
        (Exchange::MemxEq, open),
        (Exchange::FinraTrfCarteret, open),
        (Exchange::FinraTrfChicago, open),
        (Exchange::FinraTrfNyse, open),
    ] {
        let calendar = calendar_for_exchange(exchange);
        let old = calendar.hours_at(start - second);
        assert!(!old.is_open(open), "{exchange}");
        assert!(!old.is_open(et(monday, (3, 59, 59))));
        assert!(old.is_open_extended(et(monday, (4, 0, 0))));

        let hours = calendar.hours_at(start);
        assert!(!hours.is_accepting_orders(start - second));
        assert_eq!(hours.is_order_entry_only(start), start < open, "{exchange}");
        assert_eq!(hours.is_order_entry_only(open - second), start < open);
        assert!(!hours.is_open(open - second));
        assert!(hours.is_open_extended(open), "{exchange}");
        assert!(!hours.is_order_entry_only(open));
        assert!(hours.is_open_extended(et(monday, (3, 59, 59))));
        assert!(hours.is_open_extended(et(monday, (4, 0, 0))));
        assert!(hours.is_open_regular(et(monday, (9, 30, 0))));
        assert!(hours.is_open_extended(et(monday, (16, 0, 0))));
        assert!(hours.is_open_extended(et(monday, (19, 59, 59))));
        assert!(!hours.is_open(et(monday, (20, 0, 0))));
        assert!(hours.is_open_extended(et(monday, (21, 0, 0))));
        assert!(!hours.is_accepting_orders(et((2026, 12, 11), (20, 59, 0))));
        assert!(!hours.is_open(et((2026, 12, 11), (21, 0, 0))));
        assert!(!hours.is_open(et((2026, 12, 12), (2, 0, 0))));

        let week = calendar.with_last_known_week();
        let coverage = if exchange == Exchange::NyseArca {
            assert!(calendar.is_open(open).unwrap());
            // The dated Christmas closure still suppresses the preceding night.
            assert!(!week.is_open(et((2026, 12, 24), (21, 0, 0))).unwrap());
            DateCoverage::Covered
        } else {
            assert_refused(
                calendar.is_open(open),
                DateCoverage::OutsideCoveredRange,
                calendar,
                open,
            );
            DateCoverage::NormalWeekOnly
        };
        assert_eq!(week.coverage().coverage_on(date(2026, 12, 7)), coverage);
        assert!(week.is_open(open).unwrap());
        assert_eq!(week.trade_date(open).unwrap(), Some(date(2026, 12, 7)));
        assert_eq!(
            week.trade_date(et(monday, (21, 0, 0))).unwrap(),
            Some(date(2026, 12, 8))
        );
        assert_eq!(
            week.session_bounds(open).unwrap(),
            Some((open, et(monday, (4, 0, 0))))
        );
    }
}
