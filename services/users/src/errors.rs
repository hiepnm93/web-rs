use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("User not found")]
    UserNotFound,

    #[error("Email already in use")]
    EmailAlreadyInUse,

    #[error("Username already in use")]
    UsernameAlreadyInUse,

    #[error("Invalid credentials")]
    InvalidCredentials,

    #[error("Unauthorized")]
    Unauthorized,

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Token error: {0}")]
    TokenError(String),

    #[error("{0}")]
    Unspecified(String),
}

impl From<sqlx::Error> for Error {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => Error::UserNotFound,
            sqlx::Error::Database(db_err) if db_err.constraint().is_some() => {
                let constraint = db_err.constraint().unwrap();
                if constraint.contains("email") {
                    Error::EmailAlreadyInUse
                } else if constraint.contains("username") {
                    Error::UsernameAlreadyInUse
                } else {
                    Error::DatabaseError(db_err.to_string())
                }
            }
            _ => Error::DatabaseError(err.to_string()),
        }
    }
}

impl From<validator::ValidationErrors> for Error {
    fn from(err: validator::ValidationErrors) -> Self {
        Error::ValidationError(err.to_string())
    }
}