use chrono::{Days, NaiveDate};

use crate::asteroids::domain::errors::AsteroidError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateRange {
    start: NaiveDate,
    end: NaiveDate,
}

impl DateRange {
    pub fn new(start: NaiveDate, end: NaiveDate) -> Result<Self, AsteroidError> {
        if start > end {
            return Err(AsteroidError::InvalidDateRange);
        }

        Ok(Self { start, end })
    }

    pub fn start(&self) -> NaiveDate {
        self.start
    }

    pub fn end(&self) -> NaiveDate {
        self.end
    }

    pub fn duration_days(&self) -> i64 {
        self.end.signed_duration_since(self.start).num_days()
    }

    pub fn inclusive_days(&self) -> i64 {
        self.duration_days() + 1
    }

    pub fn contains(&self, date: NaiveDate) -> bool {
        self.start <= date && date <= self.end
    }

    pub fn split(&self, max_days: u32) -> Result<Vec<Self>, AsteroidError> {
        let offset = max_days
            .checked_sub(1)
            .ok_or(AsteroidError::InvalidDateRange)?;
        let mut batches = Vec::new();
        let mut start = self.start;

        loop {
            let end = start
                .checked_add_days(Days::new(u64::from(offset)))
                .map_or(self.end, |candidate| candidate.min(self.end));
            batches.push(Self { start, end });

            if end == self.end {
                return Ok(batches);
            }
            start = end.succ_opt().ok_or(AsteroidError::InvalidDateRange)?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_duration_and_inclusive_days() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        let range = DateRange::new(start, end).unwrap();

        assert_eq!(range.start(), start);
        assert_eq!(range.end(), end);
        assert_eq!(range.duration_days(), 5);
        assert_eq!(range.inclusive_days(), 6);
    }

    #[test]
    fn rejects_an_inverted_range() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();

        assert_eq!(
            DateRange::new(start, end),
            Err(AsteroidError::InvalidDateRange)
        );
    }

    #[test]
    fn accepts_a_single_day() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let range = DateRange::new(date, date).unwrap();

        assert_eq!(range.duration_days(), 0);
        assert_eq!(range.inclusive_days(), 1);
        assert!(range.contains(date));
    }

    #[test]
    fn contains_both_endpoints_and_excludes_dates_outside_the_range() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        let range = DateRange::new(start, end).unwrap();

        for (day, expected) in [(9, false), (10, true), (12, true), (15, true), (16, false)] {
            let date = NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
            assert_eq!(range.contains(date), expected, "date: {date}");
        }
    }

    #[test]
    fn splits_without_gaps_or_overlaps() {
        let date = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        let range = DateRange::new(date(1), date(20)).unwrap();
        let batches = range.split(7).unwrap();
        let bounds: Vec<_> = batches
            .iter()
            .map(|batch| (batch.start(), batch.end()))
            .collect();

        assert_eq!(
            bounds,
            [
                (date(1), date(7)),
                (date(8), date(14)),
                (date(15), date(20))
            ]
        );
        assert_eq!(range.split(0), Err(AsteroidError::InvalidDateRange));
    }

    #[test]
    fn splits_at_the_maximum_representable_date() {
        let end = NaiveDate::MAX;
        let start = end.pred_opt().unwrap();
        let range = DateRange::new(start, end).unwrap();

        assert_eq!(range.split(7).unwrap(), [range]);
        assert_eq!(
            range.split(1).unwrap(),
            [
                DateRange::new(start, start).unwrap(),
                DateRange::new(end, end).unwrap(),
            ]
        );
    }
}
