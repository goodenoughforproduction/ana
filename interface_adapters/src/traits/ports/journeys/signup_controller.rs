#[async_trait::async_trait]
pub trait ExecuteJourneyController: Send + Sync {
    type RequestBody: Send;
    type ResponseBody: Send;
    async fn execute(
        &self,
        request_body: Self::RequestBody,
    ) -> Result<Self::ResponseBody, crate::errors::SignupJourneyError>;
}
