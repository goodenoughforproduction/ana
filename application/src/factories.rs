mod userpassword_factory;


pub struct ApplicationFactory<
    UseCase1: crate::traits::use_cases::ExecuteCreateNewUserUseCase,
> {
    pub create_new_user_usecase: UseCase1,
}
