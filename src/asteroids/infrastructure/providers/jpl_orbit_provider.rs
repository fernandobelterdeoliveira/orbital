use std::time::Duration;

use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::Deserialize;

use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::domain::orbit::{AU_KM, KeplerElements};

pub struct JplOrbitProvider {
    client: Client,
}

#[derive(Debug, Clone)]
pub struct JplOrbit {
    pub name: String,
    pub solution_id: String,
    pub epoch_jd_tdb: f64,
    pub fetched_at: DateTime<Utc>,
    pub elements: KeplerElements,
    pub source_elements: Vec<JplElement>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JplElement {
    pub name: String,
    pub value: String,
    pub sigma: Option<String>,
    pub units: Option<String>,
}

#[derive(Deserialize)]
struct Response {
    object: Object,
    orbit: Orbit,
}

#[derive(Deserialize)]
struct Object {
    fullname: String,
}

#[derive(Deserialize)]
struct Orbit {
    orbit_id: String,
    epoch: String,
    equinox: String,
    elements: Vec<JplElement>,
}

impl JplOrbitProvider {
    pub fn new(contact: &str) -> Result<Self, ApplicationError> {
        let contact = contact.trim();
        if contact.is_empty() {
            return Err(ApplicationError::InvalidFilter);
        }
        let client = Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent(format!("Orbital/{} ({contact})", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| ApplicationError::ProviderUnavailable)?;
        Ok(Self { client })
    }

    pub async fn by_spk(&self, spk: &str) -> Result<JplOrbit, ApplicationError> {
        if spk.is_empty() || !spk.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(ApplicationError::InvalidFilter);
        }
        self.fetch("spk", spk).await
    }

    pub async fn by_designation(&self, designation: &str) -> Result<JplOrbit, ApplicationError> {
        self.fetch("des", designation).await
    }

    async fn fetch(&self, key: &str, identifier: &str) -> Result<JplOrbit, ApplicationError> {
        let response = self
            .client
            .get("https://ssd-api.jpl.nasa.gov/sbdb.api")
            .query(&[(key, identifier), ("full-prec", "true")])
            .send()
            .await
            .map_err(|_| ApplicationError::ProviderUnavailable)?
            .error_for_status()
            .map_err(|_| ApplicationError::ProviderUnavailable)?
            .json::<Response>()
            .await
            .map_err(|_| ApplicationError::InvalidData)?;
        response.into_orbit(Utc::now())
    }
}

impl Response {
    fn into_orbit(self, fetched_at: DateTime<Utc>) -> Result<JplOrbit, ApplicationError> {
        let orbit = self.orbit;
        if orbit.equinox != "J2000" {
            return Err(ApplicationError::InvalidData);
        }
        let element = |name: &str, units: Option<&str>| {
            orbit
                .elements
                .iter()
                .find(|element| element.name == name && element.units.as_deref() == units)
                .ok_or(ApplicationError::InvalidData)
                .and_then(|element| finite_number(&element.value))
        };
        let elements = KeplerElements {
            semimajor_axis_km: element("a", Some("au"))? * AU_KM,
            eccentricity: element("e", None)?,
            inclination_rad: element("i", Some("deg"))?.to_radians(),
            ascending_node_rad: element("om", Some("deg"))?.to_radians(),
            periapsis_argument_rad: element("w", Some("deg"))?.to_radians(),
            mean_anomaly_at_epoch_rad: element("ma", Some("deg"))?.to_radians(),
        };
        Ok(JplOrbit {
            name: self.object.fullname,
            solution_id: orbit.orbit_id,
            epoch_jd_tdb: finite_number(&orbit.epoch)?,
            fetched_at,
            elements,
            source_elements: orbit.elements,
        })
    }
}

fn finite_number(text: &str) -> Result<f64, ApplicationError> {
    let number = text
        .parse::<f64>()
        .map_err(|_| ApplicationError::InvalidData)?;
    number
        .is_finite()
        .then_some(number)
        .ok_or(ApplicationError::InvalidData)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_the_original_precision_and_uncertainty() {
        let document = r#"{
            "object": {"fullname":"Example"},
            "orbit": {"orbit_id":"42","epoch":"2461200.5","equinox":"J2000","elements":[
                {"name":"a","value":"1.23456789012345","sigma":"1e-10","units":"au"},
                {"name":"e","value":"0.5","units":null},
                {"name":"i","value":"60","units":"deg"},
                {"name":"om","value":"0","units":"deg"},
                {"name":"w","value":"15","units":"deg"},
                {"name":"ma","value":"20","units":"deg"}
            ]}
        }"#;
        let fetched_at = Utc::now();
        let orbit = serde_json::from_str::<Response>(document)
            .unwrap()
            .into_orbit(fetched_at)
            .unwrap();
        assert_eq!(orbit.fetched_at, fetched_at);
        assert_eq!(orbit.epoch_jd_tdb, 2_461_200.5);
        assert_eq!(orbit.source_elements[0].value, "1.23456789012345");
        assert_eq!(orbit.source_elements[0].sigma.as_deref(), Some("1e-10"));
        assert!((orbit.elements.inclination_rad - std::f64::consts::PI / 3.0).abs() < 1e-12);
        let wrong_units = document.replace("\"au\"", "\"km\"");
        assert!(
            serde_json::from_str::<Response>(&wrong_units)
                .unwrap()
                .into_orbit(fetched_at)
                .is_err()
        );
    }
}
