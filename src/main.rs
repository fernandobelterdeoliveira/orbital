mod asteroids;
use orbital::asteroids::domain::entities::asteroid::Asteroid;
fn main() {
    let asteroid = Asteroid::new(
        String::from("001"),
        String::from("Apophis"),
        340.0,
        true
    );

    
}
