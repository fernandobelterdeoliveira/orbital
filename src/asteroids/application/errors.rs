#[derive(Debug, PartialEq)]
pub enum ApplicationError {
    ProviderUnavailable,
    InvalidData,
    InvalidFilter,
    InvalidPagination,
    PersistenceError,
}
