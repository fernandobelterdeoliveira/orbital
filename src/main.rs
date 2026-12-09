use std::env;

use orbital::asteroids::application::use_cases::list_hazardous_asteroids::ListHazardousAsteroids;
use orbital::asteroids::infrastructure::providers::nasa_asteroid_provider::NasaAsteroidProvider;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let api_key = env::var("NASA_API_KEY").expect("NASA_API_KEY is required");
    let start_date = env::var("NASA_START_DATE").expect("NASA_START_DATE is required");
    let end_date = env::var("NASA_END_DATE").expect("NASA_END_DATE is required");

    let provider = NasaAsteroidProvider::new(api_key, start_date, end_date)
        .expect("Failed to initialize NASA provider");
    let use_case = ListHazardousAsteroids::new(provider);

    match use_case.execute().await {
        Ok(asteroids) => {
            println!("Potentially hazardous asteroids found: {}", asteroids.len());

            for asteroid in asteroids {
                println!("-------------------------");
                println!("Name: {}", asteroid.name());
                println!("Diameter: {:.2} m", asteroid.diameter_m());
                println!("Hazardous: {}", asteroid.potentially_hazardous());

                if let Some(approach) = asteroid.closest_approach() {
                    println!("Closest distance: {:.2} km", approach.miss_distance_km());
                }
            }
        }
        Err(error) => {
            eprintln!("Application error: {:?}", error);
        }
    }
}
