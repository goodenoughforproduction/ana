use async_trait::async_trait;

#[async_trait]
pub trait ExecuteCreateNewGroupUseCase {
    async fn execute(&self);
}
