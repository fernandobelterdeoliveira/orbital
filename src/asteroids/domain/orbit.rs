use std::f64::consts::{PI, TAU};

use serde::Serialize;

pub const AU_KM: f64 = 149_597_870.7;
pub const SUN_MU_KM3_S2: f64 = 132_712_440_041.279_42;
pub const J2000_JD_TDB: f64 = 2_451_545.0;

/// Approximate Earth–Moon barycenter in heliocentric ecliptic J2000 coordinates.
pub fn earth_moon_barycenter_au(jd_tdb: f64) -> Option<[f64; 3]> {
    // JPL "Approximate Positions of the Planets", Table 1, EM Bary row.
    let t = (jd_tdb - J2000_JD_TDB) / 36_525.0;
    if !(-2.0..=0.5).contains(&t) {
        return None;
    }
    let inclination = (-0.012_946_68_f64).mul_add(t, -0.000_015_31);
    let mean_longitude = 35_999.372_449_81_f64.mul_add(t, 100.464_571_66);
    let perihelion_longitude = 0.323_273_64_f64.mul_add(t, 102.937_681_93);
    // The fitted inclination is signed. Switching the node by 180° preserves
    // the orbital plane when converting it to the nonnegative convention.
    let node: f64 = if inclination < 0.0 { 180.0 } else { 0.0 };
    let elements = KeplerElements {
        semimajor_axis_km: 0.000_005_62_f64.mul_add(t, 1.000_002_61) * AU_KM,
        eccentricity: (-0.000_043_92_f64).mul_add(t, 0.016_711_23),
        inclination_rad: inclination.abs().to_radians(),
        ascending_node_rad: node.to_radians(),
        periapsis_argument_rad: (perihelion_longitude - node).to_radians(),
        mean_anomaly_at_epoch_rad: (mean_longitude - perihelion_longitude).to_radians(),
    };
    elements
        .state_after(0.0, SUN_MU_KM3_S2)
        .map(|state| state.position_km.map(|km| km / AU_KM))
}

/// Osculating elements of an elliptic orbit in a fixed inertial reference frame.
#[derive(Debug, Clone, Copy)]
pub struct KeplerElements {
    pub semimajor_axis_km: f64,
    pub eccentricity: f64,
    pub inclination_rad: f64,
    pub ascending_node_rad: f64,
    pub periapsis_argument_rad: f64,
    pub mean_anomaly_at_epoch_rad: f64,
}

#[derive(Debug, Serialize)]
pub struct OrbitalState {
    pub position_km: [f64; 3],
    pub velocity_km_s: [f64; 3],
}

impl KeplerElements {
    pub fn state_after(&self, elapsed_seconds: f64, mu_km3_s2: f64) -> Option<OrbitalState> {
        let a = self.semimajor_axis_km;
        let e = self.eccentricity;
        if ![
            a,
            mu_km3_s2,
            elapsed_seconds,
            self.inclination_rad,
            self.ascending_node_rad,
            self.periapsis_argument_rad,
            self.mean_anomaly_at_epoch_rad,
        ]
        .into_iter()
        .all(f64::is_finite)
            || a <= 0.0
            || mu_km3_s2 <= 0.0
            || !(0.0..1.0).contains(&e)
            || !(0.0..=PI).contains(&self.inclination_rad)
        {
            return None;
        }

        let circular_speed = (mu_km3_s2 / a).sqrt();
        let anomaly = (circular_speed / a).mul_add(elapsed_seconds, self.mean_anomaly_at_epoch_rad);
        if !anomaly.is_finite() {
            return None;
        }
        let anomaly = anomaly % TAU;
        let anomaly = if anomaly.abs() > PI {
            anomaly - TAU.copysign(anomaly)
        } else {
            anomaly
        };
        let eccentric_anomaly = solve_kepler(anomaly, e);
        let (sin_e, cos_e) = eccentric_anomaly.sin_cos();
        let one_minus_cos = 2.0 * (eccentric_anomaly * 0.5).sin().powi(2);
        let axis_ratio = ((1.0 - e) * (1.0 + e)).sqrt();
        let speed_scale = circular_speed / ((1.0 - e) + e * one_minus_cos);
        let position_km = self.rotate(a * ((1.0 - e) - one_minus_cos), a * axis_ratio * sin_e);
        let velocity_km_s = self.rotate(-speed_scale * sin_e, (speed_scale * cos_e) * axis_ratio);

        position_km
            .iter()
            .chain(&velocity_km_s)
            .all(|value| value.is_finite())
            .then_some(OrbitalState {
                position_km,
                velocity_km_s,
            })
    }

    fn rotate(&self, x: f64, y: f64) -> [f64; 3] {
        let (sin_w, cos_w) = self.periapsis_argument_rad.sin_cos();
        let (sin_i, cos_i) = self.inclination_rad.sin_cos();
        let (sin_n, cos_n) = self.ascending_node_rad.sin_cos();
        let x_arg = cos_w * x - sin_w * y;
        let y_arg = sin_w * x + cos_w * y;
        [
            cos_n * x_arg - sin_n * cos_i * y_arg,
            sin_n * x_arg + cos_n * cos_i * y_arg,
            sin_i * y_arg,
        ]
    }
}

fn solve_kepler(mean_anomaly: f64, eccentricity: f64) -> f64 {
    if eccentricity == 0.0 || mean_anomaly == 0.0 {
        return mean_anomaly;
    }

    let target = mean_anomaly.abs();
    let mut lower = target;
    let mut upper = (target + eccentricity).min(PI);
    loop {
        let mid = lower.midpoint(upper);
        if mid == lower || mid == upper {
            return mid.copysign(mean_anomaly);
        }
        let residual = kepler_mean_anomaly(mid, eccentricity) - target;
        if residual == 0.0 {
            return mid.copysign(mean_anomaly);
        }
        if residual < 0.0 {
            lower = mid;
        } else {
            upper = mid;
        }
    }
}

fn kepler_mean_anomaly(eccentric_anomaly: f64, eccentricity: f64) -> f64 {
    // E - sin(E) loses significant digits near periapsis for e close to 1.
    let angle = eccentric_anomaly;
    let difference = if angle < 0.1 {
        let x2 = angle * angle;
        angle * x2 * (1.0 / 6.0 - x2 * (1.0 / 120.0 - x2 * (1.0 / 5_040.0 - x2 / 362_880.0)))
    } else {
        angle - angle.sin()
    };
    (1.0 - eccentricity).mul_add(angle, eccentricity * difference)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-12, "{actual} vs {expected}");
    }

    fn elements(eccentricity: f64) -> KeplerElements {
        KeplerElements {
            semimajor_axis_km: 4.0,
            eccentricity,
            inclination_rad: 0.0,
            ascending_node_rad: 0.0,
            periapsis_argument_rad: 0.0,
            mean_anomaly_at_epoch_rad: 0.0,
        }
    }

    #[test]
    fn propagates_circular_orbits_in_three_dimensions() {
        let orbit = KeplerElements {
            inclination_rad: PI / 2.0,
            ..elements(0.0)
        };
        let state = orbit.state_after(PI, 16.0).unwrap();
        for (value, expected) in state.position_km.into_iter().zip([0.0, 0.0, 4.0]) {
            assert_close(value, expected);
        }
        for (value, expected) in state.velocity_km_s.into_iter().zip([-2.0, 0.0, 0.0]) {
            assert_close(value, expected);
        }
    }

    #[test]
    fn matches_periapsis_apoapsis_and_vis_viva() {
        let orbit = elements(0.5);
        let periapsis = orbit.state_after(0.0, 16.0).unwrap();
        let apoapsis = orbit.state_after(TAU, 16.0).unwrap();
        assert_close(periapsis.position_km[0], 2.0);
        assert_close(apoapsis.position_km[0], -6.0);
        assert_close(periapsis.velocity_km_s[1], 12.0_f64.sqrt());
        assert_close(apoapsis.velocity_km_s[1], -(4.0_f64 / 3.0).sqrt());
    }

    #[test]
    fn resolves_small_mean_anomalies_near_the_parabolic_limit() {
        let e = 0.999_999_999;
        let m = 1e-15;
        assert!((kepler_mean_anomaly(solve_kepler(m, e), e) / m - 1.0).abs() < 1e-12);
        assert!(elements(1.0).state_after(0.0, 16.0).is_none());
    }

    #[test]
    fn matches_jpl_table_one_geometry_at_j2000() {
        let position = earth_moon_barycenter_au(J2000_JD_TDB).unwrap();
        for (actual, expected) in position.into_iter().zip([
            -0.177_171_249_104_625,
            0.967_214_484_966_947_5,
            -2.584_492_940_089e-7,
        ]) {
            assert_close(actual, expected);
        }
        assert!(earth_moon_barycenter_au(J2000_JD_TDB + 36_525.0).is_none());
    }
}
