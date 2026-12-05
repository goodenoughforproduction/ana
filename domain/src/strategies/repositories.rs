pub enum CommandUserEntityRepositoryStrategy {
    Create(crate::entities::UserEntity),
    Update(crate::entities::UserEntity),
}

pub enum QueryUserEntityRepositoryStrategy {
    All,
    FilterByUsername(crate::value_objects::Username),
}

pub enum QueryPasswordEngineSettingsEntityRepositoryStrategy {
    One,
}