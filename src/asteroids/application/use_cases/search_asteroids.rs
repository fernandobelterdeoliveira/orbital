use crate::asteroids::application::dtos::asteroid_filter::{AsteroidFilter, SortBy};
use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;
use crate::asteroids::domain::entities::asteroid::Asteroid;

pub struct SearchAsteroids<P: AsteroidProvider> {
    provider: P,
}

pub struct SearchResult {
    pub items: Vec<Asteroid>,
    pub total: usize,
    pub page: usize,
    pub limit: usize,
}

impl<P: AsteroidProvider> SearchAsteroids<P> {
    pub fn new(provider: P) -> Self {
        Self { provider }
    }

    pub async fn execute(&self, filter: AsteroidFilter) -> Result<SearchResult, ApplicationError> {
        Self::validate_filter(&filter)?;
        let offset = (filter.page - 1)
            .checked_mul(filter.limit)
            .ok_or(ApplicationError::InvalidPagination)?;

        let mut asteroids = self.provider.fetch(&filter.date_range).await?;

        if let Some(hazardous) = filter.hazardous {
            asteroids.retain(|asteroid| asteroid.potentially_hazardous() == hazardous);
        }
        if let Some(min) = filter.min_diameter {
            asteroids.retain(|asteroid| asteroid.diameter_m() >= min);
        }
        if let Some(max) = filter.max_diameter {
            asteroids.retain(|asteroid| asteroid.diameter_m() <= max);
        }

        let closest_distance_km = |asteroid: &Asteroid| {
            asteroid
                .closest_approach()
                .map(|approach| approach.miss_distance_km())
        };
        if let Some(max) = filter.max_distance_km {
            asteroids.retain(|asteroid| closest_distance_km(asteroid).is_some_and(|km| km <= max));
        }

        asteroids.sort_by(|a, b| {
            let order = match filter.sort {
                SortBy::Name => a.name().cmp(b.name()),
                SortBy::Diameter => a.diameter_m().total_cmp(&b.diameter_m()),
                SortBy::Distance => closest_distance_km(a)
                    .unwrap_or(f64::INFINITY)
                    .total_cmp(&closest_distance_km(b).unwrap_or(f64::INFINITY)),
            };

            order.then_with(|| a.id().cmp(b.id()))
        });

        let total = asteroids.len();
        let items = asteroids
            .into_iter()
            .skip(offset)
            .take(filter.limit)
            .collect();

        Ok(SearchResult {
            items,
            total,
            page: filter.page,
            limit: filter.limit,
        })
    }

    fn validate_filter(filter: &AsteroidFilter) -> Result<(), ApplicationError> {
        if filter.page == 0 || !(1..=100).contains(&filter.limit) {
            return Err(ApplicationError::InvalidPagination);
        }

        for value in [
            filter.min_diameter,
            filter.max_diameter,
            filter.max_distance_km,
        ]
        .into_iter()
        .flatten()
        {
            if !value.is_finite() || value < 0.0 {
                return Err(ApplicationError::InvalidFilter);
            }
        }

        if let (Some(min), Some(max)) = (filter.min_diameter, filter.max_diameter)
            && min > max
        {
            return Err(ApplicationError::InvalidFilter);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use chrono::NaiveDate;

    use super::*;
    use crate::asteroids::domain::value_objects::close_approach::CloseApproach;
    use crate::asteroids::domain::value_objects::date_range::DateRange;

    struct SampleProvider(DateRange);

    #[async_trait]
    impl AsteroidProvider for SampleProvider {
        async fn fetch(&self, range: &DateRange) -> Result<Vec<Asteroid>, ApplicationError> {
            assert_eq!(*range, self.0);
            Ok([
                ("03", &[200.0, 50.0][..]),
                ("01", &[][..]),
                ("04", &[300.0][..]),
                ("02", &[25.0][..]),
            ]
            .into_iter()
            .map(|(id, distances)| {
                let mut asteroid = Asteroid::new(id.into(), "Sample".into(), 100.0, true).unwrap();
                for &distance in distances {
                    asteroid.add_close_approach(
                        CloseApproach::new("2026-12-10".into(), 100.0, distance, "Earth".into())
                            .unwrap(),
                    );
                }
                asteroid
            })
            .collect())
        }
    }

    #[tokio::test]
    async fn sorts_by_closest_approach_with_missing_distances_last() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let date_range = DateRange::new(date, date).unwrap();
        let result = SearchAsteroids::new(SampleProvider(date_range))
            .execute(AsteroidFilter {
                date_range,
                hazardous: None,
                min_diameter: None,
                max_diameter: None,
                max_distance_km: None,
                sort: SortBy::Distance,
                page: 1,
                limit: 20,
            })
            .await
            .unwrap();

        let ids: Vec<_> = result.items.iter().map(Asteroid::id).collect();
        assert_eq!(ids, ["02", "03", "04", "01"]);
    }

    #[tokio::test]
    async fn applies_the_inclusive_distance_limit_before_pagination() {
        let start = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let end = NaiveDate::from_ymd_opt(2026, 12, 12).unwrap();
        let date_range = DateRange::new(start, end).unwrap();
        let result = SearchAsteroids::new(SampleProvider(date_range))
            .execute(AsteroidFilter {
                date_range,
                hazardous: None,
                min_diameter: None,
                max_diameter: None,
                max_distance_km: Some(50.0),
                sort: SortBy::Distance,
                page: 2,
                limit: 1,
            })
            .await
            .unwrap();

        assert_eq!(result.total, 2);
        let ids: Vec<_> = result.items.iter().map(Asteroid::id).collect();
        assert_eq!(ids, ["03"]);
    }
}
