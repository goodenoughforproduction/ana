pub mod factories;
pub mod repositories;

pub trait ValidateInstanceState<E: std::error::Error> {
    // TODO maybe rename this ValidateEntityState
    fn validate(&self) -> Result<(), E>;
}
