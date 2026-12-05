use thiserror;

#[derive(thiserror::Error, Debug)]
pub enum CreateNewUserUseCaseError {
    #[error("username already taken: {0}")]
    UsernameAlreadyTaken(String),
    #[error("not all usecase inputs were valid to create a new user entity instance: {0}")]
    InvalidInputsForNewUserEntity(String),
    #[error("error while we tried to check if username was already taken: {0}")]
    CouldNotFinishUsernameTakenCheck(String),
    #[error("error while we tried to persist the new user entity: {0}")]
    CouldNotPersistNewUserEntity(String),
}

#[derive(thiserror::Error, Debug)]
pub enum GetPasswordEngineSettingsUseCaseError {
    #[error("could not get the password engine settings: {0}")]
    CouldNotGetPasswordEngineSettings(String),
}
