use async_trait::async_trait;

use crate::traits::use_cases::ExecuteCreateNewGroupUseCase;

pub struct CreateNewGroupUseCase {}

#[async_trait]
impl ExecuteCreateNewGroupUseCase for CreateNewGroupUseCase {
    async fn execute(&self) {
        todo!()
    }
}
