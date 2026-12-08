#[derive(Debug, PartialEq)]
pub enum AsteroidError {
    EmptyId,
    EmptyName,
    InvalidDiameter,
}