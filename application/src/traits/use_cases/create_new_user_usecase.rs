#[async_trait::async_trait]
pub trait ExecuteCreateNewUserUseCase {
    type I;  // TODO rename to Input
    type O; // TODO rename to Output
    type E;  // TODO rename to ErrorEnum
    async fn execute(&self, input: Self::I) -> Result<Self::O, Self::E>;
}
