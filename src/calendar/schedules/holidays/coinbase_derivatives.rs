// SPDX-License-Identifier: MIT-0

//! Coinbase Derivatives 23x5 holiday exceptions, 2021-06-28 through 2027-01-04.
//! [Evidence and product scope](../../../../../docs/evidence/coinbase_derivatives.md).

use super::fences::early_close;
use super::{EvidenceTier::T1, HolidayKind::Closed, HolidayTable, holidays};

/// The venue's built-in holiday rows and the window they were audited over.
// Evidence: docs/evidence/coinbase_derivatives.md
pub(crate) static TABLE: &HolidayTable = holidays! {
    coverage: [(2021, 6, 28) ..= (2027, 1, 4)],
    rows: [
        // 2021-07-05 - T1 - CDE-MN-21-03 - Independence Day observed
        (2021, 7, 5, Closed, T1, "CDE-MN-21-03"),
        // 2021-09-06 - T1 - CDE-MN-21-04 - Labor Day
        (2021, 9, 6, Closed, T1, "CDE-MN-21-04"),
        // 2021-11-25 - T1 - CDE-MN-21-06 - Thanksgiving Day
        (2021, 11, 25, Closed, T1, "CDE-MN-21-06"),
        // 2021-11-26 - T1 - CDE-MN-21-06 - Thanksgiving half day: Equity Products 12:15 CT, Energy Products 12:45 CT
        (2021, 11, 26, early_close(12 * 3_600 + 15 * 60), T1, "CDE-MN-21-06"),
        // 2021-12-24 - T1 - CDE-MN-21-07 - Christmas Day observed
        (2021, 12, 24, Closed, T1, "CDE-MN-21-07"),
        // 2022-01-17 - T1 - CDE-MN-22-01 - Martin Luther King Jr. Day
        (2022, 1, 17, Closed, T1, "CDE-MN-22-01"),
        // 2022-02-21 - T1 - CDE-MN-22-02 - Presidents' Day
        (2022, 2, 21, Closed, T1, "CDE-MN-22-02"),
        // 2022-04-15 - T1 - CDE-MN-22-04 - Good Friday
        (2022, 4, 15, Closed, T1, "CDE-MN-22-04"),
        // 2022-05-30 - T1 - CDE-MN-22-05 - Memorial Day
        (2022, 5, 30, Closed, T1, "CDE-MN-22-05"),
        // 2022-06-20 - T1 - CDE-MN-22-06 - Juneteenth
        (2022, 6, 20, Closed, T1, "CDE-MN-22-06"),
        // 2022-07-04 - T1 - CDE-MN-22-07 - Independence Day
        (2022, 7, 4, Closed, T1, "CDE-MN-22-07"),
        // 2022-09-05 - T1 - CDE-MN-22-08 - Labor Day
        (2022, 9, 5, Closed, T1, "CDE-MN-22-08"),
        // 2022-11-24 - T1 - CDE-MN-23-16 - Thanksgiving, recurring arrangement (#296)
        (2022, 11, 24, Closed, T1, "CDE-MN-23-16"),
        // 2022-11-25 - T1 - CDE-MN-23-16 - Thanksgiving half day, recurring arrangement (#296)
        (2022, 11, 25, early_close(12 * 3_600 + 15 * 60), T1, "CDE-MN-23-16"),
        // 2022-12-26 - T1 - CDE-MN-22-11 - Christmas Day observed
        (2022, 12, 26, Closed, T1, "CDE-MN-22-11"),
        // 2023-01-02 - T1 - CDE-MN-23-01 - New Year's Day observed
        (2023, 1, 2, Closed, T1, "CDE-MN-23-01"),
        // 2023-01-16 - T1 - CDE-MN-23-02 - Martin Luther King Jr. Day
        (2023, 1, 16, Closed, T1, "CDE-MN-23-02"),
        // 2023-02-20 - T1 - CDE-MN-23-03 - Presidents' Day
        (2023, 2, 20, Closed, T1, "CDE-MN-23-03"),
        // 2023-04-07 - T1 - CDE-MN-23-07 - Good Friday
        (2023, 4, 7, Closed, T1, "CDE-MN-23-07"),
        // 2023-05-29 - T1 - CDE-MN-23-09 - Memorial Day
        (2023, 5, 29, Closed, T1, "CDE-MN-23-09"),
        // 2023-06-19 - T1 - CDE-MN-23-10 - Juneteenth
        (2023, 6, 19, Closed, T1, "CDE-MN-23-10"),
        // 2023-07-04 - T1 - CDE-MN-23-11 - Independence Day
        (2023, 7, 4, Closed, T1, "CDE-MN-23-11"),
        // 2023-09-04 - T1 - CDE-MN-23-13 - Labor Day
        (2023, 9, 4, Closed, T1, "CDE-MN-23-13"),
        // 2023-11-23 - T1 - CDE-MN-23-16 - Thanksgiving Day
        (2023, 11, 23, Closed, T1, "CDE-MN-23-16"),
        // 2023-11-24 - T1 - CDE-MN-23-16 - Thanksgiving half day: Equity 12:15 CT, Energy 12:45 CT, 23x5 Crypto 12:45 CT
        (2023, 11, 24, early_close(12 * 3_600 + 15 * 60), T1, "CDE-MN-23-16"),
        // 2023-12-25 - T1 - CDE-MN-23-19 - Christmas Day
        (2023, 12, 25, Closed, T1, "CDE-MN-23-19"),
        // 2024-01-01 - T1 - CDE-MN-23-20 - New Year's Day
        (2024, 1, 1, Closed, T1, "CDE-MN-23-20"),
        // 2024-01-15 - T1 - CDE-MN-24-01 - Martin Luther King Jr. Day
        (2024, 1, 15, Closed, T1, "CDE-MN-24-01"),
        // 2024-02-19 - T1 - CDE-MN-24-02 - Presidents' Day
        (2024, 2, 19, Closed, T1, "CDE-MN-24-02"),
        // 2024-03-29 - T1 - CDE-MN-24-04 - Good Friday
        (2024, 3, 29, Closed, T1, "CDE-MN-24-04"),
        // 2024-05-27 - T1 - CDE-MN-24-09 - Memorial Day
        (2024, 5, 27, Closed, T1, "CDE-MN-24-09"),
        // 2024-06-19 - T1 - CDE-MN-24-12 - Juneteenth
        (2024, 6, 19, Closed, T1, "CDE-MN-24-12"),
        // 2024-07-04 - T1 - CDE-MN-24-13 - Independence Day
        (2024, 7, 4, Closed, T1, "CDE-MN-24-13"),
        // 2024-09-02 - T1 - CDE-MN-24-16 - Labor Day
        (2024, 9, 2, Closed, T1, "CDE-MN-24-16"),
        // 2024-11-28 - T1 - CDE-MN-24-21 - Thanksgiving Day
        (2024, 11, 28, Closed, T1, "CDE-MN-24-21"),
        // 2024-11-29 - T1 - CDE-MN-24-21 - Thanksgiving half day; Energy, Metal and Crypto each print 13:45 CT
        (2024, 11, 29, early_close(13 * 3_600 + 45 * 60), T1, "CDE-MN-24-21"),
        // 2024-12-24 - T1 - CDE-MN-24-23 - Christmas Eve half day: Energy and Metal 12:45 CT; the 23x5 Crypto group trades to 16:00 CT
        (2024, 12, 24, early_close(12 * 3_600 + 45 * 60), T1, "CDE-MN-24-23"),
        // 2024-12-25 - T1 - CDE-MN-24-23 - Christmas Day
        (2024, 12, 25, Closed, T1, "CDE-MN-24-23"),
        // 2025-01-01 - T1 - CDE-MN-24-25 - New Year's Day
        (2025, 1, 1, Closed, T1, "CDE-MN-24-25"),
        // 2025-01-20 - T1 - CDE-MN-25-01 - Martin Luther King Jr. Day
        (2025, 1, 20, Closed, T1, "CDE-MN-25-01"),
        // 2025-02-17 - T1 - CDE-MN-25-03 - Presidents' Day
        (2025, 2, 17, Closed, T1, "CDE-MN-25-03"),
        // 2025-04-18 - T1 - CDE-MN-25-15 - Good Friday
        (2025, 4, 18, Closed, T1, "CDE-MN-25-15"),
        // 2025-05-26 - T1 - CDE-MN-25-18 - Memorial Day
        (2025, 5, 26, Closed, T1, "CDE-MN-25-18"),
        // 2025-06-19 - T1 - CDE-MN-25-20 - Juneteenth
        (2025, 6, 19, Closed, T1, "CDE-MN-25-20"),
        // 2025-07-04 - T1 - CDE-MN-25-21 - Independence Day
        (2025, 7, 4, Closed, T1, "CDE-MN-25-21"),
        // 2025-09-01 - T1 - CDE-MN-25-29 - Labor Day
        (2025, 9, 1, Closed, T1, "CDE-MN-25-29"),
        // 2025-11-27 - T1 - CDE-MN-25-37 - Thanksgiving Day
        (2025, 11, 27, Closed, T1, "CDE-MN-25-37"),
        // 2025-11-28 - T1 - CDE-MN-25-37 - Thanksgiving half day: Equity 12:15 CT, Energy & Metal 13:45 CT
        (2025, 11, 28, early_close(12 * 3_600 + 15 * 60), T1, "CDE-MN-25-37"),
        // 2025-12-24 - T1 - CDE-MN-25-41 - Christmas Eve half day: Equity 12:15 CT, Energy & Metal 12:45 CT
        (2025, 12, 24, early_close(12 * 3_600 + 15 * 60), T1, "CDE-MN-25-41"),
        // 2025-12-25 - T1 - CDE-MN-25-41 - Christmas Day
        (2025, 12, 25, Closed, T1, "CDE-MN-25-41"),
        // 2026-01-01 - T1 - CDE-MN-25-42 - New Year's Day, Energy & Metal and Equity closed for holiday; trade date 1/2 opens 1/1 17:00 CT.
        (2026, 1, 1, Closed, T1, "CDE-MN-25-42"),
        // 2026-01-19 - T1 - CDE-MN-26-01 - Martin Luther King Jr. Day
        (2026, 1, 19, Closed, T1, "CDE-MN-26-01"),
        // 2026-02-16 - T1 - CDE-MN-26-05 - Presidents' Day
        (2026, 2, 16, Closed, T1, "CDE-MN-26-05"),
        // 2026-04-03 - T1 - CDE-MN-26-12 - Good Friday
        (2026, 4, 3, Closed, T1, "CDE-MN-26-12"),
        // 2026-05-25 - T1 - CDE-MN-26-23 - Memorial Day
        (2026, 5, 25, Closed, T1, "CDE-MN-26-23"),
        // 2026-06-19 - T1 - CDE-MN-26-27.1 - Juneteenth; the 23x5 and 24x5 tiers close while Gold and Silver stay open with the 24x7 tier.
        (2026, 6, 19, Closed, T1, "CDE-MN-26-27.1"),
        // 2026-07-03 - T1 - CDE-MN-26-29 - Independence Day observed
        (2026, 7, 3, Closed, T1, "CDE-MN-26-29"),
        // 2026-09-07 - T1 - CDE-MN-26-36 - Labor Day
        (2026, 9, 7, Closed, T1, "CDE-MN-26-36"),
        // 2026-11-26 - T1 - CDE-MN-26-41 - Thanksgiving Day
        (2026, 11, 26, Closed, T1, "CDE-MN-26-41"),
        // 2026-11-27 - T1 - CDE-MN-26-41 - Thanksgiving half day
        (2026, 11, 27, early_close(12 * 3_600), T1, "CDE-MN-26-41"),
        // 2026-12-24 - T1 - CDE-MN-26-44.1 - Christmas Eve
        (2026, 12, 24, early_close(12 * 3_600), T1, "CDE-MN-26-44.1"),
        // 2026-12-25 - T1 - CDE-MN-26-44.1 - Christmas Day: both 23x5 groups print "Closed for holiday"
        (2026, 12, 25, Closed, T1, "CDE-MN-26-44.1"),
        // 2027-01-01 - T1 - CDE-MN-26-45 - New Year's Day
        (2027, 1, 1, Closed, T1, "CDE-MN-26-45"),
    ],
};
