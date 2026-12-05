pub struct SignupController;

#[async_trait::async_trait]
impl crate::traits::ports::journeys::ExecuteJourneyController
    for SignupController
{
    type RequestBody = crate::dtos::SignupControllerRequestBody;

    type ResponseBody = crate::dtos::SignupControllerResponseBody;

    async fn execute(
        &self,
        request_body: Self::RequestBody,
    ) -> Result<Self::ResponseBody, crate::errors::SignupJourneyError> {
        todo!()
    }
}
