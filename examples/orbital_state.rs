use std::{env, error::Error};

use orbital::asteroids::domain::orbit::SUN_MU_KM3_S2;
use orbital::asteroids::infrastructure::providers::jpl_orbit_provider::JplOrbitProvider;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv().ok();
    let args: Vec<_> = env::args().collect();
    let [_, designation, days_after_epoch] = args.as_slice() else {
        return Err(
            "Usage: cargo run --example orbital_state -- <designation> <days_after_epoch>".into(),
        );
    };
    let days_after_epoch: f64 = days_after_epoch.parse()?;
    if !days_after_epoch.is_finite() {
        return Err("Days after epoch must be finite".into());
    }

    let contact = env::var("ORBITAL_JPL_CONTACT")
        .map_err(|_| "Configure ORBITAL_JPL_CONTACT before querying the JPL.")?;
    let orbit = JplOrbitProvider::new(&contact)
        .map_err(|error| format!("Invalid JPL client configuration: {error:?}"))?
        .by_designation(designation)
        .await
        .map_err(|error| format!("JPL query failed: {error:?}"))?;
    let epoch_jd_tdb = orbit.epoch_jd_tdb;
    if !(epoch_jd_tdb + days_after_epoch).is_finite() {
        return Err("Invalid Julian date".into());
    }
    let state = orbit
        .elements
        .state_after(days_after_epoch * 86_400.0, SUN_MU_KM3_S2)
        .ok_or("Could not propagate the elliptic orbit")?;

    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "object": orbit.name,
            "orbit_id": orbit.solution_id,
            "fetched_at_utc": orbit.fetched_at,
            "source": "NASA/JPL SBDB",
            "reference_frame": "heliocentric ecliptic J2000",
            "model": "elliptic two-body",
            "epoch_jd_tdb": epoch_jd_tdb,
            "target_jd_tdb": epoch_jd_tdb + days_after_epoch,
            "state": state,
        }))?
    );
    Ok(())
}
