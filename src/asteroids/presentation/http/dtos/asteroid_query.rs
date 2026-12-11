use chrono::{NaiveDate, Utc};
use serde::Deserialize;

use crate::asteroids::application::dtos::asteroid_filter::{AsteroidFilter, SortBy};
use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::domain::value_objects::date_range::DateRange;

#[derive(Debug, Deserialize)]
pub struct AsteroidQuery {
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub hazardous: Option<bool>,
    pub min_diameter: Option<f64>,
    pub max_diameter: Option<f64>,
    pub max_distance_km: Option<f64>,
    pub sort: Option<String>,
    pub page: Option<usize>,
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub struct DateQuery {
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
}

pub fn resolve_date_range(
    start: Option<NaiveDate>,
    end: Option<NaiveDate>,
) -> Result<DateRange, ApplicationError> {
    let (start, end) = match (start, end) {
        (Some(start), Some(end)) => (start, end),
        (Some(date), None) | (None, Some(date)) => (date, date),
        (None, None) => {
            let today = Utc::now().date_naive();
            (today, today)
        }
    };

    DateRange::new(start, end).map_err(|_| ApplicationError::InvalidFilter)
}

impl TryFrom<AsteroidQuery> for AsteroidFilter {
    type Error = ApplicationError;

    fn try_from(query: AsteroidQuery) -> Result<Self, Self::Error> {
        let sort = match query.sort.as_deref() {
            None => SortBy::default(),
            Some("name") => SortBy::Name,
            Some("diameter") => SortBy::Diameter,
            Some("distance") => SortBy::Distance,
            _ => return Err(ApplicationError::InvalidFilter),
        };

        Ok(Self {
            date_range: resolve_date_range(query.start_date, query.end_date)?,
            hazardous: query.hazardous,
            min_diameter: query.min_diameter,
            max_diameter: query.max_diameter,
            max_distance_km: query.max_distance_km,
            sort,
            page: query.page.unwrap_or(1),
            limit: query.limit.unwrap_or(20),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_the_single_supplied_date_for_both_bounds() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let expected = DateRange::new(date, date).unwrap();

        assert_eq!(resolve_date_range(Some(date), None), Ok(expected));
        assert_eq!(resolve_date_range(None, Some(date)), Ok(expected));
    }

    #[test]
    fn defaults_to_the_current_utc_day() {
        let before = Utc::now().date_naive();
        let range = resolve_date_range(None, None).unwrap();
        let after = Utc::now().date_naive();

        assert_eq!(range.start(), range.end());
        assert!([before, after].contains(&range.start()));
    }
}
