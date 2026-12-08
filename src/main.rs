use orbital::asteroids::application::use_cases::list_asteroids::ListAsteroids;
use orbital::asteroids::domain::entities::asteroid::Asteroid;
use orbital::asteroids::domain::value_objects::close_approach::CloseApproach;
use orbital::asteroids::infrastructure::providers::in_memory_asteroid_provider::InMemoryAsteroidProvider;

fn main() {
   let provider = InMemoryAsteroidProvider;

    let use_case = ListAsteroids::new(provider);

    match use_case.execute(){
        Ok(asteroid)=> {
            for asteroid in asteroid {
                println!("Name: {}", asteroid.name());
                println!("Diameter: {} m", asteroid.diameter_m());
                println!(
                    "Hazardous: {}",
                    asteroid.potentially_hazardous()
                );
            }
        }

        Err(error)=>{
            eprintln!("Application error: {:?}", error);
        }
    }

}
