// SPDX-License-Identifier: MIT-0

//! Normal-week open duration for fixed and date-aware schedules.

use jiff::Timestamp;

use super::gate::SourceGate;
use super::schedule::{QueryContext, RuleSet, find_occurrence, rules};
use crate::calendar::rule::{SECONDS_PER_NORMAL_WEEK, SessionKind, normal_week_rule_intervals};
use crate::calendar::schedules::HoursProfile;

const WEEK_SECONDS: i64 = SECONDS_PER_NORMAL_WEEK.cast_signed();

fn union_seconds(mut intervals: Vec<(u64, u64)>) -> u64 {
    intervals.sort_unstable();
    let mut total = 0_u64;
    let mut merged: Option<(u64, u64)> = None;
    for (start, end) in intervals {
        match merged {
            Some((current_start, current_end)) if start <= current_end => {
                merged = Some((current_start, current_end.max(end)));
            }
            Some((current_start, current_end)) => {
                total = total.saturating_add(current_end.saturating_sub(current_start));
                merged = Some((start, end));
            }
            None => merged = Some((start, end)),
        }
    }
    if let Some((start, end)) = merged {
        total = total.saturating_add(end.saturating_sub(start));
    }
    total.min(SECONDS_PER_NORMAL_WEEK)
}

pub(in crate::calendar) fn fixed_normal_week_open_seconds(hours: HoursProfile<'_>) -> u64 {
    let intervals = rules(hours, RuleSet::Sessions(SessionKind::Both))
        .flat_map(normal_week_rule_intervals)
        .collect();
    union_seconds(intervals)
}

pub(in crate::calendar) fn normal_week_open_seconds_containing<G: SourceGate>(
    context: &QueryContext<'_, G>,
    instant: Timestamp,
) -> Result<u64, G::Error> {
    let tz = context.tz();
    let local_day = tz.to_datetime(instant).date();
    let weekday = i64::from(local_day.weekday().to_monday_zero_offset());
    let Some(monday) = local_day
        .checked_sub(jiff::SignedDuration::from_hours(24 * (weekday)))
        .ok()
    else {
        let selected = context.profile_for_open_day(local_day);
        return Ok(fixed_normal_week_open_seconds(selected));
    };
    let mut intervals = Vec::new();

    for offset in -1_i64..=6 {
        let Some(open_day) = monday
            .checked_add(jiff::SignedDuration::from_hours(24 * (offset)))
            .ok()
        else {
            continue;
        };
        // The probe never stops the scan: it collects every occurrence, normal
        // or caller-supplied, that opens on this local day.
        let _: Option<()> = find_occurrence(
            context,
            open_day,
            RuleSet::Sessions(SessionKind::Both),
            false,
            None,
            |resolved_open, resolved_close| {
                let local_open = tz.to_datetime(resolved_open);
                let local_close = tz.to_datetime(resolved_close);
                let start = local_open
                    .date()
                    .duration_since(monday)
                    .as_secs()
                    .saturating_add(
                        local_open
                            .time()
                            .duration_since(jiff::civil::Time::midnight())
                            .as_secs(),
                    );
                let end = local_close
                    .date()
                    .duration_since(monday)
                    .as_secs()
                    .saturating_add(
                        local_close
                            .time()
                            .duration_since(jiff::civil::Time::midnight())
                            .as_secs(),
                    );
                let clipped_start = start.max(0);
                let clipped_end = end.min(WEEK_SECONDS);
                if clipped_start < clipped_end
                    && let (Ok(start), Ok(end)) =
                        (u64::try_from(clipped_start), u64::try_from(clipped_end))
                {
                    intervals.push((start, end));
                }
                None
            },
        )?;
    }
    Ok(union_seconds(intervals))
}
