#[async_trait::async_trait]
pub trait ExecuteGetPasswordEngineSettingsUseCase {
    type I;
    type O;
    type E;
    async fn execute(&self, input: Self::I) -> Result<Self::O, Self::E>;
}
