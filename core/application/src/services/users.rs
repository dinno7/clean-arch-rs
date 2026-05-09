use crate::{Result, dto::RegisterUserInput, usecases::UserRegistrationUseCase};

#[derive(Clone)]
pub struct UserService {
    registration_uc: UserRegistrationUseCase,
}

impl UserService {
    pub fn new(registration_uc: UserRegistrationUseCase) -> Self {
        Self { registration_uc }
    }
}

impl UserService {
    pub async fn register(&self, dto: RegisterUserInput) -> Result<()> {
        self.registration_uc.execute(dto).await
    }
}
