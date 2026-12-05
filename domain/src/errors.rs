use thiserror;

#[derive(thiserror::Error, Debug)]
pub enum UserEntityError {
    #[error("user has no group associated")]
    UserHasNoGroups,
    #[error("new password is identical to the current one")]
    IdenticalNewPassword,
}

#[derive(thiserror::Error, Debug)]
pub enum UsernameError {
    #[error("invalid username string: {0}")]
    InvalidValue(String),
}

#[derive(thiserror::Error, Debug)]
pub enum UserPasswordError {
    #[error("unable to hash password")]
    NotAbleToHash,
    #[error("invalid base-64 string to be use in the salt: {0}")]
    InvalidBase64(String),
    #[error("invalid password string: {0}")]
    InvalidValue(String),
}

#[derive(thiserror::Error, Debug)]
pub enum QueryEntityRepositoryError {
    #[error("could find entities matching the strategy: {0} {0}")]
    CouldNotFindAMatch(String, String),
    #[error("connection error: {0}")]
    ConnectionError(String, String),
}

#[derive(thiserror::Error, Debug)]
pub enum CommandEntityRepositoryError {
    #[error("could not create new entity because it already exists: {0}")]
    EntityAlreadyExists(String),
    #[error("could not perform an update for entity: {0}")]
    CouldNotUpdateEntity(String),
}

#[derive(thiserror::Error, Debug)]
pub enum PasswordEngineSettingsEntityRepositoryError {
    #[error("could not get a password settings entity: {0}")]
    CouldNotGetOne(String),
}

#[derive(thiserror::Error, Debug)]
pub enum UserEntityFactoryError {
    #[error("invalid username")]
    InvalidUsername(#[from] crate::errors::UsernameError),
    #[error("invalid password")]
    InvalidUserPassword(#[from] crate::errors::UserPasswordError),
}