// SPDX-License-Identifier: MIT-0

//! Fixed/date-aware compatibility and cross-query contracts.

use super::prelude::*;
use crate::support::PROFILE_INSTANT;
use crate::support::local_opt;
use crate::support::utc_datetime;
use crate::support::zones::TORONTO;
use crate::support::zones::US_CENTRAL;
use crate::support::zones::UTC;

#[test]
fn fixed_venue_calendars_match_market_hours_queries() {
    // March 2026 carries no TSX holiday, so the fixed snapshot and the
    // identity-backed calendar agree on every scanned bound; a month that
    // opens on a sourced closure (August 2026's Civic Holiday) legitimately
    // diverges at its monthly edge, because the fixed snapshot remains
    // exactly its supplied rules.
    assert_fixed_calendar_parity(Exchange::Tsx, local(&TORONTO, (2026, 3, 19), (10, 12, 0)));
    assert_fixed_calendar_parity(
        Exchange::Cme,
        local(&US_CENTRAL, (2026, 4, 20), (16, 30, 0)),
    );
}

#[test]
fn every_fixed_venue_calendar_matches_the_current_market_hours_surface() {
    // A future reference day is deliberately beyond every recorded cutover,
    // so fixed venues must have converged on their default current snapshot.
    let instants = [
        local_opt(&UTC, (2100, 8, 19), (2, 0, 0)).expect("valid fixture"),
        local_opt(&UTC, (2100, 8, 19), (12, 0, 0)).expect("valid fixture"),
        local_opt(&UTC, (2100, 8, 19), (18, 0, 0)).expect("valid fixture"),
    ];

    for &exchange in Exchange::ALL {
        // Seasonal/reference-clock selectors are intentionally date-dependent.
        // Partial rows with an undated queue/PCP onset also differ by design:
        // the fixed profile is the exact current snapshot, while dated routing
        // retains only phases whose effective day is primary-sourced. CME,
        // COMEX, and NYMEX lack the Sunday queue-change day; CBOT additionally
        // has unresolved post-2012 queue and PCP onset dates. Coinbase
        // Derivatives' 16:50 Pre-Open onset is undated, so its dated routing
        // gains the queue only at the 2026-09-11 knowledge-bound row, after
        // the 2026-08-22 fixture. NSE's pre-open and closing auctions change
        // after that fixture, on 2026-09-07 and 2026-12-07 respectively.
        let current_snapshot_may_differ = matches!(
            exchange,
            Exchange::B3
                | Exchange::Bmv
                | Exchange::Vienna
                | Exchange::Eurex
                | Exchange::IceEndex
                | Exchange::IceAbuDhabi
                | Exchange::CboeEdga
                | Exchange::Nyse
                | Exchange::NyseAmerican
                | Exchange::NyseNational
                | Exchange::CboeOptionsC1
                | Exchange::CboeC2Options
                | Exchange::CboeBzxOptions
                | Exchange::CboeEdgxOptions
                | Exchange::NyseArcaOptions
                | Exchange::NyseAmericanOptions
                | Exchange::NasdaqPhlx
                | Exchange::NasdaqIse
                | Exchange::NasdaqNom
                | Exchange::NasdaqMrx
                | Exchange::NasdaqGemx
                | Exchange::NasdaqBxOptions
                | Exchange::MiaxOptions
                | Exchange::MiaxEmeraldOptions
                | Exchange::MiaxPearlOptions
                | Exchange::MiaxSapphireOptions
                | Exchange::BoxOptions
                | Exchange::Cme
                | Exchange::Cbot
                | Exchange::Comex
                | Exchange::Nymex
                | Exchange::CoinbaseDerivatives
                | Exchange::NseIndia
        );
        // Recurring selectors can reselect during a multi-day candle scan, and
        // SET's identified calendar assigns its post-midnight DR tail to the
        // prior opening-day trade date. A detached MarketHours snapshot cannot
        // reproduce those identity-aware bounds; dedicated venue tests pin the
        // intentional distinctions. Partial CME calendars have no such special
        // topology, so they retain this parity coverage.
        let calendar_has_identity_specific_topology = matches!(
            exchange,
            Exchange::B3
                | Exchange::Bmv
                | Exchange::Vienna
                | Exchange::Eurex
                | Exchange::IceEndex
                | Exchange::IceAbuDhabi
                | Exchange::SetThailand
        );

        // The overnight grids became current after the shared baseline fixture.
        let current_reference = if matches!(
            exchange,
            Exchange::Nasdaq
                | Exchange::CboeEdgx
                | Exchange::NyseArca
                | Exchange::MemxEq
                | Exchange::TwentyFourX
                | Exchange::FinraTrfCarteret
                | Exchange::FinraTrfChicago
                | Exchange::FinraTrfNyse
        ) {
            local_opt(&UTC, (2026, 12, 7), (2, 0, 0)).expect("US overnight matching starts")
        } else {
            PROFILE_INSTANT
        };
        for instant in instants {
            if !current_snapshot_may_differ {
                assert_eq!(
                    hours_for_exchange(exchange, instant),
                    hours_for_exchange(exchange, current_reference),
                    "{exchange:?}: current and as-of snapshots diverge at {instant}"
                );
            }
            if !calendar_has_identity_specific_topology {
                assert_fixed_calendar_parity(exchange, instant);
            }
        }
    }
}

#[test]
fn historical_profiles_preserve_each_venue_timezone() {
    let mut date = day((2010, 1, 1));
    let end = day((2027, 1, 1));

    let expected_zones: Vec<_> = Exchange::ALL
        .iter()
        .map(|&exchange| {
            let expected = hours_for_exchange(exchange, PROFILE_INSTANT).tz;
            assert_eq!(
                calendar_for_exchange(exchange).tz(),
                expected,
                "{exchange:?}: ExchangeCalendar exposes a different venue zone"
            );
            (exchange, expected)
        })
        .collect();

    while date < end {
        let instant = utc_datetime(date.at(12, 0, 0, 0));
        for &(exchange, ref expected) in &expected_zones {
            assert_eq!(
                &hours_for_exchange(exchange, instant).tz,
                expected,
                "{exchange:?}: historical profile changed venue zone at {instant}"
            );
        }
        date = date.tomorrow().expect("the bounded history scan advances");
    }
}

#[test]
fn seasonal_exchange_names_have_stable_serde_forms() {
    for (exchange, name) in [
        (Exchange::B3, "b3"),
        (Exchange::Bmv, "bmv"),
        (Exchange::Vienna, "vienna"),
    ] {
        assert_eq!(exchange.as_str(), name);
        assert_eq!(exchange.to_string(), name);
        assert_eq!(
            serde_json::to_string(&exchange).expect("serializes exchange"),
            format!("\"{name}\"")
        );
        assert_eq!(
            serde_json::from_str::<Exchange>(&format!("\"{name}\""))
                .expect("deserializes exchange"),
            exchange
        );
    }
}

#[test]
fn date_aware_cross_query_fence_holds_for_every_exchange() {
    let instants = [
        local_opt(&UTC, (2016, 3, 14), (12, 0, 0)).expect("valid fixture"),
        local_opt(&UTC, (2023, 3, 13), (18, 0, 0)).expect("valid fixture"),
        local_opt(&UTC, (2026, 11, 2), (18, 0, 0)).expect("valid fixture"),
    ];
    for &exchange in Exchange::ALL {
        let calendar = calendar_for_exchange(exchange);
        for instant in instants {
            for kind in [
                SessionKind::Regular,
                SessionKind::Extended,
                SessionKind::Both,
            ] {
                // The cross-query agreement is stated over whatever each query
                // actually produced: where the identity answers, the containment
                // and next-session relation must hold exactly; where it refuses,
                // every one of the three must refuse, because an unsourced date
                // has no answer for any of them (LAW-COVERAGE).
                let bounds = calendar.session_bounds_with(instant, kind);
                let open = calendar.is_open_with(instant, kind);
                let next = calendar.next_session_after_with(instant, kind);

                match (&bounds, &open, &next) {
                    (Ok(bounds), Ok(open), Ok(next)) => {
                        let contained =
                            bounds.is_some_and(|(open, close)| open <= instant && instant < close);
                        assert_eq!(
                            *open, contained,
                            "{exchange:?} {instant}: is_open must agree with session_bounds"
                        );
                        if !contained {
                            assert_eq!(
                                bounds, next,
                                "{exchange:?} {instant}: a closed instant's bounds are the \
                                 next session"
                            );
                        }
                    }
                    _ => assert!(
                        bounds.is_err() && open.is_err() && next.is_err(),
                        "{exchange:?} {instant}: the three queries must refuse together, got \
                         bounds={bounds:?} open={open:?} next={next:?}"
                    ),
                }
            }
        }
    }
}
