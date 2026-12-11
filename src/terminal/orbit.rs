use std::f64::consts::TAU;
use std::time::Duration;

use crate::asteroids::domain::orbit::{
    AU_KM, J2000_JD_TDB, KeplerElements, SUN_MU_KM3_S2, earth_moon_barycenter_au,
};

pub struct OrbitTrack {
    elements: KeplerElements,
    pub label: String,
    pub source: String,
    pub epoch_jd_tdb: f64,
    pub period_seconds: f64,
    pub points: Vec<[f64; 3]>,
    pub earth_points: Vec<[f64; 3]>,
}

impl OrbitTrack {
    pub fn new(
        elements: KeplerElements,
        label: String,
        source: String,
        epoch_jd_tdb: f64,
    ) -> Option<Self> {
        let axis = elements.semimajor_axis_km;
        let period_seconds = TAU * axis / (SUN_MU_KM3_S2 / axis).sqrt();
        if !period_seconds.is_finite() || period_seconds <= 0.0 || !epoch_jd_tdb.is_finite() {
            return None;
        }
        let points = (0..=180)
            .map(|sample| {
                let seconds = period_seconds * (f64::from(sample) / 180.0);
                elements
                    .state_after(seconds, SUN_MU_KM3_S2)
                    .map(|state| state.position_km.map(|value| value / AU_KM))
            })
            .collect::<Option<Vec<_>>>()?;
        let earth_points = if earth_moon_barycenter_au(epoch_jd_tdb).is_some() {
            let start =
                epoch_jd_tdb.clamp(J2000_JD_TDB - 73_050.0, J2000_JD_TDB + 18_262.5 - 365.25);
            (0..=180)
                .filter_map(|sample| {
                    earth_moon_barycenter_au(start + 365.25 * f64::from(sample) / 180.0)
                })
                .collect()
        } else {
            Vec::new()
        };
        Some(Self {
            elements,
            label,
            source,
            epoch_jd_tdb,
            period_seconds,
            points,
            earth_points,
        })
    }

    pub fn demo() -> Self {
        Self::new(
            KeplerElements {
                semimajor_axis_km: 1.3 * AU_KM,
                eccentricity: 0.38,
                inclination_rad: 0.34,
                ascending_node_rad: 0.66,
                periapsis_argument_rad: 0.31,
                mean_anomaly_at_epoch_rad: 0.0,
            },
            "Órbita de demonstração".to_owned(),
            "Elementos sintéticos · época J2000".to_owned(),
            J2000_JD_TDB,
        )
        .expect("the built-in demonstration is a valid elliptic orbit")
    }

    pub fn position(&self, seconds: f64) -> Option<[f64; 3]> {
        self.elements
            .state_after(seconds.rem_euclid(self.period_seconds), SUN_MU_KM3_S2)
            .map(|state| state.position_km.map(|value| value / AU_KM))
    }

    pub fn julian_date(&self, seconds: f64) -> f64 {
        self.epoch_jd_tdb + seconds / 86_400.0
    }
}

#[derive(Default)]
pub enum Projection {
    #[default]
    Ecliptic,
    Side,
    Oblique,
}

impl Projection {
    pub fn next(&self) -> Self {
        match self {
            Self::Ecliptic => Self::Side,
            Self::Side => Self::Oblique,
            Self::Oblique => Self::Ecliptic,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Ecliptic => "XY · eclíptica",
            Self::Side => "XZ · lateral",
            Self::Oblique => "oblíqua",
        }
    }

    pub fn project(&self, [x, y, z]: [f64; 3]) -> (f64, f64) {
        match self {
            Self::Ecliptic => (x, y),
            Self::Side => (x, z),
            Self::Oblique => {
                let (sin_yaw, cos_yaw) = 22.0_f64.to_radians().sin_cos();
                let (sin_pitch, cos_pitch) = 42.0_f64.to_radians().sin_cos();
                (
                    cos_yaw * x - sin_yaw * y,
                    cos_pitch * (sin_yaw * x + cos_yaw * y) + sin_pitch * z,
                )
            }
        }
    }
}

pub struct Animation {
    pub playing: bool,
    pub seconds: f64,
    pub speed: f64,
}

impl Default for Animation {
    fn default() -> Self {
        Self {
            playing: true,
            seconds: 0.0,
            speed: 1.0,
        }
    }
}

impl Animation {
    pub fn advance(&mut self, elapsed: Duration, period_seconds: f64) -> bool {
        if !self.playing || elapsed.is_zero() {
            return false;
        }
        // One target revolution every 25 real seconds at 1×. Keep the shared
        // clock moving so Earth does not jump when the target completes a lap.
        self.seconds += (elapsed.as_secs_f64() / 25.0) * period_seconds * self.speed;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_remains_continuous_across_target_revolutions_and_pauses() {
        let mut clock = Animation {
            speed: 2.0,
            ..Animation::default()
        };
        assert!(clock.advance(Duration::from_secs(15), 100.0));
        assert!((clock.seconds - 120.0).abs() < 1e-12);
        clock.playing = false;
        assert!(!clock.advance(Duration::from_secs(15), 100.0));
        assert!((clock.seconds - 120.0).abs() < 1e-12);
    }
}
