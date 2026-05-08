use std::fmt::Debug;

use async_trait::async_trait;
use domain::entities::users::User;

#[cfg(test)]
use mockall::automock;

use crate::Result;

#[cfg_attr(test, automock)]
#[async_trait]
pub trait UserRepository: Debug + Send + Sync {
    async fn save(&self, user: User) -> Result<User>;
    async fn get_by_email(&self, email: &str) -> Result<Option<User>>;
}
