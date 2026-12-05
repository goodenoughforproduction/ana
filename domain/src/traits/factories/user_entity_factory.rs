pub trait CreateNewInstanceUserEntityFactory {
    fn create_new_instance(
        &self,
        username: String,
        password: String,
        b64_salt_string: String,
        minimal_length: usize,
        maximum_length: usize,
    ) -> Result<crate::entities::UserEntity, crate::errors::UserEntityFactoryError>;
}
