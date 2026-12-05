pub trait PasswordEngineSettingsEntityRepository {
    fn get(
        &self,
    ) -> Result<crate::entities::PasswordEngineSettingsEntity, crate::errors::PasswordEngineSettingsEntityRepositoryError>;
}