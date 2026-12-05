#[async_trait::async_trait]
pub trait QueryEntityRepository: Send + Sync {
    /// Any entity structure.
    type Entity: Send;
    /// Strategy selector; always an enum (Rust cannot enforce this in the type system).
    type EnumStrategy: Send;
    async fn query(
        &self,
        strategy: Self::EnumStrategy,
    ) -> Result<Option<Vec<Self::Entity>>, crate::errors::QueryEntityRepositoryError>;
}
