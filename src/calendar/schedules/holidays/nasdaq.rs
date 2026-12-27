// SPDX-License-Identifier: MIT-0

//! The Nasdaq Stock Market holiday rows, 2010-01-01..2027-12-31. See [the evidence record](../../../../../docs/evidence/nasdaq.md).

use super::EvidenceTier::T1;
use super::HolidayKind::{Closed, ReplacementBlocks};
use super::fences::early_close;
use super::{HolidayTable, holidays};
use crate::calendar::ExceptionBlock;

// Evidence: docs/evidence/nasdaq.md.
static ABBREVIATED_DAY: [ExceptionBlock; 3] = [
    ExceptionBlock::extended(0, 4 * 3_600, 9 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 9 * 3_600 + 30 * 60, 13 * 3_600),
    ExceptionBlock::extended(0, 13 * 3_600, 17 * 3_600),
];

static ABBREVIATED_DAY_WITH_NIGHT: [ExceptionBlock; 4] = [
    ExceptionBlock::extended(-1, 21 * 3_600, 3 * 3_600 + 55 * 60),
    ExceptionBlock::extended(0, 4 * 3_600, 9 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 9 * 3_600 + 30 * 60, 13 * 3_600),
    ExceptionBlock::extended(0, 13 * 3_600, 17 * 3_600),
];

static ABBREVIATED_DAY_PRE_2013_03_18: [ExceptionBlock; 3] = [
    ExceptionBlock::extended(0, 7 * 3_600, 9 * 3_600 + 30 * 60),
    ExceptionBlock::regular(0, 9 * 3_600 + 30 * 60, 13 * 3_600),
    ExceptionBlock::extended(0, 13 * 3_600, 17 * 3_600),
];

/// The Nasdaq Stock Market's built-in holiday rows and audited windows.
// Evidence: docs/evidence/nasdaq.md
pub(crate) static TABLE: &HolidayTable = holidays! {
    coverage: [(2010, 1, 1) ..= (2027, 12, 31)],
    rows: [
        // 2010 - NQ-HOL-2010; the 11-26 early close prints as TBA on the
        // sheet and its time comes from the operator's own alert.
        (2010, 1, 1, Closed, T1, "NQ-HOL-2010"),
        (2010, 1, 18, Closed, T1, "NQ-HOL-2010"),
        (2010, 2, 15, Closed, T1, "NQ-HOL-2010"),
        (2010, 4, 2, Closed, T1, "NQ-HOL-2010"),
        (2010, 5, 31, Closed, T1, "NQ-HOL-2010"),
        (2010, 7, 5, Closed, T1, "NQ-HOL-2010"),
        (2010, 9, 6, Closed, T1, "NQ-HOL-2010"),
        (2010, 11, 25, Closed, T1, "NQ-HOL-2010"),
        (2010, 11, 26, ReplacementBlocks(&ABBREVIATED_DAY_PRE_2013_03_18), T1, "NQ-ETA-2010-73"),
        (2010, 12, 24, Closed, T1, "NQ-HOL-2010"),
        // 2011 - NQ-HOL-2011; 11-25 early close prints as TBA on the sheet
        // and its time comes from the operator's own alert.
        (2011, 1, 17, Closed, T1, "NQ-HOL-2011"),
        (2011, 2, 21, Closed, T1, "NQ-HOL-2011"),
        (2011, 4, 22, Closed, T1, "NQ-HOL-2011"),
        (2011, 5, 30, Closed, T1, "NQ-HOL-2011"),
        (2011, 7, 4, Closed, T1, "NQ-HOL-2011"),
        (2011, 9, 5, Closed, T1, "NQ-HOL-2011"),
        (2011, 11, 24, Closed, T1, "NQ-HOL-2011"),
        (2011, 11, 25, ReplacementBlocks(&ABBREVIATED_DAY_PRE_2013_03_18), T1, "NQ-ETA-2011-54"),
        (2011, 12, 26, Closed, T1, "NQ-HOL-2011"),
        // 2012 - NQ-HOL-2011 (2012 table) + ETA2012-44 for the Sandy Monday
        // closure and ETA2012-45 for the Sandy Tuesday closure.
        (2012, 1, 2, Closed, T1, "NQ-HOL-2011"),
        (2012, 1, 16, Closed, T1, "NQ-HOL-2011"),
        (2012, 2, 20, Closed, T1, "NQ-HOL-2011"),
        (2012, 4, 6, Closed, T1, "NQ-HOL-2011"),
        (2012, 5, 28, Closed, T1, "NQ-HOL-2011"),
        (2012, 7, 3, ReplacementBlocks(&ABBREVIATED_DAY_PRE_2013_03_18), T1, "NQ-DTN-2012-20"),
        (2012, 7, 4, Closed, T1, "NQ-HOL-2012"),
        (2012, 9, 3, Closed, T1, "NQ-HOL-2012"),
        (2012, 10, 29, Closed, T1, "NQ-SANDY-2012"),
        // 2012-10-30 - T1 - NQ-ETA-2012-45 - Hurricane Sandy Tuesday: the
        // operator's own alert states the closure unconditionally ("NASDAQ
        // OMX will close all U.S. equity and derivatives exchanges ... on
        // Tuesday, October 30th").
        (2012, 10, 30, Closed, T1, "NQ-ETA-2012-45"),
        (2012, 11, 22, Closed, T1, "NQ-HOL-2012"),
        (2012, 11, 23, ReplacementBlocks(&ABBREVIATED_DAY_PRE_2013_03_18), T1, "NQ-DTN-2012-34"),
        (2012, 12, 24, early_close(13 * 3_600), T1, "NQ-HOL-2012"),
        (2012, 12, 25, Closed, T1, "NQ-HOL-2012"),
        // 2013 - NQ-HOL-2013.
        (2013, 1, 1, Closed, T1, "NQ-HOL-2013"),
        (2013, 1, 21, Closed, T1, "NQ-HOL-2013"),
        (2013, 2, 18, Closed, T1, "NQ-HOL-2013"),
        (2013, 3, 29, Closed, T1, "NQ-HOL-2013"),
        (2013, 5, 27, Closed, T1, "NQ-HOL-2013"),
        (2013, 7, 3, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2013-63"),
        (2013, 7, 4, Closed, T1, "NQ-HOL-2013"),
        (2013, 9, 2, Closed, T1, "NQ-HOL-2013"),
        (2013, 11, 28, Closed, T1, "NQ-HOL-2013"),
        (2013, 11, 29, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-DTN-2013-51"),
        (2013, 12, 24, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2013-119"),
        (2013, 12, 25, Closed, T1, "NQ-HOL-2013"),
        // 2014 - NQ-HOL-2014.
        (2014, 1, 1, Closed, T1, "NQ-HOL-2014"),
        (2014, 1, 20, Closed, T1, "NQ-HOL-2014"),
        (2014, 2, 17, Closed, T1, "NQ-HOL-2014"),
        (2014, 4, 18, Closed, T1, "NQ-HOL-2014"),
        (2014, 5, 26, Closed, T1, "NQ-HOL-2014"),
        (2014, 7, 3, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2014-43"),
        (2014, 7, 4, Closed, T1, "NQ-HOL-2014"),
        (2014, 9, 1, Closed, T1, "NQ-HOL-2014"),
        (2014, 11, 27, Closed, T1, "NQ-HOL-2014"),
        (2014, 11, 28, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-DTN-2014-39"),
        (2014, 12, 24, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2014-127"),
        (2014, 12, 25, Closed, T1, "NQ-HOL-2014"),
        // 2015 - NQ-HOL-2015: Independence Day observed Friday July 3.
        (2015, 1, 1, Closed, T1, "NQ-HOL-2015"),
        (2015, 1, 19, Closed, T1, "NQ-HOL-2015"),
        (2015, 2, 16, Closed, T1, "NQ-HOL-2015"),
        (2015, 4, 3, Closed, T1, "NQ-HOL-2015"),
        (2015, 5, 25, Closed, T1, "NQ-HOL-2015"),
        (2015, 7, 3, Closed, T1, "NQ-HOL-2015"),
        (2015, 9, 7, Closed, T1, "NQ-HOL-2015"),
        (2015, 11, 26, Closed, T1, "NQ-HOL-2015"),
        (2015, 11, 27, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2015-182"),
        (2015, 12, 24, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-UTP-2015-21"),
        (2015, 12, 25, Closed, T1, "NQ-HOL-2015"),
        // 2016 - NQ-HOL-2015 (2016 table).
        (2016, 1, 1, Closed, T1, "NQ-HOL-2015"),
        (2016, 1, 18, Closed, T1, "NQ-HOL-2015"),
        (2016, 2, 15, Closed, T1, "NQ-HOL-2015"),
        (2016, 3, 25, Closed, T1, "NQ-HOL-2015"),
        (2016, 5, 30, Closed, T1, "NQ-HOL-2015"),
        (2016, 7, 4, Closed, T1, "NQ-HOL-2015"),
        (2016, 9, 5, Closed, T1, "NQ-HOL-2015"),
        (2016, 11, 24, Closed, T1, "NQ-HOL-2015"),
        (2016, 11, 25, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2016-292"),
        (2016, 12, 26, Closed, T1, "NQ-HOL-2015"),
        // 2017 - NQ-HOL-2017 (the December-2016 capture of the 2017 page).
        (2017, 1, 2, Closed, T1, "NQ-HOL-2017"),
        (2017, 1, 16, Closed, T1, "NQ-HOL-2017"),
        (2017, 2, 20, Closed, T1, "NQ-HOL-2017"),
        (2017, 4, 14, Closed, T1, "NQ-HOL-2017"),
        (2017, 5, 29, Closed, T1, "NQ-HOL-2017"),
        (2017, 7, 3, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2017-140"),
        (2017, 7, 4, Closed, T1, "NQ-HOL-2017"),
        (2017, 9, 4, Closed, T1, "NQ-HOL-2017"),
        (2017, 11, 23, Closed, T1, "NQ-HOL-2017"),
        (2017, 11, 24, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-UTP-2017-13"),
        (2017, 12, 25, Closed, T1, "NQ-HOL-2017"),
        // 2018 - NQ-HOL-2018 (the December-2017 capture of the 2018 page).
        (2018, 1, 1, Closed, T1, "NQ-HOL-2018"),
        (2018, 1, 15, Closed, T1, "NQ-HOL-2018"),
        (2018, 2, 19, Closed, T1, "NQ-HOL-2018"),
        (2018, 3, 30, Closed, T1, "NQ-HOL-2018"),
        (2018, 5, 28, Closed, T1, "NQ-HOL-2018"),
        (2018, 7, 3, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2018-49"),
        (2018, 7, 4, Closed, T1, "NQ-HOL-2018"),
        (2018, 9, 3, Closed, T1, "NQ-HOL-2018"),
        (2018, 11, 22, Closed, T1, "NQ-HOL-2018"),
        (2018, 11, 23, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2018-92"),
        (2018, 12, 5, Closed, T1, "NQ-ETA-2018-98"),
        (2018, 12, 24, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-UTP-2018-17"),
        (2018, 12, 25, Closed, T1, "NQ-HOL-2018"),
        // 2019 - NQ-HOL-2019 (the December-2018 capture of the 2019 page).
        (2019, 1, 1, Closed, T1, "NQ-HOL-2019"),
        (2019, 1, 21, Closed, T1, "NQ-HOL-2019"),
        (2019, 2, 18, Closed, T1, "NQ-HOL-2019"),
        (2019, 4, 19, Closed, T1, "NQ-HOL-2019"),
        (2019, 5, 27, Closed, T1, "NQ-HOL-2019"),
        (2019, 7, 3, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2019-50"),
        (2019, 7, 4, Closed, T1, "NQ-HOL-2019"),
        (2019, 9, 2, Closed, T1, "NQ-HOL-2019"),
        (2019, 11, 28, Closed, T1, "NQ-HOL-2019"),
        (2019, 11, 29, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2019-87"),
        (2019, 12, 24, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2019-93"),
        (2019, 12, 25, Closed, T1, "NQ-HOL-2019"),
        // 2020 - NQ-HOL-2020 (the July-2020 capture of the 2020 page).
        (2020, 1, 1, Closed, T1, "NQ-HOL-2020"),
        (2020, 1, 20, Closed, T1, "NQ-HOL-2020"),
        (2020, 2, 17, Closed, T1, "NQ-HOL-2020"),
        (2020, 4, 10, Closed, T1, "NQ-HOL-2020"),
        (2020, 5, 25, Closed, T1, "NQ-HOL-2020"),
        (2020, 7, 3, Closed, T1, "NQ-HOL-2020"),
        (2020, 9, 7, Closed, T1, "NQ-HOL-2020"),
        (2020, 11, 26, Closed, T1, "NQ-HOL-2020"),
        (2020, 11, 27, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2020-76"),
        (2020, 12, 24, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2020-85"),
        (2020, 12, 25, Closed, T1, "NQ-HOL-2020"),
        // 2021 - NQ-HOL-2021 (the December-2020 capture of the 2021 page).
        (2021, 1, 1, Closed, T1, "NQ-HOL-2021"),
        (2021, 1, 18, Closed, T1, "NQ-HOL-2021"),
        (2021, 2, 15, Closed, T1, "NQ-HOL-2021"),
        (2021, 4, 2, Closed, T1, "NQ-HOL-2021"),
        (2021, 5, 31, Closed, T1, "NQ-HOL-2021"),
        (2021, 7, 5, Closed, T1, "NQ-HOL-2021"),
        (2021, 9, 6, Closed, T1, "NQ-HOL-2021"),
        (2021, 11, 25, Closed, T1, "NQ-HOL-2021"),
        (2021, 11, 26, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-UTP-2021-15"),
        (2021, 12, 24, Closed, T1, "NQ-HOL-2021"),
        // 2022 - NQ-HOL-2022 (the December-2021 capture of the 2022 page);
        // Juneteenth enters the grid, observed Monday June 20.
        (2022, 1, 17, Closed, T1, "NQ-HOL-2022"),
        (2022, 2, 21, Closed, T1, "NQ-HOL-2022"),
        (2022, 4, 15, Closed, T1, "NQ-HOL-2022"),
        (2022, 5, 30, Closed, T1, "NQ-HOL-2022"),
        (2022, 6, 20, Closed, T1, "NQ-HOL-2022"),
        (2022, 7, 4, Closed, T1, "NQ-HOL-2022"),
        (2022, 9, 5, Closed, T1, "NQ-HOL-2022"),
        (2022, 11, 24, Closed, T1, "NQ-HOL-2022"),
        (2022, 11, 25, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2022-99"),
        (2022, 12, 26, Closed, T1, "NQ-HOL-2022"),
        // 2023 - NQ-HOL-2023 (the December-2022 capture of the 2023 page).
        (2023, 1, 2, Closed, T1, "NQ-HOL-2023"),
        (2023, 1, 16, Closed, T1, "NQ-HOL-2023"),
        (2023, 2, 20, Closed, T1, "NQ-HOL-2023"),
        (2023, 4, 7, Closed, T1, "NQ-HOL-2023"),
        (2023, 5, 29, Closed, T1, "NQ-HOL-2023"),
        (2023, 6, 19, Closed, T1, "NQ-HOL-2023"),
        (2023, 7, 3, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-UTP-2023-11"),
        (2023, 7, 4, Closed, T1, "NQ-HOL-2023"),
        (2023, 9, 4, Closed, T1, "NQ-HOL-2023"),
        (2023, 11, 23, Closed, T1, "NQ-HOL-2023"),
        (2023, 11, 24, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2023-61"),
        (2023, 12, 25, Closed, T1, "NQ-HOL-2023"),
        // 2024 - NQ-HOL-2024 (the December-2023 capture of the 2024 page).
        (2024, 1, 1, Closed, T1, "NQ-HOL-2024"),
        (2024, 1, 15, Closed, T1, "NQ-HOL-2024"),
        (2024, 2, 19, Closed, T1, "NQ-HOL-2024"),
        (2024, 3, 29, Closed, T1, "NQ-HOL-2024"),
        (2024, 5, 27, Closed, T1, "NQ-HOL-2024"),
        (2024, 6, 19, Closed, T1, "NQ-HOL-2024"),
        (2024, 7, 3, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-UTP-2024-09"),
        (2024, 7, 4, Closed, T1, "NQ-HOL-2024"),
        (2024, 9, 2, Closed, T1, "NQ-HOL-2024"),
        (2024, 11, 28, Closed, T1, "NQ-HOL-2024"),
        (2024, 11, 29, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2024-77"),
        (2024, 12, 24, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2024-84"),
        (2024, 12, 25, Closed, T1, "NQ-HOL-2024"),
        // 2025 - NQ-HOL-2025 (the December-2024 capture of the 2025 page),
        // plus the operator's own mourning-day alert for 2025-01-09.
        (2025, 1, 1, Closed, T1, "NQ-HOL-2025"),
        // 2025-01-09 - T1 - NQ-ETA-2025-1 - National Day of Mourning for
        // President Carter: the operator's own alert states "Nasdaq U.S.
        // equities markets ... will be closed on Thursday, January 9, 2025".
        (2025, 1, 9, Closed, T1, "NQ-ETA-2025-1"),
        (2025, 1, 20, Closed, T1, "NQ-HOL-2025"),
        (2025, 2, 17, Closed, T1, "NQ-HOL-2025"),
        (2025, 4, 18, Closed, T1, "NQ-HOL-2025"),
        (2025, 5, 26, Closed, T1, "NQ-HOL-2025"),
        (2025, 6, 19, Closed, T1, "NQ-HOL-2025"),
        (2025, 7, 3, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-UTP-2025-14"),
        (2025, 7, 4, Closed, T1, "NQ-HOL-2025"),
        (2025, 9, 1, Closed, T1, "NQ-HOL-2025"),
        (2025, 11, 27, Closed, T1, "NQ-HOL-2025"),
        (2025, 11, 28, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2025-92"),
        (2025, 12, 24, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2025-99"),
        (2025, 12, 25, Closed, T1, "NQ-HOL-2025"),
        // 2026 - NQ-HOL-2026 (live operator calendar page).
        (2026, 1, 1, Closed, T1, "NQ-HOL-2026"),
        (2026, 1, 19, Closed, T1, "NQ-HOL-2026"),
        (2026, 2, 16, Closed, T1, "NQ-HOL-2026"),
        (2026, 4, 3, Closed, T1, "NQ-HOL-2026"),
        (2026, 5, 25, Closed, T1, "NQ-HOL-2026"),
        (2026, 6, 19, Closed, T1, "NQ-HOL-2026"),
        (2026, 7, 3, Closed, T1, "NQ-HOL-2026"),
        (2026, 9, 7, Closed, T1, "NQ-HOL-2026"),
        (2026, 11, 26, Closed, T1, "NQ-HOL-2026"),
        (2026, 11, 27, ReplacementBlocks(&ABBREVIATED_DAY), T1, "NQ-ETA-2026-69"),
        (2026, 12, 24, ReplacementBlocks(&ABBREVIATED_DAY_WITH_NIGHT), T1, "NQ-HOL-2026"),
        (2026, 12, 25, Closed, T1, "NQ-HOL-2026"),
        // 2027 trading calendar and Scheduled Early Close rule.
        (2027, 1, 1, Closed, T1, "NQ-HOL-2027"),
        (2027, 1, 18, Closed, T1, "NQ-HOL-2027"),
        (2027, 2, 15, Closed, T1, "NQ-HOL-2027"),
        (2027, 3, 26, Closed, T1, "NQ-HOL-2027"),
        (2027, 5, 31, Closed, T1, "NQ-HOL-2027"),
        (2027, 6, 18, Closed, T1, "NQ-HOL-2027"),
        (2027, 7, 5, Closed, T1, "NQ-HOL-2027"),
        (2027, 9, 6, Closed, T1, "NQ-HOL-2027"),
        (2027, 11, 25, Closed, T1, "NQ-HOL-2027"),
        (2027, 11, 26, ReplacementBlocks(&ABBREVIATED_DAY_WITH_NIGHT), T1, "NQ-HOL-2027"),
        (2027, 12, 24, Closed, T1, "NQ-HOL-2027"),
    ],
};
