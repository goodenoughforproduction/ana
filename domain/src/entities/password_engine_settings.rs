#[derive(Clone, Debug)]
pub struct PasswordEngineSettingsEntity {
    pub b64_salt_string: String,
    pub minimal_length: usize,
    pub maximum_length: usize,
}
