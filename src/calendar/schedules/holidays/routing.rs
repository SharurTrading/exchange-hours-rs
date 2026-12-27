// SPDX-License-Identifier: MIT-0

//! The identity-to-table match, with no catch-all arm.
//!
//! This mirrors `hours_for_market_hours_key` and `hours_for_exchange`: there is
//! no wildcard, so adding an `Exchange` or a `MarketHoursKey` is a compile
//! error until someone decides whether that identity has a holiday table.
//! LAW-SERVICE-TIERS makes that a decision, not a default — a served identity
//! owes a table, a dormant one owes best effort — and a wildcard would hand it
//! silently to whichever answer the wildcard happened to give.
//!
//! Each family that has a table owns a `holidays/<owner>.rs` module beside
//! this file; an identity with no table answers `None` and is unaffected by
//! the holiday layer entirely. The four `Exchange` venues CME routes to —
//! `Cme`, `Cbot`, `Comex`, `Nymex` — share `holidays/venues.rs`, because their
//! tables are not retrieved at all: each is the **intersection** of the
//! families that route to the venue (design memo D17), so the four are one
//! derivation over one corpus rather than four independent bodies of evidence.

use super::HolidayTable;
use crate::calendar::{CalendarSource, Exchange, MarketHoursKey};

/// Returns the built-in holiday table for `source`, if one ships.
///
/// The result is resolved once per query and is `Copy`-cheap: a table is a
/// `&'static` borrow of a static slice, so an identity with a table costs one
/// pointer and an identity without one costs nothing at all.
pub(crate) const fn table_for(source: CalendarSource) -> Option<&'static HolidayTable> {
    match source {
        CalendarSource::Exchange(exchange) => for_exchange(exchange),
        CalendarSource::MarketHoursKey(key) => for_market_hours_key(key),
    }
}

/// The venue half of the match. A venue calendar's table is the intersection of
/// the families that route to it, so a date on which two families disagree
/// ships no row and is a declared gap in the venue's evidence file.
#[expect(
    clippy::match_same_arms,
    reason = "the per-variant arms are the fence: one arm per identity is what a \
              reviewer edits when that venue's table lands, and collapsing them \
              would let the next venue inherit an answer nobody decided"
)]
const fn for_exchange(exchange: Exchange) -> Option<&'static HolidayTable> {
    match exchange {
        Exchange::Unknown => None,
        Exchange::Nasdaq => Some(super::nasdaq::TABLE),
        Exchange::NasdaqBx => None,
        Exchange::NasdaqPsx => None,
        Exchange::CboeBzx => Some(super::cboe_bzx::TABLE),
        Exchange::CboeByx => None,
        Exchange::CboeEdga => None,
        Exchange::CboeEdgx => None,
        Exchange::Nyse => Some(super::nyse::TABLE),
        Exchange::NyseArca => Some(super::nyse_arca_american::ARCA_TABLE),
        Exchange::NyseAmerican => Some(super::nyse_arca_american::AMERICAN_TABLE),
        Exchange::NyseNational => None,
        Exchange::NyseTexas => None,
        Exchange::MemxEq => None,
        Exchange::MiaxPearlEq => None,
        Exchange::Iex => Some(super::iex::TABLE),
        Exchange::Ltse => None,
        Exchange::TwentyFourX => None,
        Exchange::Txse => None,
        Exchange::BlueOceanAts => None,
        Exchange::FinraTrfCarteret => None,
        Exchange::FinraTrfChicago => None,
        Exchange::FinraTrfNyse => None,
        Exchange::CboeOptionsC1 => None,
        Exchange::CboeC2Options => None,
        Exchange::CboeBzxOptions => None,
        Exchange::CboeEdgxOptions => None,
        Exchange::NyseArcaOptions => None,
        Exchange::NyseAmericanOptions => None,
        Exchange::NasdaqPhlx => None,
        Exchange::NasdaqIse => None,
        Exchange::NasdaqNom => None,
        Exchange::NasdaqMrx => None,
        Exchange::NasdaqGemx => None,
        Exchange::NasdaqBxOptions => None,
        Exchange::MiaxOptions => None,
        Exchange::MiaxEmeraldOptions => None,
        Exchange::MiaxPearlOptions => None,
        Exchange::MiaxSapphireOptions => None,
        Exchange::BoxOptions => None,
        Exchange::MemxOptions => None,
        Exchange::Cme => Some(super::venues::CME),
        Exchange::Cbot => Some(super::venues::CBOT),
        Exchange::Comex => Some(super::venues::COMEX),
        Exchange::Nymex => Some(super::venues::NYMEX),
        Exchange::Cfe => Some(super::cfe::TABLE),
        Exchange::CoinbaseDerivatives => Some(super::coinbase_derivatives::TABLE),
        Exchange::Smfe => None,
        Exchange::Eurex => Some(super::eurex::TABLE),
        Exchange::Eex => None,
        Exchange::Iceus => Some(super::ice_us::VENUE),
        Exchange::Iceeu => None,
        Exchange::IceEuropeCommodities => None,
        Exchange::IceEuropeFinancials => None,
        Exchange::IceEndex => None,
        Exchange::IceAbuDhabi => None,
        Exchange::IceCanada => None,
        Exchange::Sgx => None,
        Exchange::Asx => Some(super::asx::TABLE),
        Exchange::TmxAustralia => None,
        Exchange::Nzx => Some(super::nzx::TABLE),
        Exchange::Tse => Some(super::tse::TABLE),
        Exchange::NseIndia => Some(super::nse_india::TABLE),
        Exchange::BseIndia => None,
        Exchange::Hkex => Some(super::hkex::TABLE),
        Exchange::SgxSecurities => Some(super::sgx_securities::TABLE),
        Exchange::BursaMalaysia => None,
        Exchange::SetThailand => None,
        Exchange::Idx => None,
        Exchange::Pse => None,
        Exchange::Hose => None,
        Exchange::Sse => Some(super::sse::TABLE),
        Exchange::Szse => None,
        Exchange::Krx => None,
        Exchange::Twse => None,
        Exchange::Lse => Some(super::lse::TABLE),
        Exchange::Xetra => Some(super::xetra::TABLE),
        Exchange::Six => Some(super::six::TABLE),
        Exchange::EuronextParis => Some(super::euronext_paris::TABLE),
        Exchange::EuronextAmsterdam => Some(super::euronext_amsterdam::TABLE),
        Exchange::EuronextBrussels => Some(super::euronext_brussels::TABLE),
        Exchange::EuronextLisbon => Some(super::euronext_lisbon::TABLE),
        Exchange::EuronextDublin => None,
        Exchange::EuronextMilan => None,
        Exchange::Bme => Some(super::bme::TABLE),
        Exchange::NasdaqStockholm => Some(super::nasdaq_stockholm::TABLE),
        Exchange::NasdaqHelsinki => Some(super::nasdaq_helsinki::TABLE),
        Exchange::NasdaqCopenhagen => Some(super::nasdaq_copenhagen::TABLE),
        Exchange::Vienna => None,
        Exchange::BorsaIstanbul => Some(super::borsa_istanbul::TABLE),
        Exchange::Tsx => Some(super::tsx::TABLE),
        Exchange::Jse => None,
        Exchange::Tadawul => Some(super::tadawul::TABLE),
        Exchange::B3 => Some(super::b3::TABLE),
        Exchange::Bmv => None,
        Exchange::BinanceFutures => None,
        // The venue's clock is the FX (ex-TRY) grid, so its table mirrors the
        // oanda_fx family table verbatim (the venue profile-clock rule).
        Exchange::Oanda => Some(super::oanda_fx::TABLE),
    }
}

/// The product-family half of the match. A family owns its own calendar, so
/// this is where a served key's table attaches.
#[expect(
    clippy::match_same_arms,
    reason = "the per-variant arms are the fence: one arm per family is what a \
              reviewer edits when that family's table lands, and collapsing them \
              would let the next key inherit an answer nobody decided"
)]
const fn for_market_hours_key(key: MarketHoursKey) -> Option<&'static HolidayTable> {
    match key {
        MarketHoursKey::GlobexEquityIndex => Some(super::globex_equity_index::TABLE),
        MarketHoursKey::GlobexEnergy => Some(super::globex_energy::TABLE),
        MarketHoursKey::GlobexGrains => Some(super::globex_grains::TABLE),
        MarketHoursKey::GlobexMiniGrains => None,
        MarketHoursKey::GlobexFx => Some(super::globex_fx::TABLE),
        MarketHoursKey::GlobexInterestRates => Some(super::globex_interest_rates::TABLE),
        MarketHoursKey::GlobexLivestock => Some(super::globex_livestock::TABLE),
        MarketHoursKey::GlobexCryptocurrency => Some(super::globex_cryptocurrency::TABLE),
        MarketHoursKey::CfeVix => Some(super::cfe::TABLE),
        MarketHoursKey::Eurex => Some(super::eurex::TABLE),
        MarketHoursKey::IceUs => Some(super::ice_us::FANG),
        MarketHoursKey::IceUsSugar => Some(super::ice_us::SUGAR),
        MarketHoursKey::IceUsCoffee => Some(super::ice_us::COFFEE),
        MarketHoursKey::IceUsCocoa => Some(super::ice_us::COCOA),
        MarketHoursKey::IceUsCotton => Some(super::ice_us::COTTON),
        MarketHoursKey::IceUsOrangeJuice => Some(super::ice_us::ORANGE_JUICE),
        MarketHoursKey::IceUsDollarIndex => Some(super::ice_us::DOLLAR_INDEX),
        MarketHoursKey::GlobexNikkei225Dollar => Some(super::globex_nikkei_225_dollar::TABLE),
        // The fixed-income family owns the all-derivatives rows alone: the
        // operator's German-scope closure notes name German equity and
        // equity-index derivatives and the Xetra-based ETF/ETC derivatives and
        // never fixed income, so the German-scope rows `Exchange::Eurex` and
        // the `eurex` key carry do not reach this family.
        MarketHoursKey::EurexFixedIncome => Some(super::eurex::FIXED_INCOME),
        // The SMI family owns the all-derivatives rows plus the Swiss-scope
        // rows: the operator's recurring Swiss clause closes "Swiss fixed
        // income as well as equity and equity index derivatives", which FSMI
        // is. The German-scope rows never name this family, and the sibling
        // `eurex` tables carry them alone.
        MarketHoursKey::EurexSmi => Some(super::eurex_smi::SMI),
        // The index-futures family reads the operator's shared cash and
        // derivatives holiday calendar (the Paris cell where the calendar is
        // per-market), whose December half days ship `Unsourced` because no
        // banked artifact states the index futures' own half-day instants.
        MarketHoursKey::EuronextIndexFutures => Some(super::euronext_index_futures::TABLE),
        MarketHoursKey::SgxEquityIndexJapan => None,
        MarketHoursKey::SgxEquityIndexChina => None,
        MarketHoursKey::SgxEquityIndexSingapore => None,
        MarketHoursKey::SgxEquityIndexTaiwan => None,
        MarketHoursKey::SgxEquityIndexNtrUsd => None,
        MarketHoursKey::GlobexRoughRice => None,
        MarketHoursKey::GlobexWeather => None,
        MarketHoursKey::GlobexSpotQuoted => None,
        MarketHoursKey::GlobexEventContracts => None,
        MarketHoursKey::GlobexEventContractsBtc => None,
        // No built-in holiday table: the 24/7 era's holiday arrangement for
        // COMEX 100-oz silver is not yet sourced, and the pre-cutover era's
        // energy/metals rows would misstate the era that follows it. The
        // evidence file records the activation condition.
        MarketHoursKey::GlobexSilver100Oz => None,
        MarketHoursKey::GlobexGoldTas => None,
        MarketHoursKey::GlobexSilverTas => None,
        MarketHoursKey::GlobexCopperTas => None,
        MarketHoursKey::GlobexPlatinumTas => None,
        MarketHoursKey::GlobexPalladiumTas => None,
        MarketHoursKey::OandaFx => Some(super::oanda_fx::TABLE),
        MarketHoursKey::OandaTryFx => Some(super::oanda_try_fx::TABLE),
        // One operator statement covers gold, silver and their crosses.
        MarketHoursKey::OandaMetals | MarketHoursKey::OandaMetalCrosses => {
            Some(super::oanda_metals::TABLE)
        }
        MarketHoursKey::OandaUsIndexCfd => Some(super::oanda_us_index_cfd::TABLE),
        MarketHoursKey::OandaUsBondCfd => Some(super::oanda_us_bond_cfd::TABLE),
        MarketHoursKey::OandaPlatinumPalladium => Some(super::oanda_platinum_palladium::TABLE),
        MarketHoursKey::OandaUsCommodityCfd => Some(super::oanda_us_commodity_cfd::TABLE),
        MarketHoursKey::OandaBrent => Some(super::oanda_brent::TABLE),
        MarketHoursKey::OandaChina50Cfd => Some(super::oanda_china50_cfd::TABLE),
        MarketHoursKey::OandaSingapore30Cfd => Some(super::oanda_singapore30_cfd::TABLE),
        MarketHoursKey::AsxSpi200 => Some(super::asx_spi_200::TABLE),
        MarketHoursKey::BmeIbex => Some(super::bme_ibex::TABLE),
        MarketHoursKey::HkexIndexFutures => Some(super::hkex_index_futures::TABLE),
        MarketHoursKey::IceEuropeGilts => Some(super::ice_europe_gilts::TABLE),
        MarketHoursKey::Sgx => None,
        MarketHoursKey::AlwaysOpen => None,
    }
}
