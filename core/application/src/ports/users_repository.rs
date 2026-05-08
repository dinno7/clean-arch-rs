use std::fmt::Debug;

use async_trait::async_trait;
use domain::entities::users::User;

use crate::Result;

#[async_trait]
pub trait UserRepository: Debug + Send + Sync {
    async fn save(&self, user: User) -> Result<User>;
}
