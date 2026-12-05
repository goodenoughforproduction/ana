pub struct UserEntityFactory;

impl crate::traits::factories::CreateNewInstanceUserEntityFactory
    for UserEntityFactory
{
    fn create_new_instance(
        &self,
        username: String,
        password: String,
        b64_salt_string: String,
        minimal_length: usize,
        maximum_length: usize,
        
    ) -> Result<
        crate::entities::UserEntity,
        crate::errors::UserEntityFactoryError,
    > {
        Ok(crate::entities::UserEntity {
            id: crate::value_objects::UserID::default(),
            username: crate::value_objects::Username::new(username)?,
            password: crate::value_objects::UserPassword::new(
                password,
                Some(&b64_salt_string),
                Some(minimal_length),
                Some(maximum_length),
            )?,
            groups: vec![],
        })
    }
}
