pub struct CreateNewUserUseCaseInput {
    pub email: String,
    pub password: String,
    pub b64_salt_string: String,
    pub minimal_length: usize,
    pub maximum_length: usize,
}

pub struct CreateNewUserUseCaseOutput {}

pub struct GetPasswordEngineSettingsUseCaseInput {}

#[derive(Debug, Clone)]
pub struct GetPasswordEngineSettingsUseCaseOutput {
    pub b64_salt_string: String,
    pub minimal_length: usize,
    pub maximum_length: usize,
}
