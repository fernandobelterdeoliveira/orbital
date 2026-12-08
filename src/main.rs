mod asteroids;
use orbital::asteroids::domain::entities::asteroid::Asteroid;
fn main() {
    let result = Asteroid::new(
        String::from("001"),
        String::from("Apophis"),
        340.0,
        true
    );
    
    match result{
        Ok(asteroid) => {
            println!("ID: {}", asteroid.id());
            println!("Name: {}", asteroid.name());
            println!("Diameter:{} m", asteroid.diameter_m());
            println!("Diameter: {} km", asteroid.diameter_km());
            
            println!("Potentially hazardous: {}", asteroid.potentially_hazardous());
            
        }
        
        Err(error) => {
            eprintln!("Error: {:?}", error);
        }
    }
}
