pub struct GetPasswordEngineSettingsUseCase<
    PasswordEngineSettingsEntityRepository,
> where
    PasswordEngineSettingsEntityRepository:
        domain::traits::repositories::QueryEntityRepository,
{
    password_engine_settings_entity_repository:
        PasswordEngineSettingsEntityRepository,
}

impl<PasswordEngineSettingsEntityRepository>
    GetPasswordEngineSettingsUseCase<PasswordEngineSettingsEntityRepository>
where
    PasswordEngineSettingsEntityRepository:
        domain::traits::repositories::QueryEntityRepository,
{
    pub fn new(
        password_engine_settings_entity_repository: PasswordEngineSettingsEntityRepository,
    ) -> Self {
        Self {
            password_engine_settings_entity_repository,
        }
    }
}

#[async_trait::async_trait]
impl<
    PasswordEngineSettingsEntityRepository: domain::traits::repositories::QueryEntityRepository <
        Entity = domain::entities::PasswordEngineSettingsEntity,
        EnumStrategy = domain::strategies::QueryPasswordEngineSettingsEntityRepositoryStrategy,
    >
        + Send
        + Sync,
> crate::traits::use_cases::ExecuteGetPasswordEngineSettingsUseCase
    for GetPasswordEngineSettingsUseCase<PasswordEngineSettingsEntityRepository>
{
    type I = crate::dtos::GetPasswordEngineSettingsUseCaseInput;
    type O = crate::dtos::GetPasswordEngineSettingsUseCaseOutput;
    type E = crate::errors::GetPasswordEngineSettingsUseCaseError;

    async fn execute(
        &self,
        _input: crate::dtos::GetPasswordEngineSettingsUseCaseInput,
    ) -> Result<
        crate::dtos::GetPasswordEngineSettingsUseCaseOutput,
        crate::errors::GetPasswordEngineSettingsUseCaseError,
    > {
        let strategy = domain::strategies::QueryPasswordEngineSettingsEntityRepositoryStrategy::One;
        match self.password_engine_settings_entity_repository.query(strategy).await {
            Ok(res) => match res {
                Some(entities) =>{
                let entity = entities[0].clone();
                    return Ok(crate::dtos::GetPasswordEngineSettingsUseCaseOutput {
                        b64_salt_string: entity.b64_salt_string,
                        minimal_length: entity.minimal_length,
                        maximum_length: entity.maximum_length,
                    })
                },
                None => Err(
                    crate::errors::GetPasswordEngineSettingsUseCaseError::CouldNotGetPasswordEngineSettings(
                        "maybe you missed some env var?".to_string(),
                    ),
                )
            },
            Err(e) => Err(
                crate::errors::GetPasswordEngineSettingsUseCaseError::CouldNotGetPasswordEngineSettings(
                    e.to_string(),
                ),
            ),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::traits::use_cases::ExecuteGetPasswordEngineSettingsUseCase;
    use domain::entities::PasswordEngineSettingsEntity;
    use domain::errors::QueryEntityRepositoryError;
    use domain::strategies::QueryPasswordEngineSettingsEntityRepositoryStrategy;

    type QueryResponse =
        Result<Option<Vec<PasswordEngineSettingsEntity>>, QueryEntityRepositoryError>;

    struct StubPasswordEngineSettingsEntityRepository {
        response: fn() -> QueryResponse,
    }

    #[async_trait::async_trait]
    impl domain::traits::repositories::QueryEntityRepository
        for StubPasswordEngineSettingsEntityRepository
    {
        type Entity = PasswordEngineSettingsEntity;
        type EnumStrategy = QueryPasswordEngineSettingsEntityRepositoryStrategy;

        async fn query(&self, strategy: Self::EnumStrategy) -> QueryResponse {
            match strategy {
                QueryPasswordEngineSettingsEntityRepositoryStrategy::One => (self.response)(),
            }
        }
    }

    fn settings() -> PasswordEngineSettingsEntity {
        PasswordEngineSettingsEntity {
            b64_salt_string: "c29tZXNhbHQ".to_string(),
            minimal_length: 16,
            maximum_length: 24,
        }
    }

    async fn execute(
        response: fn() -> QueryResponse,
    ) -> Result<
        crate::dtos::GetPasswordEngineSettingsUseCaseOutput,
        crate::errors::GetPasswordEngineSettingsUseCaseError,
    > {
        GetPasswordEngineSettingsUseCase::new(StubPasswordEngineSettingsEntityRepository {
            response,
        })
        .execute(crate::dtos::GetPasswordEngineSettingsUseCaseInput {})
        .await
    }

    #[tokio::test]
    async fn returns_password_engine_settings() {
        let output = execute(|| Ok(Some(vec![settings()]))).await.unwrap();
        assert_eq!(output.b64_salt_string, "c29tZXNhbHQ");
        assert_eq!(output.minimal_length, 16);
        assert_eq!(output.maximum_length, 24);
    }

    #[tokio::test]
    async fn fails_when_no_settings_are_found() {
        let result = execute(|| Ok(None)).await;
        assert!(matches!(
            result,
            Err(crate::errors::GetPasswordEngineSettingsUseCaseError::CouldNotGetPasswordEngineSettings(_))
        ));
    }

    #[tokio::test]
    async fn fails_when_repository_errors() {
        let result = execute(|| {
            Err(QueryEntityRepositoryError::ConnectionError(
                "db".to_string(),
                "unreachable".to_string(),
            ))
        })
        .await;
        assert!(matches!(
            result,
            Err(crate::errors::GetPasswordEngineSettingsUseCaseError::CouldNotGetPasswordEngineSettings(_))
        ));
    }
}
