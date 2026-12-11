#[derive(Debug, PartialEq)]
pub enum AsteroidError {
    EmptyId,
    EmptyName,
    InvalidDiameter,
    InvalidVelocity,
    InvalidDistance,
    InvalidDate,
    InvalidDateRange,
    EmptyOrbitingBody,
}
