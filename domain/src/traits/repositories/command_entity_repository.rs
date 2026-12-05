#[async_trait::async_trait]
pub trait CommandEntityRepository: Send + Sync {
    /// Any entity structure.
    type Entity: Send;
    /// Strategy selector; always an enum (Rust cannot enforce this in the type system).
    type EnumStrategy: Send;
    async fn command(
        &self,
        strategy: Self::EnumStrategy,
    ) -> Result<Self::Entity, crate::errors::CommandEntityRepositoryError>;
}
