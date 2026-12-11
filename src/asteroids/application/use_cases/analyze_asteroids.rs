use std::collections::BTreeMap;

use chrono::NaiveDate;

use crate::asteroids::application::dtos::asteroid_analytics::{
    AsteroidAnalytics, DailyApproaches, DiameterBin, Distribution,
};
use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;
use crate::asteroids::domain::value_objects::date_range::DateRange;

pub struct AnalyzeAsteroids<P: AsteroidProvider> {
    provider: P,
}

impl<P: AsteroidProvider> AnalyzeAsteroids<P> {
    pub fn new(provider: P) -> Self {
        Self { provider }
    }

    pub async fn execute(&self, range: &DateRange) -> Result<AsteroidAnalytics, ApplicationError> {
        let asteroids = self.provider.fetch(range).await?;
        let mut diameters = Vec::new();
        let mut approaches = Vec::new();
        let mut hazardous = 0;
        let mut daily = BTreeMap::new();

        for asteroid in asteroids {
            let previous_count = approaches.len();
            for approach in asteroid.close_approaches() {
                let date = NaiveDate::parse_from_str(approach.date(), "%Y-%m-%d")
                    .map_err(|_| ApplicationError::InvalidData)?;
                if range.contains(date) {
                    approaches.push((approach.velocity_kmh(), approach.miss_distance_km()));
                    let entry = daily.entry(date).or_insert(DailyApproaches {
                        date,
                        approaches: 0,
                        potentially_hazardous_approaches: 0,
                    });
                    entry.approaches += 1;
                    entry.potentially_hazardous_approaches +=
                        usize::from(asteroid.potentially_hazardous());
                }
            }
            if approaches.len() > previous_count {
                diameters.push(asteroid.diameter_m());
                hazardous += usize::from(asteroid.potentially_hazardous());
            }
        }

        let (mut velocities, mut distances): (Vec<_>, Vec<_>) = approaches.iter().copied().unzip();
        let diameter_histogram = diameter_histogram(&diameters);
        Ok(AsteroidAnalytics {
            start_date: range.start(),
            end_date: range.end(),
            asteroid_count: diameters.len(),
            potentially_hazardous_asteroid_count: hazardous,
            approach_count: approaches.len(),
            diameter_m: describe(&mut diameters),
            velocity_kmh: describe(&mut velocities),
            miss_distance_km: describe(&mut distances),
            velocity_distance_pearson_r: pearson(&approaches),
            diameter_histogram,
            daily_approaches: daily.into_values().collect(),
        })
    }
}

fn describe(values: &mut [f64]) -> Distribution {
    if values.is_empty() {
        return Distribution::default();
    }

    values.sort_unstable_by(f64::total_cmp);
    let min = values[0];
    let max = values[values.len() - 1];
    // Center before scaling to retain small differences at large magnitudes.
    let scale = if max == min { 1.0 } else { max - min };
    let normalized = || values.iter().map(|value| (value - min) / scale);
    let count = values.len() as f64;
    let mean = normalized().sum::<f64>() / count;
    let variance = normalized()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / count;
    let std_dev = scale * variance.sqrt();
    let variance = std_dev * std_dev;

    Distribution {
        count: values.len(),
        min: Some(min),
        max: Some(max),
        mean: Some(mean.mul_add(scale, min).min(max)),
        median: Some(quantile(values, 0.5)),
        population_variance: variance.is_finite().then_some(variance),
        population_std_dev: Some(std_dev),
        p05: Some(quantile(values, 0.05)),
        p95: Some(quantile(values, 0.95)),
    }
}

// Linear interpolation between adjacent order statistics (Hyndman–Fan type 7).
fn quantile(sorted: &[f64], probability: f64) -> f64 {
    let position = (sorted.len() - 1) as f64 * probability;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    (sorted[upper] - sorted[lower]).mul_add(position.fract(), sorted[lower])
}

fn pearson(pairs: &[(f64, f64)]) -> Option<f64> {
    let &(first_x, first_y) = pairs.first()?;
    let (scale_x, scale_y) = pairs.iter().fold((0.0_f64, 0.0_f64), |(sx, sy), &(x, y)| {
        (sx.max((x - first_x).abs()), sy.max((y - first_y).abs()))
    });
    if scale_x == 0.0 || scale_y == 0.0 {
        return None;
    }

    let normalized = || {
        pairs
            .iter()
            .map(|&(x, y)| ((x - first_x) / scale_x, (y - first_y) / scale_y))
    };
    let (sum_x, sum_y) = normalized().fold((0.0, 0.0), |(sx, sy), (x, y)| (sx + x, sy + y));
    let count = pairs.len() as f64;
    let (mean_x, mean_y) = (sum_x / count, sum_y / count);
    let (xx, yy, xy) = normalized().fold((0.0, 0.0, 0.0), |(xx, yy, xy), (x, y)| {
        let dx = x - mean_x;
        let dy = y - mean_y;
        (xx + dx * dx, yy + dy * dy, xy + dx * dy)
    });

    Some((xy / (xx.sqrt() * yy.sqrt())).clamp(-1.0, 1.0))
}

fn diameter_histogram(diameters: &[f64]) -> Vec<DiameterBin> {
    const LOWER_BOUNDS: [f64; 6] = [0.0, 50.0, 100.0, 250.0, 500.0, 1_000.0];
    let mut counts = [0; LOWER_BOUNDS.len()];
    for diameter in diameters {
        counts[LOWER_BOUNDS.partition_point(|bound| bound <= diameter) - 1] += 1;
    }

    LOWER_BOUNDS
        .iter()
        .enumerate()
        .map(|(index, &min_m)| DiameterBin {
            min_m,
            max_m_exclusive: LOWER_BOUNDS.get(index + 1).copied(),
            count: counts[index],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: Option<f64>, expected: f64) {
        assert!(
            (actual.unwrap() - expected).abs() <= 1e-12,
            "{actual:?} vs {expected}"
        );
    }

    #[test]
    fn matches_known_population_statistics_and_interpolated_percentiles() {
        let stats = describe(&mut [4.0, 2.0, 1.0, 3.0]);
        assert_eq!(stats.count, 4);
        assert_close(stats.mean, 2.5);
        assert_close(stats.median, 2.5);
        assert_close(stats.population_variance, 1.25);
        assert_close(stats.population_std_dev, 1.25_f64.sqrt());
        assert_close(stats.p05, 1.15);
        assert_close(stats.p95, 3.85);
    }

    #[test]
    fn retains_variance_with_large_offsets_and_handles_empty_sets() {
        let origin = 10_000_000_000_000_000.0;
        let stats = describe(&mut [origin, origin + 2.0, origin + 4.0]);
        assert_close(stats.population_variance, 8.0 / 3.0);
        assert_eq!(describe(&mut []).mean, None);
        assert_eq!(describe(&mut [42.0]).population_variance, Some(0.0));
        assert_eq!(describe(&mut [0.0, f64::MAX]).population_variance, None);
    }

    #[test]
    fn pearson_handles_negative_and_undefined_correlations() {
        assert_close(pearson(&[(10.0, 60.0), (20.0, 40.0), (30.0, 20.0)]), -1.0);
        assert_eq!(pearson(&[(10.0, 60.0), (10.0, 40.0)]), None);
        assert_eq!(pearson(&[]), None);
    }

    #[test]
    fn diameter_bin_upper_bounds_are_exclusive() {
        let bins = diameter_histogram(&[25.0, 50.0, 100.0, 250.0, 500.0, 1000.0]);
        assert!(bins.iter().all(|bin| bin.count == 1));
        assert_eq!(bins.last().unwrap().max_m_exclusive, None);
    }
}
