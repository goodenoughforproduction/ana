pub struct CreateNewUserUseCase<
    CommandUserEntityRepository,
    QueryUserEntityRepository,
    UserEntityFactory: domain::traits::factories::CreateNewInstanceUserEntityFactory,
> where
    CommandUserEntityRepository:
        domain::traits::repositories::CommandEntityRepository,
    QueryUserEntityRepository:
        domain::traits::repositories::QueryEntityRepository,
{
    command_user_entity_repository: CommandUserEntityRepository,
    query_user_entity_repository: QueryUserEntityRepository,
    user_entity_factory: UserEntityFactory,
}

#[async_trait::async_trait]
impl<
    CommandUserEntityRepository: domain::traits::repositories::CommandEntityRepository<
        Entity = domain::entities::UserEntity,
        EnumStrategy = domain::strategies::CommandUserEntityRepositoryStrategy,
    >,
    QueryUserEntityRepository: domain::traits::repositories::QueryEntityRepository<
        Entity = domain::entities::UserEntity,
        EnumStrategy = domain::strategies::QueryUserEntityRepositoryStrategy,
    >,
    UserEntityFactory: domain::traits::factories::CreateNewInstanceUserEntityFactory + Send + Sync,
> crate::traits::use_cases::ExecuteCreateNewUserUseCase
    for CreateNewUserUseCase<
        CommandUserEntityRepository,
        QueryUserEntityRepository,
        UserEntityFactory,
    >
{
    type I = crate::dtos::CreateNewUserUseCaseInput;
    type O = crate::dtos::CreateNewUserUseCaseOutput;
    type E = crate::errors::CreateNewUserUseCaseError;

    async fn execute(
        &self,
        input: crate::dtos::CreateNewUserUseCaseInput,
    ) -> Result<
        crate::dtos::CreateNewUserUseCaseOutput,
        crate::errors::CreateNewUserUseCaseError,
    > {
        let user_entity = match self.user_entity_factory.create_new_instance(
            input.email,
            input.password,
            input.b64_salt_string,
            input.minimal_length,
            input.maximum_length,
        ) {
            Ok(e) => e,
            Err(e) => {
                return Err(
                    crate::errors::CreateNewUserUseCaseError::InvalidInputsForNewUserEntity(
                        e.to_string(),
                    ),
                );
            }
        };
        let query_strategy = domain::strategies::QueryUserEntityRepositoryStrategy::FilterByUsername(user_entity.username.clone());
        match self
            .query_user_entity_repository
            .query(query_strategy)
            .await
        {
            Ok(o) => {
                match o {
                    None => (),
                    Some(_) => return Err(
                        crate::errors::CreateNewUserUseCaseError::UsernameAlreadyTaken(
                            user_entity.username.value.to_string()
                        ),
                    )
                }
            },
            Err(e) => {
                return Err(
                    crate::errors::CreateNewUserUseCaseError::CouldNotFinishUsernameTakenCheck(
                        e.to_string()
                    ),
                )
            }
        };

        let strategy = domain::strategies::CommandUserEntityRepositoryStrategy::Create(user_entity);
        let _user_entity = match self.command_user_entity_repository.command(strategy).await {
            Ok(u) => u,
            Err(e) => return Err(
                crate::errors::CreateNewUserUseCaseError::CouldNotPersistNewUserEntity(
                    e.to_string()
                ),
            )
        };

        Ok(crate::dtos::CreateNewUserUseCaseOutput {})
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::traits::use_cases::ExecuteCreateNewUserUseCase;
    use domain::entities::UserEntity;
    use domain::errors::{
        CommandEntityRepositoryError, QueryEntityRepositoryError,
        UserEntityFactoryError, UsernameError,
    };
    use domain::strategies::{
        CommandUserEntityRepositoryStrategy, QueryUserEntityRepositoryStrategy,
    };
    use domain::value_objects::{UserPassword, Username};

    type QueryResponse =
        Result<Option<Vec<UserEntity>>, QueryEntityRepositoryError>;

    fn user_entity() -> UserEntity {
        UserEntity::new(
            Username::new("john@example.com".to_string()).unwrap(),
            UserPassword::new("secret-password".to_string(), None, None, None)
                .unwrap(),
            vec![],
        )
        .unwrap()
    }

    fn input() -> crate::dtos::CreateNewUserUseCaseInput {
        crate::dtos::CreateNewUserUseCaseInput {
            email: "john@example.com".to_string(),
            password: "secret-password".to_string(),
            b64_salt_string: "c29tZXNhbHQ".to_string(),
            minimal_length: 8,
            maximum_length: 24,
        }
    }

    struct StubCommandUserEntityRepository {
        fail: bool,
    }

    #[async_trait::async_trait]
    impl domain::traits::repositories::CommandEntityRepository
        for StubCommandUserEntityRepository
    {
        type Entity = UserEntity;
        type EnumStrategy = CommandUserEntityRepositoryStrategy;

        async fn command(
            &self,
            strategy: Self::EnumStrategy,
        ) -> Result<Self::Entity, CommandEntityRepositoryError> {
            let entity = match strategy {
                CommandUserEntityRepositoryStrategy::Create(e) => e,
                CommandUserEntityRepositoryStrategy::Update(_) => {
                    panic!("use case must use the Create strategy")
                }
            };
            if self.fail {
                Err(CommandEntityRepositoryError::EntityAlreadyExists(
                    entity.username.value,
                ))
            } else {
                Ok(entity)
            }
        }
    }

    struct StubQueryUserEntityRepository {
        response: fn() -> QueryResponse,
    }

    #[async_trait::async_trait]
    impl domain::traits::repositories::QueryEntityRepository
        for StubQueryUserEntityRepository
    {
        type Entity = UserEntity;
        type EnumStrategy = QueryUserEntityRepositoryStrategy;

        async fn query(&self, _strategy: Self::EnumStrategy) -> QueryResponse {
            (self.response)()
        }
    }

    struct StubUserEntityFactory {
        fail: bool,
    }

    impl domain::traits::factories::CreateNewInstanceUserEntityFactory
        for StubUserEntityFactory
    {
        fn create_new_instance(
            &self,
            _username: String,
            _password: String,
            _b64_salt_string: String,
            _minimal_length: usize,
            _maximum_length: usize,
        ) -> Result<UserEntity, UserEntityFactoryError> {
            if self.fail {
                Err(UserEntityFactoryError::InvalidUsername(
                    UsernameError::InvalidValue("bad username".to_string()),
                ))
            } else {
                Ok(user_entity())
            }
        }
    }

    fn use_case(
        factory_fails: bool,
        query_response: fn() -> QueryResponse,
        command_fails: bool,
    ) -> CreateNewUserUseCase<
        StubCommandUserEntityRepository,
        StubQueryUserEntityRepository,
        StubUserEntityFactory,
    > {
        CreateNewUserUseCase {
            command_user_entity_repository: StubCommandUserEntityRepository {
                fail: command_fails,
            },
            query_user_entity_repository: StubQueryUserEntityRepository {
                response: query_response,
            },
            user_entity_factory: StubUserEntityFactory {
                fail: factory_fails,
            },
        }
    }

    #[tokio::test]
    async fn creates_user_when_username_is_free() {
        let result = use_case(false, || Ok(None), false).execute(input()).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn fails_when_factory_rejects_inputs() {
        let result = use_case(true, || Ok(None), false).execute(input()).await;
        assert!(matches!(
            result,
            Err(crate::errors::CreateNewUserUseCaseError::InvalidInputsForNewUserEntity(_))
        ));
    }

    #[tokio::test]
    async fn fails_when_username_is_already_taken() {
        let result = use_case(false, || Ok(Some(vec![user_entity()])), false)
            .execute(input())
            .await;
        match result {
            Err(
                crate::errors::CreateNewUserUseCaseError::UsernameAlreadyTaken(
                    username,
                ),
            ) => {
                assert_eq!(username, "john@example.com")
            }
            _ => panic!("expected UsernameAlreadyTaken"),
        }
    }

    #[tokio::test]
    async fn fails_when_username_check_errors() {
        let result = use_case(
            false,
            || {
                Err(QueryEntityRepositoryError::ConnectionError(
                    "db".to_string(),
                    "unreachable".to_string(),
                ))
            },
            false,
        )
        .execute(input())
        .await;
        assert!(matches!(
            result,
            Err(crate::errors::CreateNewUserUseCaseError::CouldNotFinishUsernameTakenCheck(_))
        ));
    }

    #[tokio::test]
    async fn fails_when_new_user_cannot_be_persisted() {
        let result = use_case(false, || Ok(None), true).execute(input()).await;
        assert!(matches!(
            result,
            Err(crate::errors::CreateNewUserUseCaseError::CouldNotPersistNewUserEntity(_))
        ));
    }
}
