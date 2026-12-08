use crate::asteroids::domain::errors::AsteroidError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AsteroidId(String);

impl AsteroidId {
    pub fn new(id: String) -> Result<Self, AsteroidError> {
        if id.trim().is_empty() {
            return Err(AsteroidError::EmptyId);
        }

        Ok(Self(id))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
