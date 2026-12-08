use crate::asteroids::domain::entities::asteroid::Asteroid;
use crate::asteroids::application::errors::ApplicationError;


pub trait AsteroidProvider{
    fn fetch_all(&self)-> Result<Vec<Asteroid>, ApplicationError>;
}