use crate::asteroids::domain::entities::asteroid::Asteroid;
use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;


pub struct ListAsteroids<P: AsteroidProvider> {
    provider: P,

}

impl<P: AsteroidProvider> ListAsteroids<P>{
    pub fn new(provider: P) -> Self{
        Self{provider}
    }

    pub fn execute(&self) -> Result<Vec<Asteroid>, ApplicationError>{
        self.provider.fetch_all()
    }

}

#[cfg(test)]
mod tests{
    use super::*;

    struct EmptyProvider;

    impl AsteroidProvider for EmptyProvider{
        fn fetch_all(&self) -> Result<Vec<Asteroid>, ApplicationError>{
            Ok(Vec::new())
        }
    }

    #[test]
    fn should_return_empty_list(){
        let provider = EmptyProvider;

        let use_case = ListAsteroids::new(provider);

        let result = use_case.execute()
            .expect("Expected successful operation");

        assert!(result.is_empty());

    }
}

